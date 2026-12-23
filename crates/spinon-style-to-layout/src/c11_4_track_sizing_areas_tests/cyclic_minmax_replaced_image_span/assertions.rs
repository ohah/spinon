use spinon_layout::{
    LayoutGridItemIntrinsicSource, LayoutGridTrackSizingAxis,
    LayoutGridTrackSizingContributionKind as ContributionKind,
    LayoutGridTrackSizingStageKind as StageKind, LayoutIntrinsicMeasurementSource,
};

use super::super::Fixture;
use super::{A, B, C, Case};

pub(super) fn assert_replaced_intrinsic_inputs(
    output: &crate::StyleLayoutOutput,
    fixture: &Fixture,
    case: &Case,
) {
    for item in [A, B, C] {
        let input = output
            .layout
            .grid_item_intrinsic_inputs
            .iter()
            .find(|input| input.node == fixture.nodes[item.id].id())
            .unwrap_or_else(|| panic!("{}: {} intrinsic input missing", case.id, item.id));
        let LayoutGridItemIntrinsicSource::Replaced { natural } = &input.source else {
            panic!(
                "{}: {} did not use replaced intrinsic size",
                case.id, item.id
            );
        };
        let expected_source_order = case
            .order
            .iter()
            .position(|ordered| ordered.id == item.id)
            .expect("image identity belongs to scene");
        assert_eq!(
            input.source_order, expected_source_order,
            "{}: {} DOM source order",
            case.id, item.id
        );
        assert_close(
            natural.width.expect("natural image width"),
            24.0,
            case.id,
            "natural image width",
        );
        assert_close(
            natural.height.expect("natural image height"),
            16.0,
            case.id,
            "natural image height",
        );
        assert_close(
            natural
                .natural_aspect_ratio()
                .expect("natural image aspect ratio"),
            1.5,
            case.id,
            "natural image aspect ratio",
        );
    }
}

pub(super) fn assert_replaced_contributions(
    output: &crate::StyleLayoutOutput,
    fixture: &Fixture,
    trace: &spinon_layout::LayoutGridTrackSizingTrace,
    scene: &str,
) {
    let measurements = &output.layout.intrinsic_measurements;
    for item in [A, B, C] {
        assert!(
            measurements.iter().any(|measurement| {
                measurement.node == fixture.nodes[item.id].id()
                    && matches!(&measurement.source, LayoutIntrinsicMeasurementSource::Replaced { natural }
                        if natural.width.is_some_and(|width| (width - 24.0).abs() <= 1.0 / 64.0)
                            && natural.height.is_some_and(|height| (height - 16.0).abs() <= 1.0 / 64.0))
            }),
            "{scene}: {} replaced measurement missing",
            item.id
        );
        for (axis, expected, span) in [
            (LayoutGridTrackSizingAxis::Columns, item.inline, item.span),
            (LayoutGridTrackSizingAxis::Rows, item.height, 2),
        ] {
            let observed = trace
                .passes
                .iter()
                .filter(|pass| pass.axis == axis)
                .flat_map(|pass| pass.contributions.iter())
                .filter(|contribution| contribution.item == fixture.nodes[item.id].id())
                .map(|contribution| (contribution.kind, contribution.span, contribution.value))
                .collect::<Vec<_>>();
            let passes = trace.passes.iter().filter(|pass| pass.axis == axis);
            let kinds = &[ContributionKind::MinContent, ContributionKind::MaxContent];
            for kind in kinds {
                assert!(
                    passes
                        .clone()
                        .any(|pass| pass.contributions.iter().any(|contribution| {
                            contribution.item == fixture.nodes[item.id].id()
                                && contribution.kind == *kind
                                && contribution.span == span
                                && (contribution.value - expected).abs() <= 1.0 / 64.0
                        })),
                    "{scene}: {axis:?} {} {kind:?} contribution {expected} on span {span} missing; observed: {observed:?}",
                    item.id,
                );
            }
        }
    }
}

