use serde_json::Value;
use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent, NodeId};
use spinon_render::{CssClip, RuntimePaint, RuntimePaintCommand, RuntimeRenderSnapshot};

use super::box_baselines::render;

const WIDTH: usize = 360;

type Color = [u8; 3];

/// 배경, 테두리, 상자, 두 자식, 이미지와 글자의 색이다. 나머지는 글자 가장자리의 혼합색이다.
const SOLID: [Color; 7] = [
    [0xed, 0xf2, 0xf7],
    [0x24, 0x48, 0x78],
    [0xa7, 0xd6, 0xff],
    [0xff, 0xad, 0x52],
    [0x90, 0xdb, 0xc7],
    [0xc9, 0x50, 0x7a],
    [0x14, 0x2a, 0x46],
];

/// 저장한 `[줄 수, 값, 너비, …]`를 한 픽셀마다 값 하나로 푼다.
fn expand(rows: &Value) -> Vec<i64> {
    let rows: Vec<Vec<i64>> = serde_json::from_value(rows.clone()).unwrap();
    rows.iter()
        .flat_map(|row| {
            let line: Vec<i64> = row[1..]
                .chunks(2)
                .flat_map(|run| std::iter::repeat_n(run[0], run[1] as usize))
                .collect();
            assert_eq!(line.len(), WIDTH);
            line.repeat(row[0] as usize)
        })
        .collect()
}

fn opaque(paint: RuntimePaint) -> Option<Color> {
    match paint {
        RuntimePaint::None => None,
        RuntimePaint::Opaque(color) => Some([color.red(), color.green(), color.blue()]),
        RuntimePaint::Color(color) => {
            assert_eq!(color.alpha(), 1.);
            let byte = |value: f32| (value * 255.).round() as u8;
            Some([color.red(), color.green(), color.blue()].map(byte))
        }
    }
}

/// 그리기 명령을 순서대로 적용해 픽셀 중심의 색을 구한다. 상자는 모두 정수 좌표에 있다.
/// 함께 반환하는 값은 나중에 덮였더라도 글자를 그린 적이 있는지 나타낸다.
fn paint(scene: &RuntimeRenderSnapshot, height: usize) -> Vec<(Color, bool)> {
    let mut pixels = vec![(SOLID[0], false); WIDTH * height];
    let mut fill = |[x, y, width, bottom]: [f32; 4], clip: CssClip, color: Color| {
        for row in y.max(0.) as usize..(y + bottom).clamp(0., height as f32) as usize {
            for column in x.max(0.) as usize..(x + width).clamp(0., WIDTH as f32) as usize {
                if clip.contains(column as f32 + 0.5, row as f32 + 0.5) {
                    let pixel = &mut pixels[row * WIDTH + column];
                    *pixel = (color, pixel.1 || color == SOLID[6]);
                }
            }
        }
    };
    for command in scene.paint_commands() {
        match command {
            RuntimePaintCommand::DrawBox { index } => {
                let item = scene.boxes()[*index];
                let frame = item.frame_css_px();
                let (x, y, w, h) = (frame.x(), frame.y(), frame.width(), frame.height());
                let clip = item.clip_css_px();
                if let Some(color) = opaque(item.paint()) {
                    fill([x, y, w, h], clip, color);
                }
                let border = item.border();
                let (top, right) = (border.top(), border.right());
                let (bottom, left) = (border.bottom(), border.left());
                for (side, rect) in [
                    (top, [x, y, w, top.width_css_px()]),
                    (
                        right,
                        [x + w - right.width_css_px(), y, right.width_css_px(), h],
                    ),
                    (
                        bottom,
                        [x, y + h - bottom.width_css_px(), w, bottom.width_css_px()],
                    ),
                    (left, [x, y, left.width_css_px(), h]),
                ] {
                    if let Some(color) = opaque(side.paint()) {
                        fill(rect, clip, color);
                    }
                }
            }
            RuntimePaintCommand::DrawImage { index } => {
                let image = &scene.images()[*index];
                let mut boxes = scene.boxes().iter();
                let item = boxes.find(|b| b.node_id() == image.node_id()).unwrap();
                let content = image.content_rect_css_px(item.frame_css_px()).unwrap();
                let (x, y) = (content.x(), content.y());
                let color = image.rgba8()[..3].try_into().unwrap();
                fill(
                    [x, y, content.width(), content.height()],
                    item.clip_css_px(),
                    color,
                );
            }
            RuntimePaintCommand::DrawText { index } => {
                let text = &scene.texts()[*index];
                let color = text.color();
                let color = opaque(RuntimePaint::Color(color)).unwrap();
                for glyph in text.glyphs() {
                    let left = glyph.origin_x_px() + glyph.left_px();
                    let top = glyph.baseline_y_px() + glyph.top_px();
                    let left = text.origin_x_css_px() + left as f32;
                    let top = text.origin_y_css_px() + top as f32;
                    let size = [glyph.width_px() as f32, glyph.height_px() as f32];
                    fill([left, top, size[0], size[1]], text.clip_css_px(), color);
                }
            }
            RuntimePaintCommand::DrawOutline { .. }
            | RuntimePaintCommand::BeginGroup { .. }
            | RuntimePaintCommand::FilterGroup(_)
            | RuntimePaintCommand::FillGroup { .. }
            | RuntimePaintCommand::EndGroup => {
                unreachable!()
            }
        }
    }
    pixels
}

