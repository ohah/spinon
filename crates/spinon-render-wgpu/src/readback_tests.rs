#[path = "readback_tests/color_filters.rs"]
mod color_filters;
#[path = "readback_tests/color_glyphs.rs"]
mod color_glyphs;
use super::readback_runtime_scene_samples;
use spinon_core::{
    EnvironmentRevision, HostDocument, IntrinsicSizeRevision, NodeId, StyleRevision,
};
use spinon_render::{
    CssAxisClip, RuntimeBorderStyle, RuntimeCornerRadii, RuntimeImageObjectStyle,
    RuntimeImageResourceKey, RuntimeMover, RuntimeNativeButton, RuntimeRenderImage,
    RuntimeRoundedClip, RuntimeRoundedMask, RuntimeScrollBox, RuntimeScrollBoxes,
    RuntimeScrollTarget, rounded_pixel_rects,
};
use spinon_render::{
    CssClip, CssRect, CssSize, OpaqueCssSrgb, RuntimeBorder, RuntimeBorderSide, RuntimeBoxShadow,
    RuntimeGlyphBitmap, RuntimeOutline, RuntimePage, RuntimePaint, RuntimePaintCommand,
    RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeRenderText, RuntimeSrgbColor,
    RuntimeStickyBox, RuntimeTextRect, RuntimeTransformedBox,
};
use std::sync::Arc;

#[test]
fn wgpu_readback_draws_coverage_masks_and_respects_css_clip_edge() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let owner_clip =
        CssClip::unconstrained().with_x(spinon_render::CssAxisClip::new(0.0, 2.0).unwrap());
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(4.0, 4.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                node,
                CssRect::new(0.0, 0.0, 4.0, 4.0).unwrap(),
                RuntimePaint::None,
                0,
            )
            .with_clip(owner_clip),
        ],
    )
    .unwrap();
    let bitmap =
        RuntimeGlyphBitmap::new(3, 2, 0, 0, 0, 0, Arc::from([0_u8, 64, 255, 128, 192, 255]))
            .unwrap();
    let text = RuntimeRenderText::new(
        node,
        base.key(),
        0.0,
        0.0,
        1.0,
        RuntimeSrgbColor::new(1.0, 0.25, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        vec![bitmap],
    )
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![text],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();

    let pixels = readback_runtime_scene_samples(
        &scene,
        4,
        4,
        &[(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 3)],
    )
    .expect("macOS headless WGPU adapter must render partial glyph-mask coverage");
    assert_eq!(pixels[0], [0, 0, 0, 255]);
    assert_eq!(pixels[1], [64, 16, 0, 255]);
    assert_eq!(pixels[2], [0, 0, 0, 255]);
    assert_eq!(pixels[3], [128, 32, 0, 255]);
    assert_eq!(pixels[4], [192, 48, 0, 255]);
    assert_eq!(pixels[5], [0, 0, 0, 255]);
    assert_eq!(pixels[6], [0, 0, 0, 255]);
}

/// 앞 글자와 겹치는 배경은 그 글자를 덮고, 뒤의 글자는 배경 위에 그린다.
#[test]
fn wgpu_readback_draws_inline_backgrounds_between_glyphs() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(6.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(0.0, 0.0, 6.0, 4.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let glyph = |x| {
        let pixels = Arc::from([255_u8; 4]);
        RuntimeGlyphBitmap::new(2, 2, x, 0, 0, 0, pixels).unwrap()
    };
    let color = |red, green, blue| RuntimeSrgbColor::new(red, green, blue, 1.0).unwrap();
    let rect = |x, width, height, color, before| {
        let rect = CssRect::new(x, 0.0, width, height).unwrap();
        RuntimeTextRect::new(rect, color, before)
    };
    let text = RuntimeRenderText::new(
        node,
        base.key(),
        0.0,
        1.0,
        1.0,
        color(1.0, 1.0, 1.0),
        CssClip::unconstrained(),
        vec![glyph(0), glyph(2)],
    )
    .unwrap()
    .with_rects(vec![
        rect(0.0, 1.0, 3.0, color(1.0, 0.0, 0.0), 0),
        rect(1.0, 4.0, 3.0, color(0.0, 0.0, 1.0), 1),
        rect(5.0, 1.0, 1.0, color(0.0, 1.0, 0.0), 2),
    ])
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![text],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();
    let samples = [
        (0, 0),
        (0, 1),
        (0, 3),
        (1, 1),
        (2, 1),
        (4, 1),
        (4, 3),
        (5, 1),
        (5, 2),
    ];
    let pixels = readback_runtime_scene_samples(&scene, 6, 4, &samples).unwrap();
    let [black, white] = [[0, 0, 0, 255], [255; 4]];
    let [red, green, blue] = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]];
    assert_eq!(
        pixels,
        [black, white, red, blue, white, blue, blue, green, black]
    );
}

#[test]
fn page_scale_readback_matches_chrome_scale_two_and_clips_the_physical_edges() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let red = RuntimePaint::Opaque(OpaqueCssSrgb::new(255, 0, 0));
    let blue = RuntimePaint::Opaque(OpaqueCssSrgb::new(0, 0, 255));
    let green = RuntimePaint::Opaque(OpaqueCssSrgb::new(0, 255, 0));
    let yellow = RuntimePaint::Opaque(OpaqueCssSrgb::new(255, 255, 0));
    let scene = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(390.0, 844.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(0.0, 0.0, 390.0, 844.0).unwrap(),
                RuntimePaint::None,
                0,
            ),
            RuntimeRenderBox::new(
                NodeId::new(2).unwrap(),
                CssRect::new(100.0, 50.0, 20.0, 10.0).unwrap(),
                red,
                1,
            ),
            RuntimeRenderBox::new(
                NodeId::new(3).unwrap(),
                CssRect::new(190.0, 100.0, 10.0, 10.0).unwrap(),
                blue,
                2,
            ),
            RuntimeRenderBox::new(
                NodeId::new(4).unwrap(),
                CssRect::new(196.0, 180.0, 5.0, 5.0).unwrap(),
                yellow,
                3,
            ),
            RuntimeRenderBox::new(
                NodeId::new(5).unwrap(),
                CssRect::new(10.0, 417.0, 10.0, 10.0).unwrap(),
                green,
                4,
            ),
        ],
    )
    .unwrap()
    .with_page_scale_transform(3.0, 2.0)
    .unwrap();

    let samples = readback_runtime_scene_samples(
        &scene,
        1170,
        2532,
        &[
            (600, 300),
            (719, 359),
            (720, 359),
            (1_139, 601),
            (1_169, 601),
            (1_169, 1_081),
            (61, 2_501),
            (61, 2_531),
        ],
    )
    .expect("fixed Chrome scale-two scene should render with WGPU");
    assert_eq!(
        samples,
        [
            [255, 0, 0, 255],
            [255, 0, 0, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            [0, 0, 255, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            [0, 255, 0, 255],
        ]
    );
}

#[test]
fn page_scale_readback_preserves_css_clip_border_order_and_opacity_groups() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let red = RuntimePaint::Opaque(OpaqueCssSrgb::new(255, 0, 0));
    let blue = RuntimePaint::Opaque(OpaqueCssSrgb::new(0, 0, 255));
    let green = RuntimePaint::Opaque(OpaqueCssSrgb::new(0, 255, 0));
    let no_border = RuntimeBorderSide::new(0.0, RuntimePaint::None).unwrap();
    let top_border = RuntimeBorderSide::new(2.0, blue).unwrap();
    let scene = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(60.0, 60.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(10.0, 10.0, 10.0, 10.0).unwrap(),
                red,
                0,
            )
            .with_border(RuntimeBorder::new(
                top_border, no_border, no_border, no_border,
            ))
            .with_clip(
                CssClip::unconstrained()
                    .with_x(spinon_render::CssAxisClip::new(11.0, 19.0).unwrap())
                    .with_y(spinon_render::CssAxisClip::new(10.0, 20.0).unwrap()),
            ),
            RuntimeRenderBox::new(
                NodeId::new(2).unwrap(),
                CssRect::new(25.0, 10.0, 10.0, 10.0).unwrap(),
                green,
                1,
            ),
        ],
    )
    .unwrap()
    .with_page_scale_transform(3.0, 1.0)
    .unwrap()
    .with_texts_and_paint_commands(
        Vec::new(),
        vec![
            RuntimePaintCommand::DrawBox { index: 0 },
            RuntimePaintCommand::BeginGroup { opacity: 0.5 },
            RuntimePaintCommand::DrawBox { index: 1 },
            RuntimePaintCommand::EndGroup,
        ],
    )
    .unwrap();

    let samples = readback_runtime_scene_samples(
        &scene,
        180,
        180,
        &[(34, 31), (40, 37), (31, 37), (58, 37), (90, 45)],
    )
    .expect("page-scale CSS clip, border and opacity scene should render with WGPU");
    assert_eq!(
        samples,
        [
            [0, 0, 255, 255],
            [255, 0, 0, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            // 묶음을 8비트로 모은 뒤 섞는다. Chrome도 이 색을 128로 올린다.
            [0, 128, 0, 255],
        ]
    );
}

