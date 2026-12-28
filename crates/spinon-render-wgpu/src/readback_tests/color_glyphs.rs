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
