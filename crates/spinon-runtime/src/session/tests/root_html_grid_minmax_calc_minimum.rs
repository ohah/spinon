use super::RuntimeSession;
use spinon_core::{AttributeName, HostNodeKind};
use spinon_layout::{
    LayoutGridTrackSizingAxis, LayoutGridTrackSizingContributionKind,
    LayoutGridTrackSizingStageKind,
};
use spinon_style::{
    ComputedCssGridTrackBreadth, ComputedCssGridTrackSize, ComputedCssMath, CssColorScheme,
    CssMediaEnvironment,
};
use std::{collections::BTreeMap, time::Duration};

const SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-grid-minmax-calc-minimum-runtime.html"
);

struct Scene {
    root_id: &'static str,
    item_id: &'static str,
    payload_id: &'static str,
    root_frame: [f32; 4],
    item_frame: [f32; 4],
    payload_frame: [f32; 4],
    calc_in_columns: bool,
    length_px: f32,
}

const SCENES: [Scene; 4] = [
    Scene {
        root_id: "cyclic-minmax-calc-min-column",
        item_id: "cyclic-minmax-calc-min-column--item",
        payload_id: "cyclic-minmax-calc-min-column--payload",
        root_frame: [0.0, 0.0, 10.0, 10.0],
        item_frame: [0.0, 0.0, 24.0, 10.0],
        payload_frame: [0.0, 0.0, 10.0, 10.0],
        calc_in_columns: true,
        length_px: 4.0,
    },
    Scene {
        root_id: "cyclic-minmax-calc-min-row",
        item_id: "cyclic-minmax-calc-min-row--item",
        payload_id: "cyclic-minmax-calc-min-row--payload",
        root_frame: [0.0, 18.0, 10.0, 10.0],
        item_frame: [0.0, 18.0, 10.0, 22.0],
        payload_frame: [0.0, 18.0, 10.0, 10.0],
        calc_in_columns: false,
        length_px: 2.0,
    },
    Scene {
        root_id: "definite-minmax-calc-min-column",
        item_id: "definite-minmax-calc-min-column--item",
        payload_id: "definite-minmax-calc-min-column--payload",
        root_frame: [0.0, 36.0, 10.0, 10.0],
        item_frame: [0.0, 36.0, 24.0, 10.0],
        payload_frame: [0.0, 36.0, 10.0, 10.0],
        calc_in_columns: true,
        length_px: 4.0,
    },
    Scene {
        root_id: "definite-minmax-calc-min-row",
        item_id: "definite-minmax-calc-min-row--item",
        payload_id: "definite-minmax-calc-min-row--payload",
        root_frame: [0.0, 54.0, 10.0, 10.0],
        item_frame: [0.0, 54.0, 10.0, 22.0],
        payload_frame: [0.0, 54.0, 10.0, 10.0],
        calc_in_columns: false,
        length_px: 2.0,
    },
];

#[test]
fn parsed_root_html_minmax_calc_minimum_matches_all_four_fixed_scenes() {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(SOURCE)
        .expect("고정 Root HTML을 기본 GPU runtime 문서로 파싱해야 한다");
    let mut media = CssMediaEnvironment::MOBILE;
    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("Chrome 비교와 같은 viewport를 설정해야 한다");
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_ready_matches_expected(&session, &layout);
}

#[test]
fn parsed_root_html_minmax_calc_minimum_rejects_and_recovers_in_the_same_session() {
    let source = SOURCE.replace(
        "</head>",
        "<style>@media (prefers-color-scheme: dark) { #cyclic-minmax-calc-min-column { grid-template-columns: minmax(calc(200% + 5px), max-content) !important; } }</style></head>",
    );
    assert_ne!(
        source, SOURCE,
        "test must install its negative media override"
    );
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(&source)
        .expect("고정 Root HTML과 반례 규칙을 파싱해야 한다");
    let mut media = CssMediaEnvironment::MOBILE;
    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("기본 accepted revision 환경을 설정해야 한다");
    let initial = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_ready_matches_expected(&session, &initial);
    let initial_key = initial.completed.as_ref().unwrap().key;

    media.color_scheme = CssColorScheme::Dark;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("calc 상수가 바뀐 거부 revision을 적용해야 한다");
    let rejected = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        rejected.state,
        crate::session::RuntimeLayoutState::Failed,
        "잘못된 calc는 실패해야 한다: {:?}",
        rejected.error
    );
    assert!(
        rejected.completed.is_none(),
        "실패 revision에서 이전 frame을 성공 결과로 다시 게시하면 안 된다"
    );

    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("동일 session의 accepted 입력을 복구해야 한다");
    let recovered = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_ready_matches_expected(&session, &recovered);
    assert_ne!(
        recovered.completed.as_ref().unwrap().key,
        initial_key,
        "복구는 새 layout revision이어야 한다"
    );
}

