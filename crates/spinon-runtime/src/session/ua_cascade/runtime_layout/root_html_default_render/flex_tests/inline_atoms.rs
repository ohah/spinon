//! 글 사이에 한 글자처럼 놓는 이미지와 `inline-block`, `inline-flex`, `inline-grid` 상자입니다.

use serde_json::Value;
use spinon_core::{HostNodeKind, NodeId};

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-atoms.json"
));

/// 문단의 크기와, 상자의 테두리 상자, 글자가 이어지는 구간의 왼쪽과 위, 너비입니다. 모두 문단의 왼쪽
/// 위에서 잽니다.
#[derive(Debug)]
struct Paragraph {
    size: [f32; 2],
    boxes: Vec<[f32; 4]>,
    texts: Vec<[f32; 3]>,
}

fn paragraphs(html: &str) -> Result<Vec<Paragraph>, String> {
    let viewport = super::screen(40_000., 1.);
    let (document, root, styles, input) = super::prepared_html_on(html, viewport);
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &document,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .map_err(|error| error.to_string())?;
    let mut result = Vec::new();
    let mut pending = vec![(root, None::<usize>)];
    let mut places = Vec::<(NodeId, usize)>::new();
    while let Some((handle, mut section)) = pending.pop() {
        let id = handle.id();
        if let HostNodeKind::Element(element) = document.node(handle).unwrap().kind() {
            let frame = output.layout.frames.get(&id);
            if element.local_name() == "section" {
                let frame = frame.unwrap();
                section = Some(result.len());
                result.push((
                    [frame.x, frame.y],
                    Paragraph {
                        size: [frame.width, frame.height],
                        boxes: Vec::new(),
                        texts: Vec::new(),
                    },
                ));
            }
            if let Some(section) = section {
                places.push((id, section));
                let ([x, y], paragraph) = &mut result[section];
                if matches!(element.local_name(), "i" | "b" | "u" | "img" | "button") {
                    let frame = frame.unwrap();
                    let at = [frame.x - *x, frame.y - *y];
                    paragraph
                        .boxes
                        .push([at[0], at[1], frame.width, frame.height]);
                }
            }
        }
        if let (HostNodeKind::Text(_), Some(section)) =
            (document.node(handle).unwrap().kind(), section)
        {
            places.push((id, section));
        }
        let children: Vec<_> = document.children(handle).into_iter().flatten().collect();
        pending.extend(children.into_iter().rev().map(|child| (child, section)));
    }
    for (node, section) in places {
        let Some(frame) = output.layout.frames.get(&node) else {
            continue;
        };
        let ([x, y], paragraph) = &mut result[section];
        let own = output.layout.text_layouts.get(&node).map(|text| {
            let edges = output.layout.used_box_edges[&node];
            let left = edges.border.left + edges.padding.left;
            let top = edges.border.top + edges.padding.top;
            ([left, top], &text.layout)
        });
        let segments = output.layout.text_flow_layouts.get(&node);
        let segments = segments.into_iter().flatten();
        let segments = segments.map(|item| ([item.frame.x, item.frame.y], &item.snapshot.layout));
        for ([left, top], text) in own.into_iter().chain(segments) {
            for fragment in &text.text_fragments {
                let run = &text.runs[fragment.first_glyph.0];
                let ascent = run.font_metrics.ascent.round();
                paragraph.texts.push([
                    frame.x + left + fragment.x - *x,
                    frame.y + top + run.baseline - ascent - *y,
                    fragment.width,
                ]);
            }
        }
    }
    let result = result.into_iter().map(|(_, paragraph)| paragraph);
    Ok(result.collect())
}

fn numbers<const N: usize>(value: &Value) -> [f32; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap() as f32)
}

fn is_near<const N: usize>(a: &[f32; N], b: &[f32; N]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.12)
}

fn sorted<const N: usize>(mut values: Vec<[f32; N]>) -> Vec<[f32; N]> {
    let key = |value: &[f32; N]| value.map(|value| (value * 8.).round() as i64);
    values.retain(|value| value[2] > 0.01);
    values.sort_by_key(|value| {
        let key = key(value);
        (key[1], key[0], key[2])
    });
    // 방향이 바뀌는 자리에서 Chrome은 이어진 글자를 두 구간으로 돌려주기도 한다. 겹친 구간도 합친다.
    let mut merged = Vec::<[f32; N]>::new();
    for value in values {
        match merged.last_mut() {
            Some(last)
                if (last[1] - value[1]).abs() < 0.06 && last[0] + last[2] > value[0] - 0.06 =>
            {
                last[2] = last[2].max(value[0] + value[2] - last[0]);
            }
            _ => merged.push(value),
        }
    }
    merged
}

#[test]
fn boxes_and_text_share_lines_like_chrome() {
    compare_paragraphs(REFERENCE, 3000);
}