/// 묶음의 바닥을 채우면 상자가 없는 자리까지 칠하고, 안쪽 묶음은 그 위에서 섞는다.
#[test]
fn wgpu_readback_fills_the_whole_group_before_its_boxes() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = |id: u64, x: f32, color: [u8; 3]| {
        let [red, green, blue] = color;
        RuntimeRenderBox::new(
            NodeId::new(id).unwrap(),
            CssRect::new(x, 0.0, 10.0, 10.0).unwrap(),
            RuntimePaint::Opaque(OpaqueCssSrgb::new(red, green, blue)),
            id as u32 - 1,
        )
    };
    let red = RuntimeSrgbColor::new(1.0, 0.0, 0.0, 1.0).unwrap();
    let scene = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(40.0, 20.0).unwrap(),
        vec![item(1, 0.0, [0, 255, 0]), item(2, 20.0, [0, 0, 255])],
    )
    .unwrap()
    .with_page_scale_transform(2.0, 1.0)
    .unwrap()
    .with_texts_and_paint_commands(
        Vec::new(),
        vec![
            RuntimePaintCommand::BeginGroup { opacity: 0.5 },
            RuntimePaintCommand::FillGroup { color: red },
            RuntimePaintCommand::DrawBox { index: 0 },
            RuntimePaintCommand::BeginGroup { opacity: 0.5 },
            RuntimePaintCommand::DrawBox { index: 1 },
            RuntimePaintCommand::EndGroup,
            RuntimePaintCommand::EndGroup,
        ],
    )
    .unwrap();
    let points = [(5, 5), (30, 5), (50, 5), (70, 35)];
    let samples = readback_runtime_scene_samples(&scene, 80, 40, &points).unwrap();
    assert_eq!(samples[0], [0, 128, 0, 255]);
    assert_eq!(samples[1], [128, 0, 0, 255]);
    assert_eq!(samples[2], [64, 0, 64, 255]);
    assert_eq!(samples[3], [128, 0, 0, 255]);
}

#[test]
fn wgpu_readback_keeps_glyph_ink_outside_an_unclipped_owner() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(4.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(0.0, 0.0, 1.0, 1.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let bitmap =
        RuntimeGlyphBitmap::new(3, 2, 0, 0, 0, 0, Arc::from([0_u8, 64, 255, 128, 192, 255]))
            .unwrap();
    let text = RuntimeRenderText::new(
        node,
        base.key(),
        0.0,
        0.0,
        1.0,
        RuntimeSrgbColor::new(1.0, 0.25, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        vec![bitmap],
    )
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![text],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();

    let pixels = readback_runtime_scene_samples(&scene, 4, 4, &[(2, 0), (2, 1)])
        .expect("unclipped owner must retain glyph ink outside its own frame");
    assert_eq!(pixels, [[255, 64, 0, 255], [255, 64, 0, 255]]);
}

#[test]
fn wgpu_readback_composites_glyph_masks_inside_an_opacity_group() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(4.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(0.0, 0.0, 4.0, 4.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let bitmap =
        RuntimeGlyphBitmap::new(2, 2, 0, 0, 0, 0, Arc::from([0_u8, 64, 128, 255])).unwrap();
    let text = RuntimeRenderText::new(
        node,
        base.key(),
        0.0,
        0.0,
        1.0,
        RuntimeSrgbColor::new(1.0, 0.25, 0.0, 0.5).unwrap(),
        CssClip::unconstrained().with_x(spinon_render::CssAxisClip::new(0.0, 2.0).unwrap()),
        vec![bitmap],
    )
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![text],
            vec![
                RuntimePaintCommand::BeginGroup { opacity: 0.5 },
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
                RuntimePaintCommand::EndGroup,
            ],
        )
        .unwrap();

    let pixels =
        readback_runtime_scene_samples(&scene, 4, 4, &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 1)])
            .expect("glyph mask inside an opacity group must render to the WGPU target");
    assert_eq!(pixels[0], [0, 0, 0, 255]);
    assert_eq!(pixels[1], [16, 4, 0, 255]);
    assert_eq!(pixels[2], [32, 8, 0, 255]);
    assert_eq!(pixels[3], [64, 16, 0, 255]);
    assert_eq!(pixels[4], [0, 0, 0, 255]);
}

