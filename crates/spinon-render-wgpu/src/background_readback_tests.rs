//! 셰이더가 칠한 배경을 spinon-render의 식과 비교합니다.

#[path = "background_png_tests.rs"]
mod png;

use spinon_core::{EnvironmentRevision, HostDocument, NodeId, StyleRevision};
use spinon_render::{
    CssClip, CssRect, CssSize, RuntimeBackgroundBox, RuntimeBackgroundEdges,
    RuntimeBackgroundLayer, RuntimeBackgroundPlace, RuntimeBackgroundRepeat, RuntimeBorder,
    RuntimeBorderSide, RuntimeBoxShadow, RuntimeCornerRadii, RuntimeGlyphBitmap, RuntimeGradient,
    RuntimeGradientDirection, RuntimeGradientShape, RuntimeGradientStop, RuntimeLength,
    RuntimeMover, RuntimePage, RuntimePaint, RuntimePaintCommand, RuntimeRadialSize,
    RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeRenderText,
    RuntimeRoundedClip, RuntimeScrollBoxes, RuntimeSrgbColor, RuntimeTextBackground,
    RuntimeTextInk, RuntimeTextRect, RuntimeTransformedBox,
};

use super::{readback_runtime_scene_samples, readback_samples_as, tests::stuck_boxes};

fn length(part: f32, css_px: f32) -> RuntimeLength {
    RuntimeLength { part, css_px }
}

fn color([red, green, blue, alpha]: [f32; 4]) -> RuntimeSrgbColor {
    RuntimeSrgbColor::new(red, green, blue, alpha).unwrap()
}

/// 색과 자리를 차례로 놓은 그러데이션. 자리만 있으면 가운데 색이 놓일 자리다.
fn gradient(
    shape: RuntimeGradientShape,
    stops: &[(Option<[f32; 4]>, Option<RuntimeLength>)],
    repeats: bool,
) -> RuntimeGradient {
    let stops = stops
        .iter()
        .map(|(channels, position)| RuntimeGradientStop {
            color: channels.map(color),
            position: *position,
            between: Vec::new(),
        });
    RuntimeGradient::new(shape, stops.collect(), repeats).unwrap()
}

fn layer(gradient: RuntimeGradient) -> RuntimeBackgroundLayer {
    RuntimeBackgroundLayer {
        image: spinon_render::RuntimeBackgroundImage::Gradient(gradient),
        position: Default::default(),
        size: [None; 2],
        repeat: Default::default(),
        origin: RuntimeBackgroundBox::Padding,
        clip: RuntimeBackgroundBox::Border,
        edges: RuntimeBackgroundEdges::default(),
    }
}

fn layers() -> Vec<RuntimeBackgroundLayer> {
    const NAVY: [f32; 4] = [0.14, 0.28, 0.47, 1.0];
    const ROSE: [f32; 4] = [0.79, 0.31, 0.48, 0.6];
    const MINT: [f32; 4] = [0.56, 0.86, 0.78, 1.0];
    let clear = [0.0; 4];
    let at = |part, css_px| Some(length(part, css_px));
    let angle = |degrees| RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(degrees));
    let corner = RuntimeGradientShape::Linear(RuntimeGradientDirection::Corner([true, false]));
    let radial = |is_circle, size| RuntimeGradientShape::Radial {
        is_circle,
        size,
        center: [length(0.4, 0.3), length(0.6, -0.2)],
    };
    let conic = RuntimeGradientShape::Conic {
        from_degrees: 40.0,
        center: [length(0.5, 0.3), length(0.5, 0.2)],
    };
    let far = RuntimeRadialSize::Corner { is_farthest: true };
    let near = RuntimeRadialSize::Side { is_farthest: false };
    let tiled = |gradient, size: [f32; 2], repeat, position| RuntimeBackgroundLayer {
        size: size.map(|css_px| Some(length(0.0, css_px))),
        repeat: [repeat; 2],
        position,
        ..layer(gradient)
    };
    let plain = [(Some(NAVY), None), (Some(MINT), None)];
    vec![
        layer(gradient(angle(90.0), &plain, false)),
        layer(gradient(
            angle(37.5),
            &[
                (Some(NAVY), at(0.1, 0.0)),
                (Some(ROSE), None),
                (Some(MINT), at(0.8, 3.0)),
            ],
            false,
        )),
        layer(gradient(
            corner,
            &[
                (Some(clear), None),
                (Some(NAVY), at(0.5, 0.0)),
                (Some(ROSE), at(0.5, 0.0)),
                (Some(MINT), None),
            ],
            false,
        )),
        layer(gradient(
            angle(180.0),
            &[(Some(NAVY), None), (None, at(0.2, 0.0)), (Some(MINT), None)],
            false,
        )),
        layer(gradient(
            angle(-20.0),
            &[(Some(NAVY), None), (Some(MINT), at(0.0, 7.3))],
            true,
        )),
        layer(gradient(radial(false, far), &plain, false)),
        layer(gradient(
            radial(true, near),
            &[(Some(ROSE), None), (Some(NAVY), at(0.0, 5.2))],
            true,
        )),
        layer(gradient(
            conic,
            &[
                (Some(NAVY), None),
                (Some(ROSE), at(0.3, 0.0)),
                (Some(MINT), None),
            ],
            false,
        )),
        layer(gradient(
            conic,
            &[(Some(NAVY), None), (Some(ROSE), at(0.13, 0.0))],
            true,
        )),
        tiled(
            gradient(angle(90.0), &plain, false),
            [11.0, 7.0],
            RuntimeBackgroundRepeat::Repeat,
            [length(0.0, 3.0), length(0.0, 2.0)],
        ),
        tiled(
            gradient(angle(45.0), &plain, false),
            [10.3, 6.6],
            RuntimeBackgroundRepeat::Repeat,
            [length(0.0, 2.5), length(0.0, 0.0)],
        ),
        tiled(
            gradient(radial(true, near), &plain, false),
            [12.3, 12.3],
            RuntimeBackgroundRepeat::Space,
            Default::default(),
        ),
        tiled(
            gradient(conic, &plain, false),
            [13.0, 10.0],
            RuntimeBackgroundRepeat::Round,
            Default::default(),
        ),
        tiled(
            gradient(corner, &plain, false),
            [20.0, 14.5],
            RuntimeBackgroundRepeat::NoRepeat,
            [length(1.0, -4.0), length(0.5, 0.0)],
        ),
    ]
}