/// 문단의 크기와 상자, 글자의 자리를 Chrome에서 잰 값과 비교합니다. 상자는 `least_boxes`개보다 많아야 합니다.
pub(super) fn compare_paragraphs(reference: &str, least_boxes: usize) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let style = reference["style"].as_str().unwrap();
    let image = reference["image"].as_str().unwrap();
    let cases = reference["cases"].as_array().unwrap();
    let mut wrong = Vec::new();
    let mut boxes = 0;
    for cases in cases.chunks(40) {
        let content = |cases: &[Value]| -> String {
            let html = cases.iter().map(|case| case["html"].as_str().unwrap());
            let content: String = html.collect();
            format!(
                "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
            )
        };
        let placed = match paragraphs(&content(cases)) {
            Ok(placed) => placed,
            Err(error) => {
                let html = cases[0]["html"].as_str().unwrap();
                wrong.push(format!("{error} {}", html.replace(image, "@")));
                continue;
            }
        };
        assert_eq!(placed.len(), cases.len());
        for (case, actual) in cases.iter().zip(placed) {
            let list = |name: &str| case[name].as_array().unwrap().iter();
            let size = numbers::<2>(&case["size"]);
            let expected: Vec<[f32; 4]> = list("boxes").map(numbers).collect();
            let texts = sorted(list("texts").map(numbers::<3>).collect());
            let actual_texts = sorted(actual.texts);
            let same_boxes = expected.len() == actual.boxes.len()
                && expected
                    .iter()
                    .zip(&actual.boxes)
                    .all(|(a, b)| is_near(a, b));
            let same_texts = texts.len() == actual_texts.len()
                && texts.iter().zip(&actual_texts).all(|(a, b)| is_near(a, b));
            if !is_near(&size, &actual.size) || !same_boxes || !same_texts {
                let boxes: Vec<_> = expected.iter().zip(&actual.boxes).enumerate().collect();
                let boxes = boxes.into_iter().filter(|(_, (a, b))| !is_near(a, b));
                let boxes: Vec<_> = boxes.take(4).collect();
                let lines: Vec<_> = texts.iter().zip(&actual_texts).collect();
                let lines = lines.into_iter().filter(|(a, b)| !is_near(a, b));
                let lines: Vec<_> = lines.take(3).collect();
                wrong.push(format!(
                    "{}\n  크기 {size:?} {:?} 상자 {boxes:?} 글자 {lines:?}",
                    case["html"].as_str().unwrap().replace(image, "@"),
                    actual.size,
                ));
            }
            boxes += expected.len();
        }
    }
    let list = wrong[..wrong.len().min(12)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
    assert!(boxes > least_boxes, "{boxes}");
}

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/inline-atom-pixels.json"
));

/// 상자는 앞의 글 위에, 뒤의 글은 상자 위에 그린다.
#[test]
fn boxes_and_text_overlap_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 260, [9., 130., 30.]);
}

#[test]
fn boxes_and_text_overlap_like_chrome_on_a_phone_screen() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-atom-pixels-2.625.json"
    ));
    super::rounded_corners::compare_pixels(reference, 80, [10., 60., 10.]);
}

#[test]
fn boxes_between_words_receive_input_like_chrome() {
    let counts = super::input_targets::compare(PIXELS, |_, target| target);
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 꼬리표를 보이게 하면 넘친 꼬리표가 다음 줄로 넘어가고 아래의 카드가 내려간다.
#[test]
fn a_new_tag_wraps_to_the_next_line() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c15/root-html-inline-block.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-inline-block.json"
    ));
    let mut changed = html.to_owned();
    for (before, after) in [
        (r#"class="tag late">"#, r#"class="tag">"#),
        (
            r#"id="count" class="count">"#,
            r#"id="count" class="count" style="min-width:32px;background:#2f855a">"#,
        ),
    ] {
        assert_eq!(html.matches(before).count(), 1);
        changed = changed.replace(before, after);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "span" | "button");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3]);
}

/// 글 사이의 상자를 깊게 겹쳐도 배치하는 횟수가 단계마다 몇 배로 늘지 않는다.
#[test]
fn deeply_nested_boxes_are_laid_out_in_time() {
    let depth = 60;
    let html = format!(
        "<!doctype html><html><head><style>div{{font:10px/10px Ahem}}span{{display:inline-block}}</style></head><body><div>{}X{}</div></body></html>",
        "X <span>".repeat(depth),
        "</span> X".repeat(depth),
    );
    let started = std::time::Instant::now();
    let scene = super::scene_with_height(&html, 4000.);
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    assert_eq!(scene.boxes().len(), depth + 3);
}

/// 밑줄은 픽셀에 맞춘 글자가 아니라 배치한 기준선에서 잰 자리에 긋는다.
#[test]
fn underlines_follow_the_laid_out_baseline_on_a_phone_screen() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-atom-pixels-2.625.json"
    )))
    .unwrap();
    let style = reference["style"].as_str().unwrap();
    let scale = reference["scale"].as_f64().unwrap();
    let cases = reference["underlines"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    for case in cases {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let scene = super::scene_on(&html, super::screen(120., scale as f32));
        let text = scene.texts().iter().find(|text| !text.rects().is_empty());
        let text = text.unwrap();
        let rect = text.rects()[0].rect_css_px();
        let top = f64::from(text.origin_y_css_px()) + f64::from(rect.y());
        let rows = [top, top + f64::from(rect.height())].map(|y| (y * scale).round() as i64);
        let expected = [0, 1].map(|index| case["rows"][index].as_i64().unwrap() + index as i64);
        assert_eq!(rows, expected, "{content}");
    }
}
