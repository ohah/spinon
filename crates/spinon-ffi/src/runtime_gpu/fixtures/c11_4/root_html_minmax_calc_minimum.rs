use spinon_runtime::{
    RuntimeLayoutSnapshot, RuntimeLayoutState, RuntimeSession, RuntimeUaCascadeState,
};
use spinon_style::{
    ComputedCssGridTrackBreadth, ComputedCssGridTrackSize, ComputedCssMath, CssColorScheme,
    CssMediaEnvironment,
};
use std::time::Duration;

#[path = "root_html_minmax_calc_minimum/assertions.rs"]
mod assertions;

use assertions::{
    assert_frame, assert_used_tracks_and_calc_passes, format_frame, frame_for_html_id,
    frames_for_color, node_ids_by_html_id, requested_revision, require,
};

const SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-grid-minmax-calc-minimum-runtime.html"
);

const DARK_INVALID_RULE: &str = "<style>@media (prefers-color-scheme: dark) { #cyclic-minmax-calc-min-column { grid-template-columns: minmax(calc(200% + 5px), max-content) !important; } }</style>";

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

pub(super) fn verify() -> Result<String, String> {
    let source = SOURCE.replace("</head>", &format!("{DARK_INVALID_RULE}</head>"));
    require(
        source != SOURCE,
        "거부용 dark-mode 규칙을 fixture에 추가하지 못함".to_owned(),
    )?;

    let (session, startup_report) = RuntimeSession::new_runtime_gpu_with_root_html(&source)
        .map_err(|error| format!("Root HTML runtime 생성 실패: {error}"))?;
    let mut media = CssMediaEnvironment::MOBILE;
    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .map_err(|error| format!("초기 Root HTML 환경 설정 실패: {error:?}"))?;

    let initial = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let (initial_revision, initial_frames) = assert_scenes(&session, &initial)?;
    let initial_key = initial
        .completed
        .as_ref()
        .ok_or_else(|| "초기 Ready layout key가 없음".to_owned())?
        .key;

    media.color_scheme = CssColorScheme::Dark;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .map_err(|error| format!("잘못된 calc revision 환경 설정 실패: {error:?}"))?;
    let rejected = session.wait_for_layout_snapshot(Duration::from_secs(5));
    require(
        rejected.state == RuntimeLayoutState::Failed,
        format!(
            "잘못된 calc가 fail-closed 되지 않음: state={:?} error={:?}",
            rejected.state, rejected.error
        ),
    )?;
    let rejected_key = rejected
        .requested
        .as_ref()
        .ok_or_else(|| "거부 layout 요청 key가 없음".to_owned())?;
    require(
        rejected_key != &initial_key,
        format!("잘못된 환경의 layout key가 초기 key와 같음: {rejected_key:?}"),
    )?;
    require(
        rejected.error.is_some(),
        "실패 상태에 layout 오류가 없음".to_owned(),
    )?;
    require(
        !rejected
            .completed
            .as_ref()
            .is_some_and(|completed| &completed.key == rejected_key),
        "거부된 revision의 layout을 Ready 결과로 게시함".to_owned(),
    )?;

    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .map_err(|error| format!("정상 calc 복구 환경 설정 실패: {error:?}"))?;
    let recovered = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let (recovered_revision, recovered_frames) = assert_scenes(&session, &recovered)?;
    let recovered_key = recovered
        .completed
        .as_ref()
        .ok_or_else(|| "복구 Ready layout key가 없음".to_owned())?
        .key;
    require(
        recovered_key != *rejected_key && recovered_key != initial_key,
        format!("복구 layout key가 새 revision이 아님: {recovered_key:?}"),
    )?;
    require(
        initial_frames == recovered_frames,
        "복구 후 네 scene geometry가 초기 결과와 다름".to_owned(),
    )?;

    Ok(format!(
        "root_html_minmax_calc_minimum=pass scenes={} same_runtime_session=1 initial_document_revision={} rejected_document_revision={} recovered_document_revision={} initial_key={:?} rejected_key={:?} recovered_key={:?} frames=[{}] startup={}",
        SCENES.len(),
        initial_revision,
        requested_revision(&rejected)?,
        recovered_revision,
        initial_key,
        rejected_key,
        recovered_key,
        recovered_frames,
        startup_report
    ))
}