#[test]
fn glyphs_keep_every_row_and_column_at_half_pixel_origins() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    // Android 기기의 배율 2.625에서는 4의 배수가 아닌 CSS 좌표가 반 픽셀에 자주 걸린다.
    let scale = 2.625_f32;
    let (width, height) = (1080_u32, 420_u32);
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(width as f32 / scale, height as f32 / scale).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(0.0, 0.0, 400.0, 160.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    // 첫 줄·끝줄·왼쪽 열·오른쪽 열의 농도가 서로 달라 한 픽셀만 어긋나도 드러난다.
    let side = 8_u32;
    let coverage = |row: u32, column: u32| (20 + row * 24 + column * 3) as u8;
    let mask: Arc<[u8]> = (0..side * side)
        .map(|index| coverage(index / side, index % side))
        .collect();
    let columns = 12;
    let rows = 5;
    let glyphs = (0..columns * rows)
        .map(|index| {
            RuntimeGlyphBitmap::new(
                side,
                side,
                index % columns * 10,
                index / columns * 10,
                0,
                0,
                Arc::clone(&mask),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    for origin in [
        4.0_f32, 20.0, 36.0, 52.0, 68.0, 84.0, 100.0, 12.4, 33.3, 77.7,
    ] {
        let text = RuntimeRenderText::new(
            node,
            base.key(),
            origin,
            origin,
            scale,
            RuntimeSrgbColor::new(1.0, 1.0, 1.0, 1.0).unwrap(),
            CssClip::unconstrained(),
            glyphs.clone(),
        )
        .unwrap();
        let scene = base
            .clone()
            .with_texts_and_paint_commands(
                vec![text],
                vec![
                    RuntimePaintCommand::DrawBox { index: 0 },
                    RuntimePaintCommand::DrawText { index: 0 },
                ],
            )
            .unwrap();
        // 상자의 모서리와 같이 픽셀 중심이 모서리보다 앞서지 않는 첫 픽셀에서 시작한다.
        let start = (origin * scale - 0.5).ceil() as u32;
        let mut points = Vec::new();
        let mut expected = Vec::new();
        for index in 0..(columns * rows) as u32 {
            let left = start + index % columns as u32 * 10;
            let top = start + index / columns as u32 * 10;
            for row in 0..10 {
                for column in 0..10 {
                    points.push((left + column, top + row));
                    let value = if row < side && column < side {
                        coverage(row, column)
                    } else {
                        0
                    };
                    expected.push([value, value, value, 255]);
                }
            }
        }
        let pixels = readback_runtime_scene_samples(&scene, width, height, &points).unwrap();
        let wrong = pixels
            .iter()
            .zip(&expected)
            .zip(&points)
            .filter(|((actual, expected), _)| actual != expected)
            .take(4)
            .collect::<Vec<_>>();
        assert!(wrong.is_empty(), "{origin}: {wrong:?}");
    }
}

#[test]
fn wgpu_readback_draws_border_corners_and_translucent_sides() {
    let radii = RuntimeCornerRadii::new([[9.0, 6.0], [0.0; 2], [12.0; 2], [4.0; 2]]).unwrap();
    // 둥근 상자는 배경과 테두리를 한 겹으로 섞고, 조상의 잘림을 함께 적용한다.
    let clip = CssClip::unconstrained().with_x(CssAxisClip::new(2.0, 20.0).unwrap());
    draws_border_corners(RuntimeCornerRadii::NONE, CssClip::unconstrained());
    draws_border_corners(radii, CssClip::unconstrained());
    draws_border_corners(radii, clip);
}

fn draws_border_corners(radii: RuntimeCornerRadii, clip: CssClip) {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let color = |[red, green, blue, alpha]: [f32; 4]| {
        RuntimePaint::Color(RuntimeSrgbColor::new(red, green, blue, alpha).unwrap())
    };
    let side = |width, paint, style| {
        RuntimeBorderSide::new(width, paint)
            .unwrap()
            .with_style(style)
    };
    let border = RuntimeBorder::new(
        side(3.0, color([1.0, 0.0, 0.0, 1.0]), RuntimeBorderStyle::Solid),
        side(4.0, color([0.0, 0.0, 1.0, 0.5]), RuntimeBorderStyle::Ridge),
        side(5.0, RuntimePaint::None, RuntimeBorderStyle::Solid),
        side(6.0, color([0.0, 0.5, 0.0, 1.0]), RuntimeBorderStyle::Double),
    );
    let background = RuntimeSrgbColor::new(1.0, 1.0, 1.0, 1.0).unwrap();
    let scene = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(24.0, 20.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(0.5, 1.0, 22.0, 18.0).unwrap(),
                RuntimePaint::Color(background),
                0,
            )
            .with_border(border)
            .with_corner_radii(radii)
            .with_clip(clip),
        ],
    )
    .unwrap();
    let [width, height] = [60_u32, 50];
    let samples: Vec<_> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .collect();
    // 기본 HTML 화면은 GPU가 차례로 섞고, 배율이 없는 시험용 화면은 셰이더가 앞의 화면을 읽어 섞는다.
    let root_html = scene.with_page_scale_transform(2.5, 1.0).unwrap();
    // 왼쪽 1.25와 위 2.5픽셀은 1과 3으로, 오른쪽 56.25와 아래 47.5픽셀은 56과 48로 간다.
    let outer = [1, 3, 56, 48];
    let mut expected = vec![[0.0_f64; 3]; samples.len()];
    let [clip_left, clip_right] = match clip.x() {
        Some(axis) => [axis.min(), axis.max()].map(|css| (css * 2.5) as i32),
        None => [0, 60],
    };
    let mut fill = |[left, top, right, bottom]: [i32; 4], color: RuntimeSrgbColor| {
        for y in top..bottom {
            for x in left.max(clip_left)..right.min(clip_right) {
                let pixel = &mut expected[(y * 60 + x) as usize];
                let alpha = f64::from(color.alpha());
                let channels = [color.red(), color.green(), color.blue()];
                for (value, channel) in pixel.iter_mut().zip(channels) {
                    *value = *value * (1.0 - alpha) + f64::from(channel) * 255.0 * alpha;
                }
            }
        }
    };
    let scale = [2.5, 2.5];
    if radii.is_zero() {
        fill(outer, background);
        for rect in border.pixel_rects(outer, scale) {
            fill(rect.edges, rect.color);
        }
    } else {
        for rect in rounded_pixel_rects(Some(background), border, radii, outer, scale) {
            fill(rect.edges, rect.color);
        }
    }
    for scene in [&scene, &root_html] {
        let pixels = readback_runtime_scene_samples(scene, width, height, &samples).unwrap();
        for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
            for channel in 0..3 {
                let difference = (f64::from(pixel[channel]) - expected[channel]).abs();
                // 정밀 합성은 색을 섞기 전에 8비트로 버림한다.
                assert!(difference <= 1.5, "{place:?} {pixel:?} {expected:?}");
            }
        }
    }
}