/// `body`와 그 안의 요소를 문서 순서로 모은다.
fn elements(doc: &HostDocumentSnapshot) -> Vec<NodeId> {
    let name = |handle: HostNodeHandle| match doc.node(handle).unwrap().kind() {
        HostNodeKind::Element(element) => Some(element.local_name().to_owned()),
        _ => None,
    };
    let root = doc.root_children().next().unwrap();
    let body = doc
        .children(root)
        .unwrap()
        .find(|child| name(*child).as_deref() == Some("body"))
        .unwrap();
    assert_eq!(doc.parent(body), Some(HostParent::Node(root)));
    let mut result = Vec::new();
    let mut pending = vec![body];
    while let Some(handle) = pending.pop() {
        if name(handle).is_some() {
            result.push(handle.id());
        }
        let children: Vec<_> = doc.children(handle).unwrap().collect();
        pending.extend(children.into_iter().rev());
    }
    result
}

/// 저장한 상태마다 상자, 이미지와 글자의 모든 픽셀과 모든 지점의 입력 대상을 Chrome과 비교한다.
pub(super) fn compare(html: &str, reference: &str) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let colors: Vec<Color> = reference["colors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|color| {
            let value = u32::from_str_radix(&color.as_str().unwrap()[1..], 16).unwrap();
            [(value >> 16) as u8, (value >> 8) as u8, value as u8]
        })
        .collect();
    for (state, changes) in reference["states"].as_object().unwrap() {
        let changes: Vec<[String; 2]> = serde_json::from_value(changes.clone()).unwrap();
        let mut html = html.to_owned();
        for [before, after] in &changes {
            assert_eq!(html.matches(before.as_str()).count(), 1);
            html = html.replace(before.as_str(), after);
        }
        let (doc, _, scene) = render(&html);
        let expected = expand(&reference[state]["pixels"]);
        let actual = paint(&scene, expected.len() / WIDTH);
        let mut errors = Vec::new();
        for (index, (&color, (actual_color, _))) in expected.iter().zip(&actual).enumerate() {
            let color = colors[color as usize];
            let (x, y) = (index % WIDTH, index / WIDTH);
            let matches = if SOLID.contains(&color) {
                color == *actual_color
            } else {
                // 글자 가장자리의 혼합색은 스피논이 그린 글자에서 한 픽셀 안에만 있어야 한다.
                (y.saturating_sub(1)..=y + 1).any(|row| {
                    (x.saturating_sub(1)..=x + 1)
                        .any(|column| actual.get(row * WIDTH + column).is_some_and(|p| p.1))
                })
            };
            if !matches {
                errors.push((x, y, color, *actual_color));
            }
        }
        assert!(
            errors.is_empty(),
            "{state} {}개 {:?}",
            errors.len(),
            &errors[..errors.len().min(12)]
        );

        let elements = elements(&doc);
        // `body`가 화면에 넘긴 `hidden`은 첫 자식과의 여백 겹침도 막지 않는다.
        let body = scene
            .boxes()
            .iter()
            .find(|item| item.node_id() == elements[0])
            .unwrap()
            .frame_css_px();
        let expected: [f32; 4] = serde_json::from_value(reference[state]["body"].clone()).unwrap();
        assert_eq!(
            [body.x(), body.y(), body.width(), body.height()],
            expected,
            "{state}"
        );
        let mut errors = Vec::new();
        for (index, &expected) in expand(&reference[state]["hits"]).iter().enumerate() {
            let (x, y) = (index % WIDTH, index / WIDTH);
            let actual = scene
                .hit_test_css_point(x as f32, y as f32)
                .and_then(|hit| elements.iter().position(|id| *id == hit.node_id()))
                .map_or(-1, |index| index as i64 - 1);
            if expected != actual {
                errors.push((x, y, expected, actual));
            }
        }
        assert!(
            errors.is_empty(),
            "{state} 입력 {}개 {:?}",
            errors.len(),
            &errors[..errors.len().min(12)]
        );
    }
}