fn assert_ready_matches_expected(
    session: &RuntimeSession,
    layout: &crate::session::RuntimeLayoutSnapshot,
) {
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "layout error={:?}; cascade={:?}",
        layout.error,
        session.ua_cascade_snapshot().error
    );
    let completed = layout
        .completed
        .as_ref()
        .expect("네 scene 모두 기본 Root HTML layout을 완료해야 한다");
    let render = completed
        .render_snapshot
        .as_ref()
        .expect("네 scene의 기본 render snapshot이 있어야 한다");
    let cascade = session.ua_cascade_snapshot();
    assert_eq!(
        cascade.state,
        super::RuntimeUaCascadeState::Ready,
        "cascade error={:?}",
        cascade.error
    );
    let cascade_completed = cascade.completed.expect("computed style이 있어야 한다");
    assert_eq!(completed.key, cascade_completed.key);
    let render_key = render.key();
    assert_eq!(render_key.generation().get(), completed.key.generation);
    assert_eq!(
        render_key.document_revision().get(),
        completed.key.document_revision
    );
    assert_eq!(
        render_key.render_tree_revision().get(),
        completed.key.render_tree_revision
    );
    assert_eq!(render_key.style_revision(), completed.key.style_revision);
    assert_eq!(
        render_key.environment_revision().get(),
        completed.key.environment_revision
    );

    let node_ids = node_ids_by_html_id(session);
    for scene in &SCENES {
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.root_id),
            scene.root_frame,
            scene.root_id,
        );
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.item_id),
            scene.item_frame,
            scene.item_id,
        );
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.payload_id),
            scene.payload_frame,
            scene.payload_id,
        );
        assert_used_tracks_and_calc_passes(completed, &node_ids, scene);
    }

    let grids = cascade_completed.roots[0]
        .styles
        .elements
        .iter()
        .filter_map(|style| style.grid_layout.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(
        grids.len(),
        SCENES.len(),
        "각 scene의 computed Grid가 있어야 한다"
    );
    for (grid, scene) in grids.into_iter().zip(&SCENES) {
        let tracks: &[ComputedCssGridTrackSize] = if scene.calc_in_columns {
            grid.columns.as_ref()
        } else {
            grid.rows.as_ref()
        };
        let [
            ComputedCssGridTrackSize::MinMax {
                min: ComputedCssGridTrackBreadth::Calc(expression),
                max: ComputedCssGridTrackBreadth::MaxContent,
            },
        ] = tracks
        else {
            panic!(
                "{} typed minmax track not retained: {tracks:?}",
                scene.root_id
            );
        };
        assert_eq!(
            expression,
            &ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(2.0),
                ComputedCssMath::LengthPx(scene.length_px),
            ]),
            "{} typed calc minimum",
            scene.root_id
        );
    }
}