/// Chrome 159에서 빨간 바탕에 놓은 버튼의 모서리 픽셀을 배율 1로 쟀다.
#[test]
fn wgpu_readback_draws_native_buttons_like_chrome() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let paint = |red, green, blue| RuntimePaint::Opaque(OpaqueCssSrgb::new(red, green, blue));
    // 배경과 테두리, 모서리는 단추의 모양이 대신한다.
    let border = RuntimeBorderSide::new(2.0, paint(0, 0, 255)).unwrap();
    let radii = RuntimeCornerRadii::new([[9.0; 2]; 4]).unwrap();
    for (is_dark, is_disabled, width, expected) in [
        (
            false,
            false,
            20,
            [
                [0xe81414, 0x936a6a, 0x767676],
                [0x936a6a, 0xbdbdbd, 0xefefef],
                [0x767676, 0xefefef, 0xefefef],
            ],
        ),
        (
            false,
            true,
            20,
            [
                [0xf80606, 0xdb3030, 0xcf4747],
                [0xdb3030, 0xdf6363, 0xee6060],
                [0xcf4747, 0xee6060, 0xee6060],
            ],
        ),
        (
            true,
            true,
            20,
            [
                [0xdd0909, 0x4e3030, 0x363636],
                [0x4e3030, 0x363636, 0x363636],
                [0x363636, 0x363636, 0x363636],
            ],
        ),
        (false, false, 4, [[0xefefef; 3]; 3]),
        (false, true, 4, [[0xfa4848; 3]; 3]),
        (true, false, 4, [[0x6b6b6b; 3]; 3]),
    ] {
        let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
        let red = RuntimeRenderBox::new(
            NodeId::new(1).unwrap(),
            rect(0.0, 0.0, 32.0, 24.0),
            paint(255, 0, 0),
            0,
        );
        let button = RuntimeNativeButton {
            is_dark,
            is_disabled,
        };
        let item = RuntimeRenderBox::new(
            NodeId::new(2).unwrap(),
            rect(4.0, 3.0, width as f32, 16.0),
            paint(0, 0, 255),
            1,
        )
        .with_border(RuntimeBorder::new(border, border, border, border))
        .with_corner_radii(radii)
        .with_native_button(Some(button));
        let size = CssSize::new(32.0, 24.0).unwrap();
        let scene = RuntimeRenderSnapshot::new(key, size, vec![red, item]).unwrap();
        let places: Vec<(u32, u32)> = (0..3).flat_map(|y| (0..3).map(move |x| (x, y))).collect();
        // 네 모서리의 모양은 뒤집어 놓은 것처럼 같다.
        for (flips_x, flips_y) in [(false, false), (true, false), (false, true), (true, true)] {
            let at = |(x, y): &(u32, u32)| {
                let x = if flips_x { 3 + width - x } else { 4 + x };
                (x, if flips_y { 18 - y } else { 3 + y })
            };
            let samples: Vec<_> = places.iter().map(at).collect();
            let pixels = readback_runtime_scene_samples(&scene, 32, 24, &samples).unwrap();
            for ((x, y), pixel) in places.iter().zip(&pixels) {
                let expected: u32 = expected[*y as usize][*x as usize];
                for (channel, shift) in [16, 8, 0].into_iter().enumerate() {
                    let expected = f64::from((expected >> shift) & 0xff);
                    let difference = (f64::from(pixel[channel]) - expected).abs();
                    assert!(difference <= 8.0, "{button:?} {x},{y} {pixel:?} {expected}");
                }
            }
        }
    }
}

#[test]
fn wgpu_readback_clips_boxes_glyphs_and_images_to_rounded_regions() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
    .with_intrinsic_size_revision(IntrinsicSizeRevision::INITIAL);
    let color = |[red, green, blue, alpha]: [f32; 4]| {
        RuntimeSrgbColor::new(red, green, blue, alpha).unwrap()
    };
    let (red, blue) = (color([1.0, 0.0, 0.0, 1.0]), color([0.0, 0.0, 1.0, 0.5]));
    let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let node = |id| NodeId::new(id).unwrap();
    let radii = |radius: f32| RuntimeCornerRadii::new([[radius; 2]; 4]).unwrap();
    let clips = vec![
        RuntimeRoundedClip::new(rect(0.0, 0.0, 40.0, 32.0), radii(14.0), [2.0; 4], None).unwrap(),
        RuntimeRoundedClip::new(rect(10.0, 6.0, 40.0, 40.0), radii(16.0), [0.0; 4], Some(0))
            .unwrap(),
    ];
    let boxes = vec![
        RuntimeRenderBox::new(
            node(1),
            rect(0.0, 0.0, 40.0, 32.0),
            RuntimePaint::Color(red),
            0,
        )
        .with_rounded_clip(Some(0)),
        RuntimeRenderBox::new(
            node(2),
            rect(4.0, 4.0, 36.0, 28.0),
            RuntimePaint::Color(blue),
            1,
        )
        .with_rounded_clip(Some(1)),
        RuntimeRenderBox::new(node(3), rect(44.0, 2.0, 28.0, 28.0), RuntimePaint::None, 2)
            .with_corner_radii(radii(14.0)),
    ];
    let image = RuntimeRenderImage::new_with_object_style(
        node(3),
        RuntimeImageResourceKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            IntrinsicSizeRevision::INITIAL,
        ),
        1,
        1,
        Arc::from([0_u8, 255, 0, 255]),
        RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
        StyleRevision::INITIAL,
    )
    .unwrap()
    .with_content_insets_css_px(2.1, 2.1, 2.1, 2.1)
    .unwrap();
    let glyph = RuntimeGlyphBitmap::new(40, 20, 5, 0, 0, 0, Arc::from([255; 800])).unwrap();
    let white = color([1.0; 4]);
    let text = RuntimeRenderText::new(
        node(1),
        key,
        0.0,
        0.0,
        2.5,
        white,
        CssClip::unconstrained(),
        vec![glyph],
    )
    .unwrap()
    .with_rounded_clip(Some(0));
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(76.0, 32.0).unwrap(), boxes)
        .unwrap()
        .with_rounded_clips(clips)
        .unwrap()
        .with_images(vec![image])
        .unwrap()
        .with_texts_and_paint_commands(
            vec![text],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
                RuntimePaintCommand::DrawBox { index: 1 },
                RuntimePaintCommand::DrawBox { index: 2 },
                RuntimePaintCommand::DrawImage { index: 0 },
            ],
        )
        .unwrap()
        .with_page_scale_transform(2.5, 1.0)
        .unwrap();
    let [width, height] = [190_u32, 80];
    let samples: Vec<_> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .collect();
    let mut expected = vec![[0.0_f64; 3]; samples.len()];
    let mut fill = |mask: RuntimeRoundedMask, edges: [i32; 4], color: RuntimeSrgbColor| {
        for piece in mask.split(edges) {
            let [left, top, right, bottom] = piece.edges;
            for (x, y) in (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))) {
                let pixel = &mut expected[(y * 190 + x) as usize];
                let alpha = f64::from(color.alpha() * piece.coverage);
                let channels = [color.red(), color.green(), color.blue()];
                for (value, channel) in pixel.iter_mut().zip(channels) {
                    *value = *value * (1.0 - alpha) + f64::from(channel) * 255.0 * alpha;
                }
            }
        }
    };
    let scale = [2.5; 2];
    let place = scene.box_place(spinon_core::NodeId::new(1).unwrap());
    fill(place.rounded_mask(Some(0), scale), [0, 0, 100, 80], red);
    fill(place.rounded_mask(Some(0), scale), [5, 0, 45, 20], white);
    fill(place.rounded_mask(Some(1), scale), [10, 10, 100, 80], blue);
    // 이미지는 콘텐츠 상자에서 잘린다. 들어간 거리가 5.25픽셀이라 영역의 끝이 픽셀 사이에 놓인다.
    let mut mask = RuntimeRoundedMask::default();
    let clip = RuntimeRoundedClip::new(rect(44.0, 2.0, 28.0, 28.0), radii(14.0), [2.1; 4], None);
    mask.push(clip.unwrap(), scale, [0; 2]);
    fill(mask, [115, 10, 175, 70], color([0.0, 1.0, 0.0, 1.0]));
    let pixels = readback_runtime_scene_samples(&scene, width, height, &samples).unwrap();
    for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
        for channel in 0..3 {
            let difference = (f64::from(pixel[channel]) - expected[channel]).abs();
            assert!(difference <= 1.5, "{place:?} {pixel:?} {expected:?}");
        }
    }
}

