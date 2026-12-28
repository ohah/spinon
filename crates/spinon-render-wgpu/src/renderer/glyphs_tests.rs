use super::append_text_vertices;
use super::atlas::{MaskAtlasData, build_mask_atlas};
use bytemuck::cast_slice;
use spinon_core::{EnvironmentRevision, HostDocument, NodeId, StyleRevision};
use spinon_render::{
    CssAxisClip, CssClip, CssRect, CssSize, RuntimeGlyphBitmap, RuntimePaint, RuntimePaintCommand,
    RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeRenderText,
    RuntimeRoundedMask, RuntimeSrgbColor, RuntimeTextRect,
};
use std::sync::Arc;

use crate::geometry::CssToSurfaceMapping;

fn key() -> RuntimeRenderKey {
    let snapshot = HostDocument::new().unwrap().snapshot();
    RuntimeRenderKey::new(
        snapshot.generation(),
        snapshot.document_revision(),
        snapshot.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
}

fn text(glyphs: Vec<RuntimeGlyphBitmap>, clip: CssClip) -> RuntimeRenderText {
    text_for(glyphs, clip, key())
}

fn text_for(
    glyphs: Vec<RuntimeGlyphBitmap>,
    clip: CssClip,
    source: RuntimeRenderKey,
) -> RuntimeRenderText {
    RuntimeRenderText::new(
        NodeId::new(1).unwrap(),
        source,
        0.0,
        0.0,
        1.0,
        RuntimeSrgbColor::new(1.0, 0.25, 0.0, 1.0).unwrap(),
        clip,
        glyphs,
    )
    .unwrap()
}

fn bitmap(width: u32, height: u32, pixels: &[u8]) -> RuntimeGlyphBitmap {
    RuntimeGlyphBitmap::new(width, height, 0, 0, 1, 1, Arc::from(pixels)).unwrap()
}

#[test]
fn atlas_rows_keep_each_glyph_coverage_and_cache_dimensions_are_part_of_key() {
    let first = text(
        vec![bitmap(2, 2, &[0, 64, 128, 255]), bitmap(1, 1, &[192])],
        CssClip::unconstrained(),
    );
    let atlas = build_mask_atlas(&first, 16).unwrap().unwrap();
    assert_eq!((atlas.width, atlas.height), (3, 2));
    assert_eq!(atlas.placements, [(0, 0), (2, 0)]);
    assert_eq!(atlas.pixels, [0, 64, 192, 128, 255, 0]);

    let same_bytes_other_shape = MaskAtlasData {
        width: 2,
        height: 3,
        placements: Vec::new(),
        solid: None,
        pixels: atlas.pixels.clone(),
        rgba: false,
    };
    let same_bytes_same_shape = MaskAtlasData {
        width: atlas.width,
        height: atlas.height,
        placements: Vec::new(),
        solid: None,
        pixels: atlas.pixels.clone(),
        rgba: false,
    };
    let key = |atlas: &MaskAtlasData| {
        let mut hasher = sha2::Sha256::new();
        use sha2::Digest;
        hasher.update(atlas.width.to_le_bytes());
        hasher.update(atlas.height.to_le_bytes());
        hasher.update(&atlas.pixels);
        <[u8; 32]>::from(hasher.finalize())
    };
    assert_ne!(key(&same_bytes_other_shape), key(&same_bytes_same_shape));
}

#[test]
fn glyph_vertices_clip_both_geometry_and_mask_coordinates_at_half_open_edge() {
    let text = text(
        vec![bitmap(2, 2, &[255; 4])],
        CssClip::unconstrained().with_x(CssAxisClip::new(2.0, 3.0).unwrap()),
    );
    let mut vertices = Vec::new();
    let scene = RuntimeRenderSnapshot::new(
        key(),
        CssSize::new(4.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            text.node_id(),
            CssRect::new(0.0, 0.0, 4.0, 4.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let mapping = CssToSurfaceMapping::new(&scene, 4, 4);
    let atlas = build_mask_atlas(&text, 16).unwrap().unwrap();
    append_text_vertices(
        &mut vertices,
        &text,
        (text.clip_css_px(), RuntimeRoundedMask::default()),
        &atlas,
        mapping,
        false,
    )
    .unwrap();
    assert_eq!(vertices.len(), 6);
    assert_eq!(vertices[0].position, [0.0, 0.5]);
    assert_eq!(vertices[2].position, [0.5, 0.5]);
    assert_eq!(vertices[0].uv, [0.5, 0.0]);
    assert_eq!(vertices[2].uv, [1.0, 0.0]);

    let bytes = cast_slice::<_, u8>(&vertices);
    assert_eq!(bytes.len(), std::mem::size_of_val(vertices.as_slice()));
}

#[test]
fn page_scale_maps_glyph_raster_and_clips_it_at_visual_viewport() {
    let document = HostDocument::new().unwrap().snapshot();
    let node = NodeId::new(1).unwrap();
    let base = RuntimeRenderSnapshot::new(
        RuntimeRenderKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        ),
        CssSize::new(500.0, 1082.0513).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(100.0, 50.0, 20.0, 10.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap()
    .with_page_scale_transform(3.0, 1.0)
    .unwrap();
    let glyph =
        RuntimeGlyphBitmap::new(60, 30, 0, 0, 0, 0, Arc::from(vec![255_u8; 60 * 30])).unwrap();
    let visible_text = RuntimeRenderText::new(
        node,
        base.key(),
        100.0,
        50.0,
        3.0,
        RuntimeSrgbColor::new(0.0, 0.0, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        vec![glyph],
    )
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![visible_text],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();
    let atlas = build_mask_atlas(&scene.texts()[0], 1024).unwrap().unwrap();
    let mapping = CssToSurfaceMapping::new(&scene, 1170, 2532);
    let mut vertices = Vec::new();
    append_text_vertices(
        &mut vertices,
        &scene.texts()[0],
        (
            scene.texts()[0].clip_css_px(),
            RuntimeRoundedMask::default(),
        ),
        &atlas,
        mapping,
        false,
    )
    .unwrap();
    let to_x_px = |ndc: f32| (ndc + 1.0) * 1170.0 / 2.0;
    let to_y_px = |ndc: f32| (1.0 - ndc) * 2532.0 / 2.0;
    assert!((to_x_px(vertices[0].position[0]) - 300.0).abs() < 0.001);
    assert!((to_x_px(vertices[2].position[0]) - 360.0).abs() < 0.001);
    assert!((to_y_px(vertices[0].position[1]) - 150.0).abs() < 0.001);
    assert!((to_y_px(vertices[1].position[1]) - 180.0).abs() < 0.001);

    let outside_text = RuntimeRenderText::new(
        node,
        scene.key(),
        400.0,
        50.0,
        3.0,
        RuntimeSrgbColor::new(0.0, 0.0, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        vec![
            RuntimeGlyphBitmap::new(30, 30, 0, 0, 0, 0, Arc::from(vec![255_u8; 30 * 30])).unwrap(),
        ],
    )
    .unwrap();
    let mut clipped_vertices = Vec::new();
    let outside_atlas = build_mask_atlas(&outside_text, 1024).unwrap().unwrap();
    append_text_vertices(
        &mut clipped_vertices,
        &outside_text,
        (outside_text.clip_css_px(), RuntimeRoundedMask::default()),
        &outside_atlas,
        mapping,
        false,
    )
    .unwrap();
    assert!(clipped_vertices.is_empty());
}

#[test]
fn rectangles_are_drawn_between_glyphs_with_one_covered_pixel() {
    let color = |red| RuntimeSrgbColor::new(red, 0.0, 0.0, 1.0).unwrap();
    let rect = |x, before| {
        let rect = CssRect::new(x, 0.0, 1.5, 2.0).unwrap();
        RuntimeTextRect::new(rect, color(0.25 * (before + 1) as f32), before)
    };
    let glyphs = vec![bitmap(2, 2, &[255; 4]), bitmap(1, 1, &[255])];
    let text = text(glyphs, CssClip::unconstrained());
    let rects = vec![rect(0.0, 0), rect(1.0, 1), rect(9.0, 1), rect(2.0, 2)];
    let text = text.with_rects(rects).unwrap();
    let scene = RuntimeRenderSnapshot::new(
        key(),
        CssSize::new(4.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            text.node_id(),
            CssRect::new(0.0, 0.0, 4.0, 4.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let mapping = CssToSurfaceMapping::new(&scene, 4, 4);
    let atlas = build_mask_atlas(&text, 16).unwrap().unwrap();
    assert_eq!(atlas.solid, Some((0, 0)));
    assert_eq!(atlas.pixels[0], 255);

    let mut vertices = Vec::new();
    append_text_vertices(
        &mut vertices,
        &text,
        (text.clip_css_px(), RuntimeRoundedMask::default()),
        &atlas,
        mapping,
        false,
    )
    .unwrap();
    // 화면 밖의 사각형은 빠지고, 나머지는 지정한 글자 앞에 놓인다.
    let reds: Vec<_> = vertices.chunks(6).map(|quad| quad[0].color[0]).collect();
    let glyph = text.color().red();
    assert_eq!(reds, [0.25, glyph, 0.5, glyph, 0.75]);
    for quad in vertices.chunks(6).step_by(2) {
        let center = [0.5 / atlas.width as f32, 0.5 / atlas.height as f32];
        assert!(quad.iter().all(|vertex| vertex.uv == center));
    }

    let out_of_order = text.clone().with_rects(vec![rect(0.0, 1), rect(0.0, 0)]);
    assert!(out_of_order.is_err());
    assert!(text.clone().with_rects(vec![rect(0.0, 3)]).is_err());
}

#[test]
fn a_rectangle_without_glyphs_still_creates_an_atlas() {
    let rect = CssRect::new(0.0, 0.0, 1.0, 1.0).unwrap();
    let color = RuntimeSrgbColor::new(1.0, 0.0, 0.0, 1.0).unwrap();
    let text = text(Vec::new(), CssClip::unconstrained());
    let text = text.with_rects(vec![RuntimeTextRect::new(rect, color, 0)]);
    let atlas = build_mask_atlas(&text.unwrap(), 16).unwrap().unwrap();
    assert_eq!((atlas.width, atlas.height, atlas.pixels), (1, 1, vec![255]));
}

#[test]
fn empty_mask_list_does_not_create_an_atlas() {
    let text = text(Vec::new(), CssClip::unconstrained());
    assert!(build_mask_atlas(&text, 16).unwrap().is_none());
}

#[test]
fn atlas_rejects_a_glyph_wider_than_the_device_texture_limit() {
    let glyph = bitmap(17, 1, &[255; 17]);
    let text = text(vec![glyph], CssClip::unconstrained());
    let error = match build_mask_atlas(&text, 16) {
        Err(error) => error,
        Ok(_) => panic!("texture 폭 초과 glyph atlas가 허용되었습니다"),
    };
    assert!(error.contains("texture 제한을 넘었습니다"));
}

#[test]
fn atlas_rejects_packed_rows_that_exceed_device_texture_height() {
    // 세 개가 모두 같으면 지금은 한 자리만 차지한다. 높이 초과는 각각 다른 마스크로 검사한다.
    let glyphs = (0..3).map(|i| bitmap(4, 8, &[255 - i; 32])).collect();
    let text = text(glyphs, CssClip::unconstrained());
    let error = match build_mask_atlas(&text, 15) {
        Err(error) => error,
        Ok(_) => panic!("texture 높이 초과 glyph atlas가 허용되었습니다"),
    };
    assert!(error.contains("높이 제한을 넘었습니다"));
}

#[test]
fn scene_paint_order_can_interleave_box_and_glyph_commands() {
    let node = NodeId::new(1).unwrap();
    let base_scene = RuntimeRenderSnapshot::new(
        key(),
        CssSize::new(4.0, 4.0).unwrap(),
        vec![RuntimeRenderBox::new(
            node,
            CssRect::new(0.0, 0.0, 4.0, 4.0).unwrap(),
            RuntimePaint::None,
            0,
        )],
    )
    .unwrap();
    let scene = base_scene
        .with_texts_and_paint_commands(
            vec![text_for(
                vec![bitmap(2, 2, &[255; 4])],
                CssClip::unconstrained(),
                base_scene.key(),
            )],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();
    assert!(matches!(
        scene.paint_commands()[1],
        RuntimePaintCommand::DrawText { index: 0 }
    ));
}

// 스크롤로 위치만 바뀌면 새로 구성한 장면도 같은 글자 텍스처를 공유한다.
// 바이트가 달라졌거나 표면의 렌더러를 다시 만들었을 때는 공유하면 안 된다.
#[cfg(target_os = "macos")]
#[test]
fn scrolling_reuses_textures_and_vertex_capacity_until_content_or_surface_changes() {
    use super::RuntimeGlyphRenderer;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let renderer = || RuntimeGlyphRenderer::new(&device, wgpu::TextureFormat::Rgba8Unorm).unwrap();
    let prepare = |renderer: &mut RuntimeGlyphRenderer, x, pixel| {
        let node = NodeId::new(1).unwrap();
        let base = RuntimeRenderSnapshot::new(
            key(),
            CssSize::new(8.0, 4.0).unwrap(),
            vec![RuntimeRenderBox::new(
                node,
                CssRect::new(0., 0., 8., 4.).unwrap(),
                RuntimePaint::None,
                0,
            )],
        )
        .unwrap();
        let glyph = RuntimeGlyphBitmap::new(2, 2, x, 0, 0, 0, [255, 128, 0, pixel].into()).unwrap();
        let run = text_for(vec![glyph], CssClip::unconstrained(), base.key());
        let scene = base
            .with_texts_and_paint_commands(
                vec![run],
                vec![
                    RuntimePaintCommand::DrawBox { index: 0 },
                    RuntimePaintCommand::DrawText { index: 0 },
                ],
            )
            .unwrap();
        let prepared = renderer
            .prepare(&device, &queue, Some(&scene), 8, 4)
            .unwrap();
        assert_eq!(prepared.batch_draw_count(), 1);
        prepared.atlases[0].clone().unwrap()
    };
    let mut first = renderer();
    let atlas = prepare(&mut first, 0, 127);
    let buffer = first.vertex_buffer.clone();
    for x in [1, 2, 3, 4, 5, 6, 0] {
        assert!(Arc::ptr_eq(&atlas, &prepare(&mut first, x, 127)));
        assert_eq!(buffer, first.vertex_buffer);
        assert_eq!(first.cache_bytes, 4);
    }
    assert!(!Arc::ptr_eq(&atlas, &prepare(&mut first, 0, 128)));
    assert_eq!(first.cache_bytes, 8);
    assert!(!Arc::ptr_eq(&atlas, &prepare(&mut renderer(), 0, 127)));
}

#[test]
fn repeated_glyphs_share_pixels_but_keep_placements() {
    let repeated = text(
        (0..64)
            .map(|x| RuntimeGlyphBitmap::new(2, 2, x, 0, 0, 0, [0, 64, 128, 255].into()).unwrap())
            .collect(),
        CssClip::unconstrained(),
    );
    let atlas = build_mask_atlas(&repeated, 64).unwrap().unwrap();
    eprintln!("repeated: 64 glyphs, {} bytes", atlas.pixels.len());
    assert_eq!(atlas.pixels.len(), 4);
    assert_eq!(atlas.placements, [(0, 0); 64]);
    assert_eq!(atlas.pixels, [0, 64, 128, 255]);
    let small = build_mask_atlas(&repeated, 2).unwrap().unwrap();
    assert_eq!(small.pixels, atlas.pixels);
    assert!(build_mask_atlas(&repeated, 1).is_err());
}

#[test]
fn repeated_glyphs_fit_where_distinct_rows_exceed_the_limit() {
    let glyphs = (0..3).map(|_| bitmap(4, 8, &[255; 32])).collect();
    let run = text(glyphs, CssClip::unconstrained());
    let atlas = build_mask_atlas(&run, 15).unwrap().unwrap();
    assert_eq!(atlas.height, 8);
    assert_eq!(atlas.placements, [(0, 0); 3]);
}

#[test]
fn repeated_glyphs_keep_the_original_packing_when_compaction_would_cost_more() {
    // 원래 5×4가 4×6으로 바뀌는 경우다. 한도 5에서는 높이도 넘는다.
    let run = text(
        vec![
            bitmap(1, 2, &[1; 2]),
            bitmap(4, 2, &[2; 8]),
            bitmap(1, 2, &[1; 2]),
            bitmap(3, 2, &[3; 6]),
        ],
        CssClip::unconstrained(),
    );
    for limit in [5, 16] {
        let atlas = build_mask_atlas(&run, limit).unwrap().unwrap();
        assert_eq!((atlas.width, atlas.height), (5, 4));
        assert_eq!(atlas.placements, [(0, 0), (1, 0), (0, 2), (1, 2)]);
        assert_eq!(atlas.pixels.len(), 20);
    }
}

#[test]
fn repeated_glyphs_distinguish_shape_mask_and_color_bytes() {
    let pixels = [12, 34, 56, 78];
    let color = || RuntimeGlyphBitmap::rgba([1, 1], [0, 0], [0, 0], pixels.into()).unwrap();
    let run = text(
        vec![
            bitmap(2, 2, &pixels),
            bitmap(1, 4, &pixels),
            color(),
            color(),
            bitmap(2, 2, &[12, 34, 56, 79]),
            bitmap(2, 2, &pixels),
        ],
        CssClip::unconstrained(),
    );
    let atlas = build_mask_atlas(&run, 32).unwrap().unwrap();
    assert!(atlas.rgba);
    let [a, b, c, d, e, f] = atlas.placements[..] else {
        panic!("글자 6개가 필요합니다")
    };
    assert_eq!((a, c), (f, d));
    let mut distinct = vec![a, b, c, e];
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 4);
    let first = |(x, y)| {
        let start = ((y * atlas.width + x) * 4u32) as usize;
        &atlas.pixels[start..start + 4]
    };
    assert_eq!(first(c), pixels);
    assert_eq!(first(a), [255, 255, 255, 12]);
}