const ROUND_CLIPPED: u32 = 9;

/// 상자마다 그러데이션을 하나씩 놓고, 마지막 두 상자에는 여러 층과 둥근 모서리를 놓는다.
fn scene(scale: f32, height: f32) -> RuntimeRenderSnapshot {
    scene_at([0.0; 2], scale, height)
}

/// 상자를 `by`만큼 옮긴 자리에 놓습니다. 둥글게 자르는 조상은 옮기지 않습니다.
fn scene_at(by: [f32; 2], scale: f32, height: f32) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let mut all = layers();
    let single = all.len() as u32;
    let translucent = |shift: usize| {
        let picked = [6, 11, 9 + shift].map(|index| all[index].clone());
        picked.to_vec()
    };
    let more = [translucent(0), translucent(1)].concat();
    all.extend(more);
    let mut boxes = Vec::new();
    for index in 0..single + 2 {
        let (column, row) = (index % 4, index / 4);
        let frame = CssRect::new(
            column as f32 * 44.0 + 1.5 + by[0],
            row as f32 * 34.0 + 1.25 + by[1],
            40.0,
            30.0,
        );
        let paint = match index % 3 {
            0 => RuntimePaint::None,
            _ => RuntimePaint::Color(color([1.0, 0.9, 0.7, 0.8])),
        };
        let item = RuntimeRenderBox::new(
            NodeId::new(u64::from(index) + 1).unwrap(),
            frame.unwrap(),
            paint,
            index,
        );
        // 둥글게 자르는 조상을 둔 상자
        let item = if index == ROUND_CLIPPED {
            item.with_rounded_clip(Some(0))
        } else {
            item
        };
        let start = single + 3 * index.saturating_sub(single);
        boxes.push(if index < single {
            item.with_backgrounds(index..index + 1)
        } else {
            let radii = RuntimeCornerRadii::new([[13.0; 2]; 4]).unwrap();
            item.with_backgrounds(start..start + 3)
                .with_corner_radii(radii)
        });
    }
    let frame = CssRect::new(47.0, 71.0, 33.0, 24.0).unwrap();
    let radii = RuntimeCornerRadii::new([[9.0; 2]; 4]).unwrap();
    let clip = RuntimeRoundedClip::new(frame, radii, [0.0; 4], None).unwrap();
    RuntimeRenderSnapshot::new(key, CssSize::new(180.0, height).unwrap(), boxes)
        .unwrap()
        .with_rounded_clips(vec![clip])
        .unwrap()
        .with_backgrounds(all)
        .unwrap()
        .with_page_scale_transform(scale, 1.0)
        .unwrap()
}