fn assert_used_tracks_and_calc_passes(
    completed: &crate::session::RuntimeLayoutCompleted,
    node_ids: &BTreeMap<String, u64>,
    scene: &Scene,
) {
    let diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("fixture feature should expose track-sizing diagnostics");
    assert_eq!(diagnostics.traces.len(), SCENES.len());
    let node_id = node_ids
        .get(scene.root_id)
        .unwrap_or_else(|| panic!("{} parsed DOM node exists", scene.root_id));
    let trace = diagnostics
        .traces
        .iter()
        .find(|trace| trace.node.get() == *node_id)
        .unwrap_or_else(|| panic!("{} track-sizing trace exists", scene.root_id));

    let expected_columns = if scene.calc_in_columns { 24.0 } else { 10.0 };
    let expected_rows = if scene.calc_in_columns { 10.0 } else { 22.0 };
    assert_resolved_axis(
        &trace.used_columns,
        expected_columns,
        scene.root_id,
        "columns",
    );
    assert_resolved_axis(&trace.used_rows, expected_rows, scene.root_id, "rows");

    let calc_axis = if scene.calc_in_columns {
        LayoutGridTrackSizingAxis::Columns
    } else {
        LayoutGridTrackSizingAxis::Rows
    };
    let mut passes = trace
        .passes
        .iter()
        .filter(|pass| pass.axis == calc_axis)
        .collect::<Vec<_>>();
    passes.sort_by_key(|pass| pass.sequence);
    assert!(
        !passes.is_empty(),
        "{} calc-axis trace exists",
        scene.root_id
    );
    let final_pass = *passes.last().unwrap();
    let intrinsic_complete = final_pass
        .stages
        .iter()
        .find(|stage| stage.stage == LayoutGridTrackSizingStageKind::IntrinsicSizingComplete)
        .unwrap_or_else(|| panic!("{} intrinsic sizing stage is traced", scene.root_id));
    let final_track = intrinsic_complete
        .tracks
        .iter()
        .find(|track| !track.is_gutter)
        .unwrap_or_else(|| panic!("{} explicit calc track is traced", scene.root_id));
    let expected_calc_track = if scene.calc_in_columns { 24.0 } else { 22.0 };
    assert_eq!(
        final_track.base_size, expected_calc_track,
        "{} intrinsic-complete track",
        scene.root_id
    );

    for kind in [
        LayoutGridTrackSizingContributionKind::MinContent,
        LayoutGridTrackSizingContributionKind::MaxContent,
    ] {
        let contribution = final_pass
            .contributions
            .iter()
            .find(|contribution| contribution.kind == kind)
            .unwrap_or_else(|| panic!("{} {kind:?} contribution is traced", scene.root_id));
        assert_eq!(
            contribution.item.get(),
            *node_ids.get(scene.item_id).unwrap()
        );
        assert_eq!(contribution.span, 1);
        assert_eq!(contribution.value, 10.0);
    }
}

fn assert_resolved_axis(
    axis: &spinon_layout::LayoutGridTrackSizingResolvedAxis,
    expected_size: f32,
    scene: &str,
    axis_name: &str,
) {
    assert_eq!(
        axis.used_track_list,
        format!("{expected_size}px"),
        "{scene} {axis_name} final used track"
    );
    assert_eq!(
        axis.explicit_track_count, 1,
        "{scene} {axis_name} explicit tracks"
    );
    assert_eq!(
        axis.negative_implicit_track_count, 0,
        "{scene} {axis_name} negative implicit tracks"
    );
    assert_eq!(
        axis.positive_implicit_track_count, 0,
        "{scene} {axis_name} positive implicit tracks"
    );
    assert!(
        axis.collapsed_track_indices.is_empty(),
        "{scene} {axis_name} collapsed tracks"
    );
}

fn node_ids_by_html_id(session: &RuntimeSession) -> BTreeMap<String, u64> {
    let document = session
        .snapshot_document_for_runtime_fixture()
        .expect("runtime fixture document snapshot should be available");
    let id_attribute = AttributeName::new(None, "id").unwrap();
    let mut pending = document.root_children().collect::<Vec<_>>();
    let mut node_ids = BTreeMap::new();
    while let Some(handle) = pending.pop() {
        let node = document
            .node(handle)
            .expect("document handle should resolve");
        if let HostNodeKind::Element(element) = node.kind()
            && let Some(id) = element.attribute(&id_attribute)
        {
            let id = id.to_string_lossy();
            assert!(node_ids.insert(id.clone(), handle.id().get()).is_none());
        }
        pending.extend(
            document
                .children(handle)
                .expect("element children should resolve"),
        );
    }
    node_ids
}

fn frame_for_html_id(
    completed: &crate::session::RuntimeLayoutCompleted,
    node_ids: &BTreeMap<String, u64>,
    html_id: &str,
) -> [f32; 4] {
    let node_id = node_ids
        .get(html_id)
        .unwrap_or_else(|| panic!("{html_id}: parsed DOM id missing"));
    let frame = completed
        .frames
        .iter()
        .find(|frame| frame.node_id == *node_id)
        .unwrap_or_else(|| panic!("{html_id}: layout frame missing"));
    [frame.x, frame.y, frame.width, frame.height]
}

fn assert_frame(actual: [f32; 4], expected: [f32; 4], node: &str) {
    for (component, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        assert!(
            actual.is_finite() && (actual - expected).abs() <= 0.02,
            "{node} frame component {component}: actual={actual:?}, expected={expected:?} ± 0.02 CSS px"
        );
    }
}