/// 셰이더로 적분한 그림자가 장면에서 구한 값과 같은지 픽셀마다 확인한다.
#[test]
fn wgpu_readback_draws_shadows_between_layers() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let color = |[red, green, blue, alpha]: [f32; 4]| {
        RuntimeSrgbColor::new(red, green, blue, alpha).unwrap()
    };
    let shadow = |offset, blur, spread, channels, is_inset| {
        let shadow = RuntimeBoxShadow::new(offset, blur, spread, color(channels)).unwrap();
        shadow.with_inset(is_inset)
    };
    let shadows = vec![
        shadow([0.0, 0.0], 0.0, 3.0, [1.0, 0.0, 0.0, 0.8], false),
        shadow([4.0, 6.0], 12.0, 2.0, [1.0, 1.0, 1.0, 0.9], false),
        shadow([2.0, 3.0], 8.0, 1.0, [0.0, 0.0, 1.0, 0.9], true),
        shadow([-3.0, 0.0], 0.0, 0.0, [0.0, 1.0, 0.0, 0.5], true),
        shadow([0.0, 2.0], 5.0, -2.0, [1.0, 0.5, 0.0, 1.0], false),
    ];
    let side = RuntimeBorderSide::new(2.0, RuntimePaint::Color(color([0.2, 0.2, 0.2, 1.0])));
    let side = side.unwrap();
    let radii = [[14.0, 14.0], [6.0, 20.0], [0.0, 0.0], [30.0, 8.0]];
    let node = |id| NodeId::new(id).unwrap();
    let boxes = vec![
        RuntimeRenderBox::new(
            node(1),
            CssRect::new(16.0, 14.0, 44.0, 30.0).unwrap(),
            RuntimePaint::Color(color([0.9, 0.8, 0.1, 1.0])),
            0,
        )
        .with_border(RuntimeBorder::new(side, side, side, side))
        .with_shadows(0..4),
        RuntimeRenderBox::new(
            node(2),
            CssRect::new(80.0, 16.0, 50.0, 28.0).unwrap(),
            RuntimePaint::None,
            1,
        )
        .with_corner_radii(RuntimeCornerRadii::new(radii).unwrap())
        .with_shadows(1..5),
    ];
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(144.0, 60.0).unwrap(), boxes)
        .unwrap()
        .with_box_shadows(shadows)
        .unwrap()
        .with_page_scale_transform(2.5, 1.0)
        .unwrap();
    let [width, height] = [360_u32, 150];
    let samples: Vec<_> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .collect();
    let mut expected = vec![[0.0_f64; 3]; samples.len()];
    let mut blend = |[x, y]: [i32; 2], color: RuntimeSrgbColor, share: f64| {
        let pixel = &mut expected[(y * 360 + x) as usize];
        let alpha = f64::from(color.alpha()) * share;
        let channels = [color.red(), color.green(), color.blue()];
        for (value, channel) in pixel.iter_mut().zip(channels) {
            // 화면은 그릴 때마다 8비트로 반올림한다.
            *value = (*value * (1.0 - alpha) + f64::from(channel) * 255.0 * alpha).round();
        }
    };
    let inside = |[left, top, right, bottom]: [i32; 4]| {
        (top..bottom).flat_map(move |y| (left..right).map(move |x| [x, y]))
    };
    let (bounds, scale) = ([0, 0, 360, 150], [2.5; 2]);
    for (item, outer) in scene
        .boxes()
        .iter()
        .zip([[40, 35, 150, 110], [200, 40, 325, 110]])
    {
        for is_inset in [false, true] {
            if is_inset && let Some(color) = item.paint().color() {
                inside(outer).for_each(|at| blend(at, color, 1.0));
            }
            for paint in scene.shadow_paints(item, outer, bounds, scale, is_inset) {
                for piece in &paint.rects {
                    for at in inside(piece.edges) {
                        let center = at.map(|axis| f64::from(axis) + 0.5);
                        let blur = paint.blur.map_or(1.0, |blur| blur.coverage_at(center));
                        blend(at, paint.color, f64::from(piece.coverage) * blur);
                    }
                }
            }
        }
        for rect in item.border().pixel_rects(outer, scale) {
            inside(rect.edges).for_each(|at| blend(at, rect.color, 1.0));
        }
    }
    let pixels = readback_runtime_scene_samples(&scene, width, height, &samples).unwrap();
    let mut shades = std::collections::BTreeSet::new();
    for ((place, pixel), expected) in samples.iter().zip(&pixels).zip(&expected) {
        for channel in 0..3 {
            let difference = (f64::from(pixel[channel]) - expected[channel]).abs();
            assert!(difference < 2.01, "{place:?} {pixel:?} {expected:?}");
        }
        shades.insert(*pixel);
    }
    assert!(shades.len() > 500, "{}", shades.len());
}

/// 아우트라인은 명령의 차례에 그리므로 뒤에 놓인 상자 위에 보인다. 자른 범위 밖은 그리지 않고 묶음의 불투명도를 따른다.
#[test]
fn wgpu_readback_draws_outlines_above_later_boxes() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = |id: u64, frame: CssRect, [red, green, blue]: [u8; 3]| {
        let paint = RuntimePaint::Opaque(OpaqueCssSrgb::new(red, green, blue));
        RuntimeRenderBox::new(NodeId::new(id).unwrap(), frame, paint, id as u32 - 1)
    };
    let small = CssRect::new(5.0, 5.0, 10.0, 10.0).unwrap();
    let wide = CssRect::new(15.0, 0.0, 20.0, 20.0).unwrap();
    let red = RuntimeSrgbColor::new(1.0, 0.0, 0.0, 1.0).unwrap();
    let side = RuntimeBorderSide::new(2.0, RuntimePaint::Color(red)).unwrap();
    let outline = RuntimeOutline::new(NodeId::new(1).unwrap(), vec![small], side, 1.0).unwrap();
    let clip = CssClip::unconstrained().with_y(CssAxisClip::new(0.0, 17.0).unwrap());
    let scene = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(40.0, 20.0).unwrap(),
        vec![item(1, small, [0, 255, 0]), item(2, wide, [0, 0, 255])],
    )
    .unwrap()
    .with_page_scale_transform(2.0, 1.0)
    .unwrap()
    .with_outlines(vec![outline.with_clip(clip, None)])
    .unwrap();
    let boxes = [
        RuntimePaintCommand::DrawBox { index: 0 },
        RuntimePaintCommand::DrawBox { index: 1 },
    ];
    let line = RuntimePaintCommand::DrawOutline { index: 0 };
    let faded = [
        RuntimePaintCommand::BeginGroup { opacity: 0.5 },
        line,
        RuntimePaintCommand::EndGroup,
    ];
    let points = [(6, 20), (34, 20), (20, 33), (20, 35), (31, 20), (20, 20)];
    let samples = |commands: Vec<RuntimePaintCommand>| {
        let scene = scene.with_texts_and_paint_commands(Vec::new(), commands);
        readback_runtime_scene_samples(&scene.unwrap(), 80, 40, &points).unwrap()
    };
    let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
    let (black, green) = ([0, 0, 0, 255], [0, 255, 0, 255]);
    let solid = samples([&boxes[..], &[line]].concat());
    assert_eq!(solid, [red, red, red, black, blue, green]);
    let half = samples([&boxes[..], &faded].concat());
    let dim = [128, 0, 0, 255];
    assert_eq!(half, [dim, [128, 0, 128, 255], dim, black, blue, green]);
}