#[test]
fn wgpu_readback_paints_gradients_like_the_reference_formula() {
    for scale in [1.0_f32, 2.5] {
        let scene = scene(scale, 140.0);
        let [width, height] = [180.0, 140.0].map(|side| (side * scale) as u32);
        let samples = all_pixels([width, height]);
        let mut expected = vec![[0.0_f64; 3]; samples.len()];
        let mut blend = |x: i32, y: i32, over: [f64; 4]| {
            let pixel = &mut expected[(y * width as i32 + x) as usize];
            for (channel, value) in pixel.iter_mut().zip(over) {
                *channel = *channel * (1.0 - over[3]) + value * 255.0;
            }
        };
        let bounds = [0, 0, width as i32, height as i32];
        for item in scene.boxes() {
            if let (true, Some(color)) = (item.corner_radii().is_zero(), item.paint().color()) {
                let rect = item.frame_css_px();
                let snap = |css: f32| spinon_render::snap_to_pixel(f64::from(css * scale));
                let alpha = f64::from(color.alpha());
                let [red, green, blue] = [color.red(), color.green(), color.blue()]
                    .map(|channel| f64::from(channel) * alpha);
                for y in snap(rect.y())..snap(rect.y() + rect.height()) {
                    for x in snap(rect.x())..snap(rect.x() + rect.width()) {
                        blend(x, y, [red, green, blue, alpha]);
                    }
                }
            }
            for paint in scene.background_paints(item, bounds, [f64::from(scale); 2]) {
                for rect in &paint.rects {
                    let [left, top, right, bottom] = rect.edges;
                    for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
                        let color = paint.color_at([x, y]);
                        blend(
                            x,
                            y,
                            color.map(|channel| channel * f64::from(rect.coverage)),
                        );
                    }
                }
            }
        }
        let pixels = readback_runtime_scene_samples(&scene, width, height, &samples).unwrap();
        let mut wrong = Vec::new();
        for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
            let off = (0..3).map(|channel| (f64::from(pixel[channel]) - expected[channel]).abs());
            let off = off.fold(0.0, f64::max);
            if off > 1.6 {
                wrong.push((*place, *pixel, *expected));
            }
        }
        // 색이 갑자기 바뀌는 경계가 픽셀의 가운데를 지나면 계산의 오차가 어느 쪽인지 정한다.
        assert!(
            wrong.len() <= 6,
            "{scale} {} {:?}",
            wrong.len(),
            &wrong[..12.min(wrong.len())]
        );
    }
}

/// 표면의 모든 픽셀입니다. 왼쪽 위부터 한 행씩 놓습니다.
fn all_pixels([width, height]: [u32; 2]) -> Vec<(u32, u32)> {
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .collect()
}

#[test]
fn wgpu_readback_scrolls_gradients_by_whole_pixels() {
    let page = RuntimePage::new([180.0, 140.0], [true; 2], [].into()).unwrap();
    let read = |scene: &RuntimeRenderSnapshot, size: [u32; 2]| {
        readback_runtime_scene_samples(scene, size[0], size[1], &all_pixels(size)).unwrap()
    };
    let whole = read(&scene(2.5, 140.0), [450, 350]);
    let screen = scene(2.5, 40.0).with_page(page);
    for scroll in [0, 1, 61, 150, 250] {
        let moved = screen.clone().with_page_scroll_px([0, scroll]);
        assert_eq!(moved.page_scroll_px(), [0, scroll]);
        let shifted = &whole[scroll as usize * 450..][..450 * 100];
        let wrong = read(&moved, [450, 100])
            .iter()
            .zip(shifted)
            .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 1))
            .count();
        assert!(wrong <= 2, "{scroll} {wrong}");
    }
}

/// 붙은 상자의 그러데이션은 처음부터 그 자리에 놓은 것과 같다.
#[test]
fn wgpu_readback_paints_gradients_of_sticky_boxes() {
    let read = |scene: &RuntimeRenderSnapshot| {
        let size = [450, 350];
        readback_runtime_scene_samples(scene, size[0], size[1], &all_pixels(size)).unwrap()
    };
    let first = scene(2.5, 140.0);
    let nodes = first.boxes().iter().map(|item| item.node_id().get());
    let nodes: Vec<_> = nodes.collect();
    for by in [[0.0, 4.0], [3.3, 5.5]] {
        let page = RuntimePage::new([180.0, 140.0], [true; 2], [].into()).unwrap();
        let page = page.with_scroll_boxes(stuck_boxes(&nodes, &[], by));
        let shown = read(&first.clone().with_page(page));
        let expected = read(&scene_at(by, 2.5, 140.0));
        let pixels = shown.iter().zip(&expected);
        // 색이 갑자기 바뀌는 경계가 픽셀의 가운데를 지나면 계산의 오차가 어느 쪽인지 정한다.
        let wrong = pixels.filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 1));
        assert_eq!(wrong.count(), 0, "{by:?}");
    }
}

