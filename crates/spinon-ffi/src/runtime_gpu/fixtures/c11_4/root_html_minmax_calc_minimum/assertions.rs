use super::{SCENES, Scene};
use spinon_core::{AttributeName, HostNodeKind};
use spinon_layout::{
    LayoutGridTrackSizingAxis, LayoutGridTrackSizingContributionKind,
    LayoutGridTrackSizingResolvedAxis, LayoutGridTrackSizingStageKind,
};
use spinon_render::{OpaqueCssSrgb, RuntimePaint};
use spinon_runtime::{RuntimeLayoutSnapshot, RuntimeSession};
use std::collections::BTreeMap;

pub(super) fn assert_used_tracks_and_calc_passes(
    completed: &spinon_runtime::RuntimeLayoutCompleted,
    node_ids: &BTreeMap<String, u64>,
    scene: &Scene,
) -> Result<(), String> {
    let diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .ok_or_else(|| "fixture feature track-sizing diagnostics가 없음".to_owned())?;
    require(
        diagnostics.traces.len() == SCENES.len(),
        format!(
            "track-sizing trace 수 불일치: actual={} expected={}",
            diagnostics.traces.len(),
            SCENES.len()
        ),
    )?;
    let node_id = node_ids
        .get(scene.root_id)
        .ok_or_else(|| format!("HostDocument에 {} id가 없음", scene.root_id))?;
    let trace = diagnostics
        .traces
        .iter()
        .find(|trace| trace.node.get() == *node_id)
        .ok_or_else(|| format!("{} node-owned track trace가 없음", scene.root_id))?;
    let expected_columns = if scene.calc_in_columns { 24.0 } else { 10.0 };
    let expected_rows = if scene.calc_in_columns { 10.0 } else { 22.0 };
    assert_resolved_axis(
        &trace.used_columns,
        expected_columns,
        scene.root_id,
        "columns",
    )?;
    assert_resolved_axis(&trace.used_rows, expected_rows, scene.root_id, "rows")?;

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
    require(
        !passes.is_empty(),
        format!("{} calc-axis trace가 없음", scene.root_id),
    )?;
    let final_pass = *passes.last().unwrap();
    let intrinsic_complete = final_pass
        .stages
        .iter()
        .find(|stage| stage.stage == LayoutGridTrackSizingStageKind::IntrinsicSizingComplete)
        .ok_or_else(|| format!("{} intrinsic sizing stage가 없음", scene.root_id))?;
    let final_track = intrinsic_complete
        .tracks
        .iter()
        .find(|track| !track.is_gutter)
        .ok_or_else(|| format!("{} explicit calc track가 없음", scene.root_id))?;
    let expected_calc_track = if scene.calc_in_columns { 24.0 } else { 22.0 };
    require(
        final_track.base_size == expected_calc_track,
        format!(
            "{} intrinsic-complete track={} expected={expected_calc_track}",
            scene.root_id, final_track.base_size
        ),
    )?;
    for kind in [
        LayoutGridTrackSizingContributionKind::MinContent,
        LayoutGridTrackSizingContributionKind::MaxContent,
    ] {
        let contribution = final_pass
            .contributions
            .iter()
            .find(|contribution| contribution.kind == kind)
            .ok_or_else(|| format!("{} {kind:?} contribution가 없음", scene.root_id))?;
        require(
            contribution.item.get() == *node_ids.get(scene.item_id).unwrap()
                && contribution.span == 1
                && contribution.value == 10.0,
            format!(
                "{} {kind:?} contribution 불일치: {contribution:?}",
                scene.root_id
            ),
        )?;
    }
    Ok(())
}

pub(super) fn assert_resolved_axis(
    axis: &LayoutGridTrackSizingResolvedAxis,
    expected_size: f32,
    scene: &str,
    axis_name: &str,
) -> Result<(), String> {
    require(
        axis.used_track_list == format!("{expected_size}px")
            && axis.explicit_track_count == 1
            && axis.negative_implicit_track_count == 0
            && axis.positive_implicit_track_count == 0
            && axis.collapsed_track_indices.is_empty(),
        format!("{scene} {axis_name} final used track mismatch: {axis:?}"),
    )
}

pub(super) fn node_ids_by_html_id(
    session: &RuntimeSession,
) -> Result<BTreeMap<String, u64>, String> {
    let document = session
        .snapshot_document_for_runtime_fixture()
        .map_err(|error| format!("HostDocument snapshot 실패: {error}"))?;
    let id_attribute =
        AttributeName::new(None, "id").ok_or_else(|| "id attribute 이름 생성 실패".to_owned())?;
    let mut pending = document.root_children().collect::<Vec<_>>();
    let mut ids = BTreeMap::new();
    while let Some(handle) = pending.pop() {
        let node = document
            .node(handle)
            .ok_or_else(|| "HostDocument에 stale node handle이 있음".to_owned())?;
        if let HostNodeKind::Element(element) = node.kind()
            && let Some(id) = element.attribute(&id_attribute)
        {
            let id = id.to_string_lossy();
            require(
                ids.insert(id.clone(), handle.id().get()).is_none(),
                format!("중복 HTML id: {id}"),
            )?;
        }
        if let Some(children) = document.children(handle) {
            pending.extend(children);
        }
    }
    Ok(ids)
}

pub(super) fn frame_for_html_id(
    completed: &spinon_runtime::RuntimeLayoutCompleted,
    node_ids: &BTreeMap<String, u64>,
    html_id: &str,
) -> Result<[f32; 4], String> {
    let node_id = node_ids
        .get(html_id)
        .ok_or_else(|| format!("HostDocument에 {html_id} id가 없음"))?;
    let frame = completed
        .frames
        .iter()
        .find(|frame| frame.node_id == *node_id)
        .ok_or_else(|| format!("{html_id} layout frame이 없음"))?;
    Ok([frame.x, frame.y, frame.width, frame.height])
}

pub(super) fn requested_revision(layout: &RuntimeLayoutSnapshot) -> Result<u64, String> {
    layout
        .requested
        .as_ref()
        .map(|key| key.document_revision)
        .ok_or_else(|| "거부 revision 요청이 없음".to_owned())
}

pub(super) fn frames_for_color(
    render: &spinon_render::RuntimeRenderSnapshot,
    rgb: [u8; 3],
) -> Vec<[f32; 4]> {
    let expected = OpaqueCssSrgb::new(rgb[0], rgb[1], rgb[2]);
    render
        .boxes()
        .iter()
        .filter(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(actual) if actual == expected)
        })
        .map(|render_box| {
            let frame = render_box.frame_css_px();
            [frame.x(), frame.y(), frame.width(), frame.height()]
        })
        .collect()
}

pub(super) fn assert_frame(actual: [f32; 4], expected: [f32; 4], node: &str) -> Result<(), String> {
    for (component, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        require(
            actual.is_finite() && (actual - expected).abs() <= 0.02,
            format!(
                "{node} frame component {component}: actual={actual:?}, expected={expected:?} ±0.02 CSS px"
            ),
        )?;
    }
    Ok(())
}

pub(super) fn format_frame(frame: [f32; 4]) -> String {
    format!(
        "({:.2},{:.2},{:.2},{:.2})",
        frame[0], frame[1], frame[2], frame[3]
    )
}

pub(super) fn require(condition: bool, message: String) -> Result<(), String> {
    if condition { Ok(()) } else { Err(message) }
}