/// 모든 종류의 그림을 놓은 장면입니다. 마지막 상자만 화면에 붙어 있고, 나머지는 `by`만큼 옮긴 자리에 놓습니다.
fn painted_scene(
    by: [f32; 2],
    height: f32,
    badge_paint: RuntimePaint,
    boxes: RuntimeScrollBoxes,
) -> RuntimeRenderSnapshot {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
    .with_intrinsic_size_revision(IntrinsicSizeRevision::INITIAL);
    let color = |[red, green, blue, alpha]: [f32; 4]| {
        RuntimeSrgbColor::new(red, green, blue, alpha).unwrap()
    };
    let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let node = |id| NodeId::new(id).unwrap();
    let radii = |radius: f32| RuntimeCornerRadii::new([[radius; 2]; 4]).unwrap();
    let paint = |channels| RuntimePaint::Color(color(channels));
    let moved = |x: f32, y: f32, width, height| rect(x + by[0], y + by[1], width, height);
    let card = RuntimeRenderBox::new(
        node(1),
        moved(6.3, 20.4, 40.0, 30.5),
        paint([0.9, 0.8, 0.2, 1.0]),
        0,
    );
    let inner = RuntimeRenderBox::new(
        node(2),
        moved(3.0, 40.0, 50.0, 18.0),
        paint([0.1, 0.4, 0.8, 0.7]),
        1,
    );
    let clip =
        CssClip::unconstrained().with_y(CssAxisClip::new(41.3 + by[1], 70.0 + by[1]).unwrap());
    let photo = RuntimeRenderBox::new(
        node(3),
        moved(50.0, 30.0, 20.0, 24.0),
        RuntimePaint::None,
        2,
    );
    let badge = RuntimeRenderBox::new(node(4), rect(60.0, 2.0, 12.0, 9.0), badge_paint, 3);
    let image = RuntimeRenderImage::new_with_object_style(
        node(3),
        RuntimeImageResourceKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            IntrinsicSizeRevision::INITIAL,
        ),
        2,
        2,
        Arc::from([
            0_u8, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 90, 90, 90, 255,
        ]),
        RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
        StyleRevision::INITIAL,
    );
    let mask: Vec<u8> = (0..120_u32).map(|index| (index * 37 % 256) as u8).collect();
    let glyph = RuntimeGlyphBitmap::new(12, 10, 0, 0, 0, 0, Arc::from(mask)).unwrap();
    let text = RuntimeRenderText::new(
        node(1),
        key,
        10.0 + by[0],
        44.0 + by[1],
        2.5,
        color([0.0, 0.0, 0.0, 1.0]),
        CssClip::unconstrained(),
        vec![glyph],
    )
    .unwrap()
    .with_rects(vec![RuntimeTextRect::new(
        rect(8.0, 1.0, 14.0, 6.0),
        color([1.0, 1.0, 1.0, 0.5]),
        1,
    )])
    .unwrap();
    let shadow = RuntimeBoxShadow::new([2.0, 3.0], 9.0, 1.0, color([0.0, 0.2, 0.5, 0.9]));
    let side = RuntimeBorderSide::new(2.0, paint([0.8, 0.3, 0.5, 1.0])).unwrap();
    let side = side.with_style(RuntimeBorderStyle::Dashed);
    let outline = RuntimeOutline::new(node(3), vec![moved(50.0, 30.0, 20.0, 24.0)], side, 1.0);
    let round = RuntimeRoundedClip::new(moved(3.0, 38.0, 44.0, 24.0), radii(9.0), [0.0; 4], None);
    let inside = (boxes != RuntimeScrollBoxes::default()).then_some(0);
    let round = round.unwrap().with_scroll_box(inside);
    let page = RuntimePage::new([76.0, 80.0], [true; 2], [node(4)].into());
    let page = page.unwrap().with_scroll_boxes(boxes);
    RuntimeRenderSnapshot::new(
        key,
        CssSize::new(76.0, height).unwrap(),
        vec![
            card.with_corner_radii(radii(8.0)).with_shadows(0..1),
            inner.with_clip(clip).with_rounded_clip(Some(0)),
            photo.with_corner_radii(radii(6.0)),
            badge,
        ],
    )
    .unwrap()
    .with_rounded_clips(vec![round])
    .unwrap()
    .with_box_shadows(vec![shadow.unwrap()])
    .unwrap()
    .with_outlines(vec![outline.unwrap()])
    .unwrap()
    .with_page(page)
    .with_images(vec![image.unwrap()])
    .unwrap()
    .with_texts_and_paint_commands(
        vec![text],
        vec![
            RuntimePaintCommand::DrawBox { index: 0 },
            RuntimePaintCommand::DrawText { index: 0 },
            RuntimePaintCommand::DrawBox { index: 1 },
            RuntimePaintCommand::DrawBox { index: 2 },
            RuntimePaintCommand::DrawImage { index: 0 },
            RuntimePaintCommand::DrawOutline { index: 0 },
            RuntimePaintCommand::DrawBox { index: 3 },
        ],
    )
    .unwrap()
    .with_page_scale_transform(2.5, 1.0)
    .unwrap()
}