/// 표면이 선형으로 바꾼 색을 받아도 불투명한 색은 같다.
#[test]
fn wgpu_readback_paints_the_same_gradient_on_an_srgb_surface() {
    let size = [450, 350];
    let points = all_pixels(size);
    let scene = scene(2.5, 140.0);
    let read = |format| readback_samples_as(&scene, size, &points, format).unwrap();
    let encoded = read(wgpu::TextureFormat::Rgba8Unorm);
    let linear = read(wgpu::TextureFormat::Rgba8UnormSrgb);
    // 첫 상자의 안쪽. 배경색이 없고 그러데이션이 불투명하다.
    let mut compared = 0;
    for ((x, y), (encoded, linear)) in points.iter().zip(encoded.iter().zip(&linear)) {
        if (4..103).contains(x) && (4..78).contains(y) {
            let is_same = encoded.iter().zip(linear).all(|(a, b)| a.abs_diff(*b) <= 1);
            assert!(is_same, "{x} {y} {encoded:?} {linear:?}");
            compared += 1;
        }
    }
    assert_eq!(compared, 99 * 74);
}

/// 상자 하나에 그러데이션 하나를 놓은 장면입니다. 화면은 60 × 40이고 배율을 정하지 않습니다.
fn single(
    shape: RuntimeGradientShape,
    stops: &[(Option<[f32; 4]>, Option<RuntimeLength>)],
    repeats: bool,
) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let paint = |channels| RuntimePaint::Color(color(channels));
    let side = |channels| RuntimeBorderSide::new(4.0, paint(channels)).unwrap();
    let none = RuntimeBorderSide::none();
    let item = RuntimeRenderBox::new(
        NodeId::new(1).unwrap(),
        CssRect::new(0.0, 0.0, 60.0, 40.0).unwrap(),
        paint([0.0, 0.0, 1.0, 0.5]),
        0,
    )
    .with_border(RuntimeBorder::new(side(RED), none, none, none))
    .with_backgrounds(0..1);
    RuntimeRenderSnapshot::new(key, CssSize::new(60.0, 40.0).unwrap(), vec![item])
        .unwrap()
        .with_backgrounds(vec![layer(gradient(shape, stops, repeats))])
        .unwrap()
}

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

/// 테두리는 그러데이션 위에 놓이고, 묶음의 불투명도는 그러데이션에도 적용됩니다.
#[test]
fn wgpu_readback_paints_gradients_between_the_color_and_the_border() {
    let degrees = RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(90.0));
    let scene = single(degrees, &[(Some(GREEN), None), (Some(GREEN), None)], false);
    let points = [(30, 2), (30, 20)];
    let read = |scene: &_| readback_runtime_scene_samples(scene, 60, 40, &points).unwrap();
    assert_eq!(read(&scene), [[255, 0, 0, 255], [0, 255, 0, 255]]);
    let group = vec![
        RuntimePaintCommand::BeginGroup { opacity: 0.5 },
        RuntimePaintCommand::DrawBox { index: 0 },
        RuntimePaintCommand::EndGroup,
    ];
    let scene = scene
        .with_texts_and_paint_commands(Vec::new(), group)
        .unwrap();
    assert_eq!(read(&scene), [[128, 0, 0, 255], [0, 128, 0, 255]]);
}

/// 픽셀의 가운데가 색이 바뀌는 경계에 정확히 놓이면 원뿔은 마지막 색을, 되풀이하는 띠는 첫 색을 씁니다.
#[test]
fn wgpu_readback_resolves_gradient_ties_like_the_reference_formula() {
    let two = [(Some(RED), None), (Some(GREEN), None)];
    let conic = RuntimeGradientShape::Conic {
        from_degrees: 0.0,
        center: [length(0.0, 20.5), length(0.0, 20.5)],
    };
    let points: Vec<_> = (5..20).map(|y| (20, y)).collect();
    let above = readback_runtime_scene_samples(&single(conic, &two, false), 60, 40, &points);
    assert_eq!(above.unwrap(), [[0, 255, 0, 255]; 15]);
    let degrees = RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(90.0));
    let at = |css_px| Some(length(0.0, css_px));
    for period in [3_u32, 5, 7, 9, 11, 13] {
        // 1px에서 시작하고 반 픽셀 단위로 되풀이한다.
        let stops = [
            (Some(RED), at(1.0)),
            (Some(GREEN), at(1.0 + period as f32 / 2.0)),
        ];
        let points = (0..60).filter(|x| (2 * x + 1_i32 - 2).rem_euclid(period as i32) == 0);
        let points: Vec<_> = points.map(|x| (x as u32, 20)).collect();
        let scene = single(degrees, &stops, true);
        let across = readback_runtime_scene_samples(&scene, 60, 40, &points).unwrap();
        assert_eq!(across, vec![[255, 0, 0, 255]; points.len()], "{period}");
    }
}