pub(super) fn assert_definite_control_stages(
    trace: &spinon_layout::LayoutGridTrackSizingTrace,
    case: &Case,
) {
    assert_eq!(
        trace
            .passes
            .iter()
            .map(|pass| pass.axis)
            .collect::<Vec<_>>(),
        [
            LayoutGridTrackSizingAxis::Columns,
            LayoutGridTrackSizingAxis::Rows
        ],
        "{}: definite control uses one Columns and Rows pass",
        case.id
    );
    assert_eq!(
        stage_bases(&trace.passes[0], StageKind::Initialize, case.id),
        [10.0, 10.0, 10.0],
        "{}: resolved definite column minimum",
        case.id
    );
    assert_eq!(
        stage_bases(&trace.passes[1], StageKind::Initialize, case.id),
        [10.0, 10.0],
        "{}: resolved definite row minimum",
        case.id
    );
    assert_eq!(
        intrinsic_batch_spans(&trace.passes[0]),
        [2, 3],
        "{}: definite column contribution spans",
        case.id
    );
    assert_eq!(
        intrinsic_batch_spans(&trace.passes[1]),
        [2],
        "{}: definite row contribution spans",
        case.id
    );
    assert_eq!(
        stage_bases(
            &trace.passes[0],
            trace.passes[0].stages.last().unwrap().stage,
            case.id
        ),
        case.columns,
        "{}: definite columns remain at their resolved minimum",
        case.id
    );
    assert_eq!(
        stage_bases(
            &trace.passes[1],
            trace.passes[1].stages.last().unwrap().stage,
            case.id
        ),
        case.rows,
        "{}: definite rows remain at their resolved minimum",
        case.id
    );
}

fn intrinsic_batch_spans(pass: &spinon_layout::LayoutGridTrackSizingPassTrace) -> Vec<u16> {
    pass.stages
        .iter()
        .filter_map(|stage| match stage.stage {
            StageKind::IntrinsicItemBatch { span, .. } => Some(span),
            _ => None,
        })
        .collect()
}

fn stage_bases(
    pass: &spinon_layout::LayoutGridTrackSizingPassTrace,
    kind: StageKind,
    scene: &str,
) -> Vec<f32> {
    pass.stages
        .iter()
        .find(|stage| stage.stage == kind)
        .unwrap_or_else(|| panic!("{scene}: missing {kind:?} stage"))
        .tracks
        .iter()
        .filter(|track| !track.is_gutter && !track.is_collapsed)
        .map(|track| track.base_size)
        .collect()
}

pub(super) fn assert_axis_tracks(
    trace: &spinon_layout::LayoutGridTrackSizingTrace,
    axis: LayoutGridTrackSizingAxis,
    expected: &[f32],
    scene: &str,
) {
    let pass = trace
        .passes
        .iter()
        .rfind(|pass| pass.axis == axis)
        .unwrap_or_else(|| panic!("{scene}: missing final {axis:?} pass"));
    let final_stage = pass.stages.last().expect("final track sizing stage");
    let tracks = final_stage
        .tracks
        .iter()
        .filter(|track| !track.is_gutter && !track.is_collapsed)
        .map(|track| track.base_size)
        .collect::<Vec<_>>();
    assert_eq!(
        tracks.len(),
        expected.len(),
        "{scene}: {axis:?} track count"
    );
    for (actual, expected) in tracks.iter().zip(expected) {
        assert_close(*actual, *expected, scene, "track base size");
    }
}

pub(super) fn assert_frame<const N: usize>(
    actual: [f32; N],
    expected: [f32; N],
    scene: &str,
    label: &str,
) {
    for (actual, expected) in actual.iter().zip(expected) {
        assert_close(*actual, expected, scene, label);
    }
}

pub(super) fn assert_close(actual: f32, expected: f32, scene: &str, label: &str) {
    assert!(
        (actual - expected).abs() <= 1.0 / 64.0,
        "{scene}: {label} expected {expected}, got {actual}"
    );
}