/// 문서를 옮긴 화면은 큰 화면에 통째로 그린 문서의 같은 구간과 같다. 화면에 붙은 상자는 움직이지 않는다. 스크롤 상자를
/// 움직이면 상자의 창에 같은 구간이 보이고, 창 밖에는 아무것도 그리지 않는다.
#[test]
fn wgpu_readback_scrolls_the_page_by_whole_pixels() {
    let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let node = |id| NodeId::new(id).unwrap();
    let scene = |height, badge_paint, boxes| painted_scene([0.0; 2], height, badge_paint, boxes);
    let [width, tall, short] = [190_u32, 200, 80];
    let read = |scene: &RuntimeRenderSnapshot, height: u32| {
        let points = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let points: Vec<_> = points.collect();
        readback_runtime_scene_samples(scene, width, height, &points).unwrap()
    };
    let still = RuntimeScrollBoxes::default;
    let whole = read(&scene(80.0, RuntimePaint::None, still()), tall);
    let red = RuntimeSrgbColor::new(0.9, 0.1, 0.4, 1.0).unwrap();
    let screen = scene(32.0, RuntimePaint::Color(red), still());
    assert_eq!(screen.page_scroll_limit_px(), [0, 120]);
    let top = read(&screen, short);
    let is_badge =
        |index: usize| (150..180).contains(&(index % 190)) && (5..28).contains(&(index / 190));
    for scroll in [0, 1, 37, 53, 120] {
        let moved = screen.clone().with_page_scroll_px([9, scroll]);
        assert_eq!(moved.page_scroll_px(), [0, scroll]);
        for (index, pixel) in read(&moved, short).into_iter().enumerate() {
            let expected = match is_badge(index) {
                true => top[index],
                false => whole[index + scroll as usize * width as usize],
            };
            let place = [index % 190, index / 190];
            // 이미지를 늘리면서 보간한 색은 화면의 자리에 따라 한 단계 다를 수 있다.
            let is_same = pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(is_same, "{scroll} {place:?} {pixel:?} {expected:?}");
        }
    }
    let end = screen.with_page_scroll_px([0, 400]);
    assert_eq!(end.page_scroll_px(), [0, 120]);

    let port = rect(4.0, 22.0, 44.0, 30.0);
    let clip = CssClip::unconstrained()
        .with_x(CssAxisClip::new(4.0, 48.0).unwrap())
        .with_y(CssAxisClip::new(22.0, 52.0).unwrap());
    let scroller = RuntimeScrollBox::new(
        node(9),
        None,
        clip,
        port,
        [4.0, 22.0, 76.0, 80.0],
        [true; 2],
    );
    let inside = [1, 2, 3].map(|id| (node(id), 0));
    let boxes = RuntimeScrollBoxes::new(
        vec![RuntimeMover::Scroll(scroller.unwrap())],
        inside.into(),
        [(node(1), 0)].into(),
    );
    let mut screen = scene(80.0, RuntimePaint::None, boxes.unwrap());
    let target = RuntimeScrollTarget::Box(node(9));
    assert_eq!(screen.scroll_state(target).unwrap().end, [70, 70]);
    for at in [[0, 0], [13, 0], [0, 41], [7, 33], [70, 70]] {
        screen.set_scroll_px(target, at);
        for (index, pixel) in read(&screen, tall).into_iter().enumerate() {
            let place = [index % 190, index / 190];
            let is_inside = (10..120).contains(&place[0]) && (55..130).contains(&place[1]);
            let [x, y] = [0, 1].map(|axis| place[axis] + at[axis] as usize);
            // 왼쪽 위의 구석에는 아무것도 없다.
            let expected = if is_inside {
                whole[y * 190 + x]
            } else {
                whole[0]
            };
            let is_same = pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(is_same, "{at:?} {place:?} {pixel:?} {expected:?}");
        }
    }
}

/// `boxes`의 상자와 `texts`의 글을 오른쪽과 아래로 `by`만큼 옮긴 자리에 붙입니다.
pub(super) fn stuck_boxes(boxes: &[u64], texts: &[u64], by: [f32; 2]) -> RuntimeScrollBoxes {
    let far = 9_999.0;
    let sticky = RuntimeStickyBox::new(
        None,
        CssClip::unconstrained(),
        [0.0, 0.0, 1.0, 1.0],
        [-far, -far, far, far],
        [Some(by[0]), Some(by[1]), None, None],
    );
    let inside = |nodes: &[u64]| {
        let nodes = nodes.iter().map(|id| (NodeId::new(*id).unwrap(), 0));
        nodes.collect::<std::collections::BTreeMap<_, _>>()
    };
    let movers = vec![RuntimeMover::Sticky(sticky.unwrap())];
    RuntimeScrollBoxes::new(movers, inside(boxes), inside(texts)).unwrap()
}

/// 창의 가장자리에 붙은 상자는 처음부터 그 자리에 놓은 상자와 같게 그린다. 소수 자리에서도 픽셀에 맞춘 결과가 같다.
#[test]
fn wgpu_readback_paints_sticky_boxes_where_they_stick() {
    let points = (0..200).flat_map(|y| (0..190).map(move |x| (x, y)));
    let points: Vec<_> = points.collect();
    let read = |scene: &_| readback_runtime_scene_samples(scene, 190, 200, &points).unwrap();
    let first = read(&painted_scene(
        [0.0; 2],
        80.0,
        RuntimePaint::None,
        RuntimeScrollBoxes::default(),
    ));
    for by in [[0.0, 4.0], [3.3, 5.5], [0.1, 9.1]] {
        let still = RuntimeScrollBoxes::default();
        let expected = read(&painted_scene(by, 80.0, RuntimePaint::None, still));
        let boxes = stuck_boxes(&[1, 2, 3], &[1], by);
        let shown = read(&painted_scene([0.0; 2], 80.0, RuntimePaint::None, boxes));
        assert!(shown == expected, "{by:?}");
        assert!(shown != first, "{by:?}");
    }
}

/// 상자 1, 2, 3과 글 1을 담은 상자를 `scale`배로 키우고 `shift`만큼 옮깁니다.
fn transformed(scale: f64, shift: [f64; 2]) -> RuntimeScrollBoxes {
    let item = RuntimeTransformedBox::new(
        None,
        CssClip::unconstrained(),
        [0.0; 2],
        [scale, 0.0, 0.0, scale],
        shift,
    );
    let inside = |ids: &[u64]| {
        let nodes = ids.iter().map(|id| (NodeId::new(*id).unwrap(), 0));
        nodes.collect::<std::collections::BTreeMap<_, _>>()
    };
    let movers = vec![RuntimeMover::Transform(item.unwrap())];
    RuntimeScrollBoxes::new(movers, inside(&[1, 2, 3]), inside(&[1])).unwrap()
}

/// 정수 픽셀만큼 옮긴 상자와 글은 처음부터 그 자리에 놓은 것과 같게 그린다.
#[test]
fn wgpu_readback_moves_boxes_by_whole_pixels() {
    let points = (0..200).flat_map(|y| (0..190).map(move |x| (x, y)));
    let points: Vec<_> = points.collect();
    let read = |scene: &_| readback_runtime_scene_samples(scene, 190, 200, &points).unwrap();
    let still = RuntimeScrollBoxes::default;
    let first = read(&painted_scene([0.0; 2], 80.0, RuntimePaint::None, still()));
    for by in [[2.0, 4.0], [-1.2, 0.4]] {
        let expected = read(&painted_scene(by, 80.0, RuntimePaint::None, still()));
        let boxes = transformed(1.0, by.map(f64::from));
        let shown = read(&painted_scene([0.0; 2], 80.0, RuntimePaint::None, boxes));
        let is_same = |(shown, expected): (&[u8; 4], &[u8; 4])| {
            let mut channels = shown.iter().zip(expected);
            channels.all(|(shown, expected)| shown.abs_diff(*expected) <= 1)
        };
        assert!(shown.iter().zip(&expected).all(is_same), "{by:?}");
        assert!(shown != first, "{by:?}");
    }
}