/// 화면에 고정한 상자의 그러데이션은 스크롤해도 움직이지 않습니다.
#[test]
fn wgpu_readback_keeps_gradients_of_fixed_boxes() {
    let scene = scene(2.5, 40.0);
    let nodes = scene.boxes().iter().map(|item| item.node_id()).collect();
    let page = RuntimePage::new([180.0, 140.0], [true; 2], nodes).unwrap();
    let scene = scene.with_page(page);
    let points = all_pixels([450, 100]);
    let read = |scene: &_| readback_runtime_scene_samples(scene, 450, 100, &points).unwrap();
    let moved = scene.clone().with_page_scroll_px([0, 61]);
    assert_eq!(moved.page_scroll_px(), [0, 61]);
    assert!(read(&moved) == read(&scene));
}

/// 문단에서는 사각형과 그러데이션, 글자를 정한 차례대로 그리고, 조상이 둥글게 자른 범위와 스크롤을 따릅니다.
#[test]
fn wgpu_readback_paints_gradients_between_glyphs() {
    const SCALE: f64 = 2.0;
    let css = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let degrees = RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(90.0));
    let place = |x: f32, layers: &[RuntimeBackgroundLayer]| {
        let place = RuntimeBackgroundPlace {
            owner: NodeId::new(1).unwrap(),
            layers,
            color: None,
            frame: css(x, 0.0, 20.0, 10.0),
            part: css(x, 0.0, 20.0, 10.0),
            border: RuntimeBorder::none(),
            radii: Default::default(),
            frame_radii: Default::default(),
            is_inline: true,
        };
        place.paints([SCALE; 2]).remove(0)
    };
    let under = [layer(gradient(
        degrees,
        &[(Some(RED), None), (Some([0.0, 0.0, 1.0, 1.0]), None)],
        false,
    ))];
    let over = [layer(gradient(
        degrees,
        &[(Some([0.0, 1.0, 0.0, 0.5]), None), (Some(GREEN), None)],
        false,
    ))];
    let background = |x, layers, after_rects, before_glyph| RuntimeTextBackground {
        paint: place(x, layers),
        after_rects,
        before_glyph,
    };
    let base = single(degrees, &[(Some(RED), None), (Some(RED), None)], false);
    let glyph = RuntimeGlyphBitmap::new(20, 20, 0, 0, 0, 0, vec![255_u8; 400].into()).unwrap();
    // 첫 그러데이션(0~20), 노란 사각형(4~8), 흰 글자(0~10), 둘째 그러데이션(6~26)의 차례로 그린다.
    let yellow = RuntimeTextRect::new(css(4.0, 0.0, 4.0, 10.0), color([1.0, 1.0, 0.0, 1.0]), 0);
    let text = |by: [f32; 2]| {
        RuntimeRenderText::new(
            NodeId::new(1).unwrap(),
            base.key(),
            5.3 + by[0],
            8.2 + by[1],
            SCALE as f32,
            color([1.0; 4]),
            CssClip::unconstrained(),
            vec![glyph.clone()],
        )
        .unwrap()
        .with_rects(vec![yellow])
        .unwrap()
        .with_backgrounds(vec![
            background(0.0, &under, 0, 0),
            background(6.0, &over, 1, 1),
        ])
        .unwrap()
        .with_rounded_clip(Some(0))
    };
    let round = RuntimeCornerRadii::new([[4.0; 2]; 4]).unwrap();
    let clip = RuntimeRoundedClip::new(css(5.0, 8.0, 40.0, 10.0), round, [0.0; 4], None).unwrap();
    let build = |by, boxes| {
        let page = RuntimePage::new([60.0, 80.0], [true; 2], [].into()).unwrap();
        let scene = base.clone().with_rounded_clips(vec![clip]).unwrap();
        let scene = scene.with_page(page.with_scroll_boxes(boxes));
        let scene = scene.with_page_scale_transform(SCALE as f32, 1.0).unwrap();
        let commands = vec![
            RuntimePaintCommand::DrawBox { index: 0 },
            RuntimePaintCommand::DrawText { index: 0 },
        ];
        let scene = scene.with_texts_and_paint_commands(vec![text(by)], commands);
        scene.unwrap()
    };
    let scene = build([0.0; 2], RuntimeScrollBoxes::default());
    // 문단의 원점은 (11, 16)픽셀이다. 가운데 행을 읽는다.
    let points: Vec<_> = [15, 40, 21, 25, 30, 48, 61, 70].map(|x| (x, 26)).into();
    let read =
        |scene: &_, points: &[_]| readback_runtime_scene_samples(scene, 120, 80, points).unwrap();
    let shown = read(&scene, &points);
    let near = |pixel: [u8; 4], expected: [f64; 3]| {
        let expected = expected.map(|channel| channel * 255.0);
        let is_near = |channel: usize| (f64::from(pixel[channel]) - expected[channel]).abs() <= 2.0;
        assert!((0..3).all(is_near), "{pixel:?} {expected:?}");
    };
    // 픽셀의 가운데가 그러데이션의 어디인지. 폭은 40픽셀이다.
    let under_at = |x: u32| (f64::from(x) + 0.5 - 11.0) / 40.0;
    let over_at = |x: u32| 0.5 + (f64::from(x) + 0.5 - 23.0) / 80.0;
    near(shown[0], [1.0, 1.0, 1.0]);
    let part = under_at(40);
    near(
        shown[1],
        [
            (1.0 - part) * (1.0 - over_at(40)),
            over_at(40),
            part * (1.0 - over_at(40)),
        ],
    );
    near(shown[2], [1.0, 1.0, 1.0]);
    let white = 1.0 - over_at(25);
    near(shown[3], [white, 1.0, white]);
    let white = 1.0 - over_at(30);
    near(shown[4], [white, 1.0, white]);
    let part = under_at(48);
    near(
        shown[5],
        [
            (1.0 - part) * (1.0 - over_at(48)),
            over_at(48),
            part * (1.0 - over_at(48)),
        ],
    );
    // 문단 아래의 상자는 빨갛다.
    near(shown[6], [1.0 - over_at(61), over_at(61), 0.0]);
    near(shown[7], [1.0, 0.0, 0.0]);
    // 왼쪽 위 모서리는 둥글게 잘린다.
    assert_eq!(read(&scene, &[(11, 16)]), [[255, 0, 0, 255]]);
    let moved = scene.clone().with_page_scroll_px([0, 9]);
    let below: Vec<_> = (9..80)
        .flat_map(|y| (0..120).map(move |x| (x, y)))
        .collect();
    let above: Vec<_> = below.iter().map(|(x, y)| (*x, y - 9)).collect();
    assert!(read(&moved, &above) == read(&scene, &below));
    // 붙은 글의 그러데이션은 처음부터 그 자리에 놓은 것과 같다.
    for by in [[0.0, 2.0], [3.3, 1.4]] {
        let shown = read(&build([0.0; 2], stuck_boxes(&[], &[1], by)), &below);
        assert!(shown == read(&build(by, RuntimeScrollBoxes::default()), &below));
        assert!(shown != read(&scene, &below));
    }
}

