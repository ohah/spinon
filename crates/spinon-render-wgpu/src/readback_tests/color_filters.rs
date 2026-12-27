use super::*;
use spinon_render::{ColorFilter, RuntimePaintCommand::*};

/// 색이 넘치는 순서, 투명한 바탕, 중첩한 불투명도와 바로 다음 묶음을 실제 GPU에서 확인한다.
#[test]
fn readback_color_filters_clamp_each_step_and_keep_alpha() {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let boxes = (0..4)
        .map(|i| {
            RuntimeRenderBox::new(
                NodeId::new(u64::from(i) + 1).unwrap(),
                CssRect::new(i as f32 * 10., 0., 8., 8.).unwrap(),
                RuntimePaint::Opaque(OpaqueCssSrgb::new(48, 137, 196)),
                i,
            )
        })
        .collect();
    let begin = BeginGroup { opacity: 1. };
    let brighten = FilterGroup(ColorFilter::Brightness(2.));
    let invert = FilterGroup(ColorFilter::Invert(0.75));
    let mut commands = vec![
        begin,
        DrawBox { index: 0 },
        brighten,
        invert,
        EndGroup,
        begin,
        DrawBox { index: 1 },
        invert,
        brighten,
        EndGroup,
        begin,
        BeginGroup { opacity: 0.5 },
        DrawBox { index: 2 },
        EndGroup,
        FilterGroup(ColorFilter::Invert(1.)),
        FilterGroup(ColorFilter::Opacity(0.5)),
        EndGroup,
        begin,
        DrawBox { index: 3 },
    ];
    commands.extend([FilterGroup(ColorFilter::Invert(1.)); ColorFilter::MAX_COUNT]);
    commands.push(EndGroup);
    let scene = RuntimeRenderSnapshot::new(key, CssSize::new(40., 10.).unwrap(), boxes)
        .unwrap()
        .with_texts_and_paint_commands(vec![], commands)
        .unwrap();
    let samples = readback_runtime_scene_samples(
        &scene,
        40,
        10,
        &[(4, 4), (14, 4), (24, 4), (34, 4), (29, 4)],
    )
    .unwrap();
    let expected = [
        [143, 64, 64, 255],
        [255, 245, 186, 255],
        [52, 30, 15, 255],
        [48, 137, 196, 255],
        [0, 0, 0, 255],
    ];
    for (actual, expected) in samples.iter().zip(expected) {
        assert!(
            actual.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1),
            "{actual:?} != {expected:?}"
        );
    }
}