fn assert_scenes(
    session: &RuntimeSession,
    layout: &RuntimeLayoutSnapshot,
) -> Result<(u64, String), String> {
    require(
        layout.state == RuntimeLayoutState::Ready,
        format!(
            "layout 준비 실패: state={:?} error={:?}",
            layout.state, layout.error
        ),
    )?;
    let completed = layout
        .completed
        .as_ref()
        .ok_or_else(|| "Ready layout에 완료 정보가 없음".to_owned())?;
    let render = completed
        .render_snapshot
        .as_ref()
        .ok_or_else(|| "Ready layout에 render snapshot이 없음".to_owned())?;
    let cascade = session.ua_cascade_snapshot();
    require(
        cascade.state == RuntimeUaCascadeState::Ready,
        format!(
            "cascade 준비 실패: state={:?} error={:?}",
            cascade.state, cascade.error
        ),
    )?;
    let cascade_completed = cascade
        .completed
        .ok_or_else(|| "Ready cascade에 완료 정보가 없음".to_owned())?;
    require(
        completed.key == cascade_completed.key,
        "layout과 cascade의 revision key가 다름".to_owned(),
    )?;
    let render_key = render.key();
    require(
        render_key.generation().get() == completed.key.generation
            && render_key.document_revision().get() == completed.key.document_revision
            && render_key.render_tree_revision().get() == completed.key.render_tree_revision
            && render_key.style_revision() == completed.key.style_revision
            && render_key.environment_revision().get() == completed.key.environment_revision,
        "render snapshot과 layout의 전체 revision key가 다름".to_owned(),
    )?;

    let node_ids = node_ids_by_html_id(session)?;
    for scene in &SCENES {
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.root_id)?,
            scene.root_frame,
            scene.root_id,
        )?;
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.item_id)?,
            scene.item_frame,
            scene.item_id,
        )?;
        assert_frame(
            frame_for_html_id(completed, &node_ids, scene.payload_id)?,
            scene.payload_frame,
            scene.payload_id,
        )?;
        assert_used_tracks_and_calc_passes(completed, &node_ids, scene)?;
    }

    let mut root_paint_frames = frames_for_color(render, [16, 24, 32]);
    let mut item_paint_frames = frames_for_color(render, [229, 72, 77]);
    require(
        root_paint_frames.len() == SCENES.len(),
        format!(
            "RuntimeRenderSnapshot root paint 수 불일치: actual={} expected={}",
            root_paint_frames.len(),
            SCENES.len()
        ),
    )?;
    require(
        item_paint_frames.len() == SCENES.len(),
        format!(
            "RuntimeRenderSnapshot item paint 수 불일치: actual={} expected={}",
            item_paint_frames.len(),
            SCENES.len()
        ),
    )?;
    root_paint_frames.sort_by(|left, right| left[1].total_cmp(&right[1]));
    item_paint_frames.sort_by(|left, right| left[1].total_cmp(&right[1]));
    for (scene, (root, item)) in SCENES
        .iter()
        .zip(root_paint_frames.into_iter().zip(item_paint_frames))
    {
        assert_frame(root, scene.root_frame, scene.root_id)?;
        assert_frame(item, scene.item_frame, scene.item_id)?;
    }

    let root_styles = cascade_completed
        .roots
        .first()
        .ok_or_else(|| "Ready cascade에 Root HTML style tree가 없음".to_owned())?;
    let grids = root_styles
        .styles
        .elements
        .iter()
        .filter_map(|style| style.grid_layout.as_ref())
        .collect::<Vec<_>>();
    require(
        grids.len() == SCENES.len(),
        format!(
            "computed Grid 수 불일치: actual={} expected={}",
            grids.len(),
            SCENES.len()
        ),
    )?;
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
            return Err(format!(
                "{} typed minmax track 불일치: {tracks:?}",
                scene.root_id
            ));
        };
        require(
            expression
                == &ComputedCssMath::Sum(vec![
                    ComputedCssMath::Percentage(2.0),
                    ComputedCssMath::LengthPx(scene.length_px),
                ]),
            format!(
                "{} typed calc minimum 불일치: {expression:?}",
                scene.root_id
            ),
        )?;
    }

    let frames = SCENES
        .iter()
        .map(|scene| {
            Ok(format!(
                "{}={}",
                scene.root_id,
                format_frame(frame_for_html_id(completed, &node_ids, scene.item_id)?)
            ))
        })
        .collect::<Result<Vec<_>, String>>()?
        .join("|");
    let tracks = SCENES
        .iter()
        .map(|scene| {
            let node_id = node_ids
                .get(scene.root_id)
                .ok_or_else(|| format!("HostDocument에 {} id가 없음", scene.root_id))?;
            let trace = completed
                .grid_track_sizing_diagnostics
                .as_ref()
                .and_then(|diagnostics| {
                    diagnostics
                        .traces
                        .iter()
                        .find(|trace| trace.node.get() == *node_id)
                })
                .ok_or_else(|| format!("{} track-sizing trace가 없음", scene.root_id))?;
            Ok(format!(
                "{}=[columns:{} rows:{}]",
                scene.root_id, trace.used_columns.used_track_list, trace.used_rows.used_track_list
            ))
        })
        .collect::<Result<Vec<_>, String>>()?
        .join("|");
    Ok((
        completed.key.document_revision,
        format!("frames=[{frames}] used_tracks=[{tracks}]"),
    ))
}