/// 글자가 없는 문단에도 그러데이션을 그리고, 테두리와 배경색 사이의 차례를 지킵니다.
#[test]
fn wgpu_readback_paints_gradients_in_empty_inline_boxes() {
    let css = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let degrees = RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(90.0));
    let layers = [layer(gradient(
        degrees,
        &[(Some(GREEN), None), (Some(GREEN), None)],
        false,
    ))];
    let place = RuntimeBackgroundPlace {
        owner: NodeId::new(1).unwrap(),
        layers: &layers,
        color: None,
        frame: css(0.0, 0.0, 20.0, 10.0),
        part: css(0.0, 0.0, 20.0, 10.0),
        border: RuntimeBorder::none(),
        radii: Default::default(),
        frame_radii: Default::default(),
        is_inline: true,
    };
    let background = |after_rects| RuntimeTextBackground {
        paint: place.paints([1.0; 2]).remove(0),
        after_rects,
        before_glyph: 0,
    };
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = |id| NodeId::new(id).unwrap();
    let text = |id, y, rects, after_rects| {
        let text = RuntimeRenderText::new(
            node(id),
            key,
            10.0,
            y,
            1.0,
            color([1.0; 4]),
            CssClip::unconstrained(),
            Vec::new(),
        );
        let text = text.unwrap().with_rects(rects).unwrap();
        text.with_backgrounds(vec![background(after_rects)])
            .unwrap()
    };
    let rect = |x, channels| RuntimeTextRect::new(css(x, 0.0, 10.0, 10.0), color(channels), 0);
    // 배경색, 그러데이션, 테두리의 차례로 놓은 문단과 그러데이션만 있는 문단
    let bordered = text(1, 5.0, vec![rect(-5.0, RED), rect(15.0, RED)], 1);
    let plain = text(2, 25.0, Vec::new(), 0);
    let boxes = [1, 2].map(|id| {
        let frame = css(0.0, 20.0 * (id as f32 - 1.0), 60.0, 20.0);
        RuntimeRenderBox::new(node(id), frame, RuntimePaint::None, id as u32 - 1)
    });
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(60.0, 40.0).unwrap(), boxes.into())
        .unwrap()
        .with_texts_and_paint_commands(
            vec![bordered, plain],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
                RuntimePaintCommand::DrawBox { index: 1 },
                RuntimePaintCommand::DrawText { index: 1 },
            ],
        )
        .unwrap();
    assert!(scene.has_backgrounds());
    let points = [(7, 10), (12, 10), (27, 10), (32, 10), (12, 30), (32, 30)];
    let shown = readback_runtime_scene_samples(&scene, 60, 40, &points).unwrap();
    let [red, green, black] = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 0, 255]];
    assert_eq!(shown, [red, green, red, red, green, black]);
}