/// 배율이 1인 화면에서 상자를 두 배로 키우면 배율이 2인 화면과 같게 그린다. 반 픽셀만 옮기면 가장자리가 반만 덮인다.
#[test]
fn wgpu_readback_scales_boxes_borders_shadows_and_images() {
    let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let node = |id| NodeId::new(id).unwrap();
    let paint = |[red, green, blue]: [f32; 3]| {
        RuntimePaint::Color(RuntimeSrgbColor::new(red, green, blue, 1.0).unwrap())
    };
    let radii = |radius: f32| RuntimeCornerRadii::new([[radius; 2]; 4]).unwrap();
    let scene = |boxes: RuntimeScrollBoxes, page_scale: f32| {
        let document = HostDocument::new().unwrap().snapshot();
        let sizes = IntrinsicSizeRevision::INITIAL;
        let key = RuntimeRenderKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        )
        .with_intrinsic_size_revision(sizes);
        let side = RuntimeBorderSide::new(2.0, paint([0.1, 0.3, 0.5])).unwrap();
        let card = RuntimeRenderBox::new(
            node(1),
            rect(8.0, 6.0, 30.0, 20.0),
            paint([0.9, 0.8, 0.2]),
            0,
        );
        let frame = RuntimeRenderBox::new(
            node(2),
            rect(48.0, 8.0, 24.0, 16.0),
            paint([0.2, 0.7, 0.4]),
            1,
        );
        let photo =
            RuntimeRenderBox::new(node(3), rect(12.0, 34.0, 20.0, 18.0), RuntimePaint::None, 2);
        let shadow = RuntimeBoxShadow::new(
            [1.0, 2.0],
            4.0,
            1.0,
            RuntimeSrgbColor::new(0.0, 0.2, 0.5, 0.9).unwrap(),
        );
        let source = RuntimeImageResourceKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            sizes,
        );
        let pixels = [
            0_u8, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 90, 90, 90, 255,
        ];
        let image = RuntimeRenderImage::new_with_object_style(
            node(3),
            source,
            2,
            2,
            Arc::from(pixels),
            RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
            StyleRevision::INITIAL,
        );
        let page = RuntimePage::new([80.0, 60.0], [true; 2], Default::default());
        RuntimeRenderSnapshot::new(
            key,
            CssSize::new(160.0 / page_scale, 120.0 / page_scale).unwrap(),
            vec![
                card.with_corner_radii(radii(6.0)).with_shadows(0..1),
                frame.with_border(RuntimeBorder::new(side, side, side, side)),
                photo.with_corner_radii(radii(4.0)),
            ],
        )
        .unwrap()
        .with_box_shadows(vec![shadow.unwrap()])
        .unwrap()
        .with_page(page.unwrap().with_scroll_boxes(boxes))
        .with_images(vec![image.unwrap()])
        .unwrap()
        .with_page_scale_transform(page_scale, 1.0)
        .unwrap()
    };
    let points = (0..120).flat_map(|y| (0..160).map(move |x| (x, y)));
    let points: Vec<_> = points.collect();
    let read = |scene: &_| readback_runtime_scene_samples(scene, 160, 120, &points).unwrap();
    let expected = read(&scene(RuntimeScrollBoxes::default(), 2.0));
    let shown = read(&scene(transformed(2.0, [0.0; 2]), 1.0));
    for (index, (shown, expected)) in shown.iter().zip(&expected).enumerate() {
        let is_same = shown.iter().zip(expected).all(|(a, b)| a.abs_diff(*b) <= 3);
        assert!(
            is_same,
            "{} {} {shown:?} {expected:?}",
            index % 160,
            index / 160
        );
    }
    let still = read(&scene(RuntimeScrollBoxes::default(), 1.0));
    assert!(shown != still);

    // 테두리의 왼쪽 끝은 x = 48이다. 배경은 검정이다.
    let half = read(&scene(transformed(1.0, [0.5, 0.0]), 1.0));
    let at = |pixels: &[[u8; 4]], x: usize| pixels[16 * 160 + x];
    let line = at(&still, 48);
    assert_eq!(at(&half, 49), line);
    // 배경을 반만 칠한 위에 테두리를 반만 칠한다.
    let (fill, faded) = (at(&still, 60), at(&half, 48));
    for channel in 0..3 {
        let expected = line[channel] / 2 + fill[channel] / 4;
        assert!(
            faded[channel].abs_diff(expected) <= 2,
            "{faded:?} {expected}"
        );
    }
}

/// 이미지를 90도의 배수로 돌리면 돌리지 않은 이미지의 픽셀이 자리만 바꾼다.
#[test]
fn wgpu_readback_turns_images() {
    let node = NodeId::new(1).unwrap();
    let scene = |boxes: RuntimeScrollBoxes| {
        let document = HostDocument::new().unwrap().snapshot();
        let sizes = IntrinsicSizeRevision::INITIAL;
        let key = RuntimeRenderKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        )
        .with_intrinsic_size_revision(sizes);
        let frame = CssRect::new(6.0, 4.0, 20.0, 20.0).unwrap();
        let photo = RuntimeRenderBox::new(node, frame, RuntimePaint::None, 0);
        let source = RuntimeImageResourceKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            sizes,
        );
        let pixels = [
            0_u8, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 90, 90, 90, 255,
        ];
        let image = RuntimeRenderImage::new_with_object_style(
            node,
            source,
            2,
            2,
            Arc::from(pixels),
            RuntimeImageObjectStyle::parse("fill", "50% 50%", "auto").unwrap(),
            StyleRevision::INITIAL,
        );
        let page = RuntimePage::new([40.0, 30.0], [true; 2], Default::default());
        RuntimeRenderSnapshot::new(key, CssSize::new(40.0, 30.0).unwrap(), vec![photo])
            .unwrap()
            .with_page(page.unwrap().with_scroll_boxes(boxes))
            .with_images(vec![image.unwrap()])
            .unwrap()
            .with_page_scale_transform(1.0, 1.0)
            .unwrap()
    };
    let points = (0..30).flat_map(|y| (0..40).map(move |x| (x, y)));
    let points: Vec<_> = points.collect();
    let read = |scene: &_| readback_runtime_scene_samples(scene, 40, 30, &points).unwrap();
    let still = read(&scene(RuntimeScrollBoxes::default()));
    // 상자 안에서 잰 자리와, 돌리기 전에 그 자리에 있던 픽셀
    type Source = fn(usize, usize) -> [usize; 2];
    let turns: [([f64; 4], [f64; 2], Source); 3] = [
        ([0.0, 1.0, -1.0, 0.0], [20.0, 0.0], |x, y| [y, 19 - x]),
        ([-1.0, 0.0, 0.0, -1.0], [20.0, 20.0], |x, y| {
            [19 - x, 19 - y]
        }),
        ([-1.0, 0.0, 0.0, 1.0], [20.0, 0.0], |x, y| [19 - x, y]),
    ];
    for (matrix, shift, source) in turns {
        let origin = [6.0, 4.0];
        let item =
            RuntimeTransformedBox::new(None, CssClip::unconstrained(), origin, matrix, shift);
        let inside = std::collections::BTreeMap::from([(node, 0)]);
        let movers = vec![RuntimeMover::Transform(item.unwrap())];
        let boxes = RuntimeScrollBoxes::new(movers, inside.clone(), inside).unwrap();
        let shown = read(&scene(boxes));
        assert!(shown != still, "{matrix:?}");
        for (index, pixel) in shown.iter().enumerate() {
            let (x, y) = (index % 40, index / 40);
            let is_inside = (6..26).contains(&x) && (4..24).contains(&y);
            let expected = match is_inside {
                true => {
                    let [x, y] = source(x - 6, y - 4);
                    still[(y + 4) * 40 + x + 6]
                }
                false => still[index],
            };
            let is_same = pixel.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 2);
            assert!(is_same, "{matrix:?} {x} {y} {pixel:?} {expected:?}");
        }
    }
}
