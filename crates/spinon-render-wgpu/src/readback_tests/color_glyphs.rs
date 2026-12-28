use super::*;

#[test]
fn mixed_glyphs_keep_color_coverage_and_clip() {
    let doc = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let node = NodeId::new(1).unwrap();
    let clip = CssClip::unconstrained().with_x(CssAxisClip::new(0.0, 3.0).unwrap());
    let base = RuntimeRenderSnapshot::new(
        key,
        CssSize::new(4.0, 2.0).unwrap(),
        vec![
            RuntimeRenderBox::new(
                node,
                CssRect::new(0.0, 0.0, 4.0, 2.0).unwrap(),
                RuntimePaint::None,
                0,
            )
            .with_clip(clip),
        ],
    )
    .unwrap();
    let glyphs = vec![
        RuntimeGlyphBitmap::new(1, 1, 0, 0, 0, 0, [128].into()).unwrap(),
        RuntimeGlyphBitmap::rgba(
            [3, 1],
            [1, 0],
            [0, 0],
            [0, 113, 211, 255, 0, 255, 0, 128, 255, 255, 0, 255].into(),
        )
        .unwrap(),
        RuntimeGlyphBitmap::rgba([1, 1], [0, 1], [0, 0], [255, 255, 255, 0].into()).unwrap(),
    ];
    let run = RuntimeRenderText::new(
        node,
        key,
        0.0,
        0.0,
        1.0,
        RuntimeSrgbColor::new(1.0, 0.0, 0.0, 1.0).unwrap(),
        CssClip::unconstrained(),
        glyphs,
    )
    .unwrap();
    let scene = base
        .with_texts_and_paint_commands(
            vec![run],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();
    let pixels =
        readback_runtime_scene_samples(&scene, 4, 2, &[(0, 0), (1, 0), (2, 0), (3, 0), (0, 1)])
            .unwrap();
    assert_eq!(
        pixels,
        [
            [128, 0, 0, 255],
            [0, 113, 211, 255],
            [0, 128, 0, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255]
        ]
    );
}

#[test]
fn repeated_textures_preserve_every_clipped_glyph_over_adjacent_images() {
    let doc = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let source = RuntimeImageResourceKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        IntrinsicSizeRevision::INITIAL,
    );
    let mut boxes = vec![];
    let mut images = vec![];
    for index in 0..2 {
        let node = NodeId::new(index + 1).unwrap();
        boxes.push(RuntimeRenderBox::new(
            node,
            CssRect::new(index as f32 * 64., 0., 64., 2.).unwrap(),
            RuntimePaint::None,
            index as u32,
        ));
        images.push(
            RuntimeRenderImage::new(
                node,
                source,
                64,
                2,
                Arc::from([0u8, 0, 255, 255].repeat(128)),
            )
            .unwrap(),
        );
    }
    let node = NodeId::new(3).unwrap();
    let clip = CssClip::unconstrained().with_x(CssAxisClip::new(1., 127.).unwrap());
    boxes.push(
        RuntimeRenderBox::new(
            node,
            CssRect::new(0., 0., 128., 2.).unwrap(),
            RuntimePaint::None,
            2,
        )
        .with_clip(clip),
    );
    let glyphs = (0..64)
        .map(|i| RuntimeGlyphBitmap::new(2, 2, i * 2, 0, 0, 0, [0, 64, 128, 255].into()).unwrap())
        .collect();
    let run = RuntimeRenderText::new(
        node,
        key,
        0.,
        0.,
        1.,
        RuntimeSrgbColor::new(1., 0., 0., 1.).unwrap(),
        CssClip::unconstrained(),
        glyphs,
    )
    .unwrap();
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(128., 2.).unwrap(), boxes)
        .unwrap()
        .with_images(images)
        .unwrap()
        .with_texts_and_paint_commands(
            vec![run],
            vec![
                RuntimePaintCommand::DrawBox { index: 0 },
                RuntimePaintCommand::DrawImage { index: 0 },
                RuntimePaintCommand::DrawBox { index: 1 },
                RuntimePaintCommand::DrawImage { index: 1 },
                RuntimePaintCommand::DrawBox { index: 2 },
                RuntimePaintCommand::DrawText { index: 0 },
            ],
        )
        .unwrap();
    let points = (0..2)
        .flat_map(|y| (0..128).map(move |x| (x, y)))
        .collect::<Vec<_>>();
    let pixels = readback_runtime_scene_samples(&scene, 128, 2, &points).unwrap();
    assert_eq!(pixels.len(), 256);
    for ((x, y), pixel) in points.into_iter().zip(pixels) {
        let alpha = if (1..127).contains(&x) {
            [0, 64, 128, 255][(y * 2 + x % 2) as usize]
        } else {
            0
        };
        assert_eq!(pixel, [alpha, 0, 255 - alpha, 255], "x={x} y={y}");
    }
}