/// 글자로 오려 낸 층은 셰이더에서도 spinon-render의 식과 같다. 글자의 색은 투명하다. 마스크의 너비가 값 하나에 담는
/// 픽셀 수로 나누어떨어지지 않아도 되고, 스크롤해서 일부만 보여도 된다.
#[test]
fn wgpu_readback_reveals_gradients_through_text() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = |id| NodeId::new(id).unwrap();
    let angle = |degrees| RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(degrees));
    let text_layer = |degrees, stops: [[f32; 4]; 2]| RuntimeBackgroundLayer {
        clip: RuntimeBackgroundBox::Text,
        ..layer(gradient(
            angle(degrees),
            &stops.map(|stop| (Some(stop), None)),
            false,
        ))
    };
    let glyph = |x: i32, y: i32, seed: u32| {
        let pixels: Vec<u8> = (0..17 * 11)
            .map(|index: u32| (index * seed % 256) as u8)
            .collect();
        RuntimeGlyphBitmap::new(17, 11, x, y, 0, 0, pixels.into()).unwrap()
    };
    let glyphs = vec![
        glyph(0, 0, 37),
        glyph(12, 4, 91),
        glyph(30, 20, 53),
        glyph(3, 24, 201),
    ];
    let text = RuntimeRenderText::new(
        node(1),
        key,
        4.0,
        5.0,
        1.0,
        color([0.0; 4]),
        CssClip::unconstrained(),
        glyphs,
    );
    // 셋째 글자는 배경을 드러내지 않는다.
    let ink = RuntimeTextInk {
        owner: node(1),
        glyphs: vec![0, 1, 3],
        rects: vec![],
    };
    let frame = CssRect::new(2.0, 3.0, 45.0, 34.0).unwrap();
    let item = RuntimeRenderBox::new(node(1), frame, RuntimePaint::None, 0).with_backgrounds(0..3);
    let page = RuntimePage::new([60.0, 80.0], [true; 2], Default::default());
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(60.0, 40.0).unwrap(), vec![item])
        .unwrap()
        .with_backgrounds(vec![
            text_layer(30.0, [RED, [0.0, 0.0, 1.0, 0.5]]),
            text_layer(120.0, [GREEN, RED]),
            RuntimeBackgroundLayer {
                size: [Some(length(0.0, 9.0)), Some(length(0.0, 7.0))],
                ..layer(gradient(
                    angle(0.0),
                    &[(Some([0.2, 0.2, 0.2, 1.0]), None), (Some(GREEN), None)],
                    false,
                ))
            },
        ])
        .unwrap()
        .with_page(page.unwrap())
        .with_texts_and_paint_commands(
            vec![text.unwrap().with_inks(vec![ink])],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap()
        .with_page_scale_transform(1.0, 1.0)
        .unwrap();
    let samples = all_pixels([60, 40]);
    for scroll in [0, 9] {
        let scene = scene.clone().with_page_scroll_px([0, scroll]);
        let mut expected = vec![[0.0_f64; 3]; samples.len()];
        let mut revealed = 0;
        for paint in
            scene.background_paints(&scene.boxes()[0], [0, scroll, 60, 40 + scroll], [1.0; 2])
        {
            for rect in &paint.rects {
                let [left, top, right, bottom] = rect.edges;
                for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
                    let over = paint.color_at([x, y]);
                    let pixel = &mut expected[((y - scroll) * 60 + x) as usize];
                    for (channel, value) in pixel.iter_mut().zip(over) {
                        *channel = *channel * (1.0 - over[3]) + value * 255.0;
                    }
                    revealed += usize::from(over[0] > 0.3);
                }
            }
        }
        assert!(revealed > 100, "{revealed}");
        let pixels = readback_runtime_scene_samples(&scene, 60, 40, &samples).unwrap();
        for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
            let is_same = (0..3).all(|at| (f64::from(pixel[at]) - expected[at]).abs() <= 1.6);
            assert!(is_same, "{scroll} {place:?} {pixel:?} {expected:?}");
        }
    }
}

/// 돌리고 기울인 상자의 그러데이션과 흐린 그림자도 셰이더가 spinon-render의 식과 같게 칠한다.
#[test]
fn wgpu_readback_turns_gradients_and_shadows() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let frame = CssRect::new(30.0, 20.0, 40.0, 24.0).unwrap();
    let shadow = |offset, blur, spread, channels, is_inset| {
        let shadow = RuntimeBoxShadow::new(offset, blur, spread, color(channels));
        shadow.unwrap().with_inset(is_inset)
    };
    let stops = [(Some(RED), None), (Some([0.0, 0.0, 1.0, 0.5]), None)];
    let angle = RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(30.0));
    let layers = vec![
        RuntimeBackgroundLayer {
            size: [Some(length(0.0, 9.0)), Some(length(0.0, 7.0))],
            ..layer(gradient(angle, &stops, false))
        },
        layer(gradient(
            RuntimeGradientShape::Linear(RuntimeGradientDirection::Degrees(75.0)),
            &[(Some(GREEN), None), (Some([0.9, 0.9, 0.2, 1.0]), None)],
            false,
        )),
    ];
    for matrix in [[0.8, 0.5, -0.4, 0.9], [-1.2, 0.0, 0.0, 0.7]] {
        let item = RuntimeRenderBox::new(node, frame, RuntimePaint::None, 0)
            .with_corner_radii(RuntimeCornerRadii::new([[6.0; 2]; 4]).unwrap())
            .with_shadows(0..2)
            .with_backgrounds(0..2);
        let moved = RuntimeTransformedBox::new(
            None,
            CssClip::unconstrained(),
            [30.0, 20.0],
            matrix,
            [if matrix[0] < 0.0 { 44.0 } else { 9.3 }, 4.6],
        );
        let movers = vec![RuntimeMover::Transform(moved.unwrap())];
        let inside = std::collections::BTreeMap::from([(node, 0)]);
        let boxes = RuntimeScrollBoxes::new(movers, inside.clone(), inside).unwrap();
        let page = RuntimePage::new([110.0, 90.0], [true; 2], Default::default());
        let size = CssSize::new(110.0, 90.0).unwrap();
        let scene = RuntimeRenderSnapshot::new(key, size, vec![item])
            .unwrap()
            .with_box_shadows(vec![
                shadow([3.0, 4.0], 9.0, 2.0, [1.0, 1.0, 1.0, 0.9], false),
                shadow([0.0; 2], 8.0, 0.0, [0.0, 0.2, 0.4, 0.8], true),
            ])
            .unwrap()
            .with_backgrounds(layers.clone())
            .unwrap()
            .with_page(page.unwrap().with_scroll_boxes(boxes))
            .with_page_scale_transform(1.0, 1.0)
            .unwrap();
        let samples = all_pixels([110, 90]);
        let mut expected = vec![[0.0_f64; 3]; samples.len()];
        let mut blend = |[x, y]: [i32; 2], over: [f64; 4]| {
            for (channel, value) in expected[(y * 110 + x) as usize].iter_mut().zip(over) {
                *channel = (*channel * (1.0 - over[3]) + value * 255.0).round();
            }
        };
        let (item, bounds) = (&scene.boxes()[0], [0, 0, 110, 90]);
        let inside = |[left, top, right, bottom]: [i32; 4]| {
            let rows = top.max(0)..bottom.min(90);
            rows.flat_map(move |y| (left.max(0)..right.min(110)).map(move |x| [x, y]))
        };
        let mut blurred = 0;
        for is_inset in [false, true] {
            if is_inset {
                for paint in scene.background_paints(item, bounds, [1.0; 2]) {
                    for rect in &paint.rects {
                        for at in inside(rect.edges) {
                            let over = paint.color_at(at);
                            blend(at, over.map(|value| value * f64::from(rect.coverage)));
                        }
                    }
                }
            }
            for paint in scene.shadow_paints(item, [30, 20, 70, 44], bounds, [1.0; 2], is_inset) {
                let blur = paint.blur.unwrap();
                let alpha = f64::from(paint.color.alpha());
                let channels = [
                    paint.color.red(),
                    paint.color.green(),
                    paint.color.blue(),
                    1.0,
                ];
                for rect in &paint.rects {
                    for at in inside(rect.edges) {
                        let share = blur.coverage_at(at.map(|edge| f64::from(edge) + 0.5));
                        let share = alpha * share * f64::from(rect.coverage);
                        blurred += usize::from(share > 0.1);
                        blend(at, channels.map(|channel| f64::from(channel) * share));
                    }
                }
            }
        }
        assert!(blurred > 800, "{blurred}");
        let pixels = readback_runtime_scene_samples(&scene, 110, 90, &samples).unwrap();
        for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
            let is_same = (0..3).all(|at| (f64::from(pixel[at]) - expected[at]).abs() <= 3.0);
            assert!(is_same, "{matrix:?} {place:?} {pixel:?} {expected:?}");
        }
    }
}
