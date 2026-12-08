use spinon_core::{AttributeName, HostDocumentSnapshot, HostNodeKind};
use spinon_render::{OpaqueCssSrgb, RuntimePaint, RuntimeRenderSnapshot};
use spinon_runtime::{RuntimeLayoutSnapshot, RuntimeLayoutState, RuntimeSession, TaskPriority};
use spinon_style::{
    ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize, ComputedCssMath,
    CssColorScheme, CssMediaEnvironment,
};
use std::time::Duration;

const SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-fit-content-calc-subtraction-runtime.html"
);

const INVALID_STYLE: &str = "width:max-content;height:20px;grid-template-columns:fit-content(calc(50% - 4px)) 8px;grid-template-rows:auto;background-color:#101820";
const RESTORED_STYLE: &str = "width:max-content;height:20px;grid-template-columns:fit-content(calc(50% - 4px));grid-template-rows:auto;background-color:#101820";
const INVALID_SCRIPT: &str = r#"(()=>{let n=document.body.firstChild;while(n&&!(n.nodeType===1&&n.id==="cyclic-column"))n=n.nextSibling;if(!n)throw new Error("missing cyclic-column root");n.setAttribute("style","width:max-content;height:20px;grid-template-columns:fit-content(calc(50% - 4px)) 8px;grid-template-rows:auto;background-color:#101820")})()"#;
const RESTORE_SCRIPT: &str = r#"(()=>{let n=document.body.firstChild;while(n&&!(n.nodeType===1&&n.id==="cyclic-column"))n=n.nextSibling;if(!n)throw new Error("missing cyclic-column root");n.setAttribute("style","width:max-content;height:20px;grid-template-columns:fit-content(calc(50% - 4px));grid-template-rows:auto;background-color:#101820")})()"#;

const CANDIDATE_SCENE_COUNT: usize = 7;

struct Scene {
    id: &'static str,
    root_color: [u8; 3],
    item_color: [u8; 3],
    content_color: [u8; 3],
    root_frame: [f32; 4],
    item_frame: [f32; 4],
    content_frame: [f32; 4],
    calc_in_columns: bool,
    length_minus_percentage: bool,
    percentage: f32,
    calc_length_px: f32,
}

const SCENES: [Scene; 14] = [
    Scene {
        id: "cyclic-column",
        root_color: [16, 24, 32],
        item_color: [229, 72, 77],
        content_color: [249, 115, 22],
        root_frame: [0.0, 0.0, 50.0, 20.0],
        item_frame: [0.0, 0.0, 21.0, 20.0],
        content_frame: [0.0, 0.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.5,
        calc_length_px: 4.0,
    },
    Scene {
        id: "cyclic-row",
        root_color: [31, 41, 55],
        item_color: [6, 182, 212],
        content_color: [34, 197, 94],
        root_frame: [0.0, 20.0, 20.0, 40.0],
        item_frame: [0.0, 20.0, 20.0, 18.0],
        content_frame: [0.0, 20.0, 20.0, 40.0],
        calc_in_columns: false,
        length_minus_percentage: false,
        percentage: 0.5,
        calc_length_px: 2.0,
    },
    Scene {
        id: "definite-column",
        root_color: [51, 65, 85],
        item_color: [168, 85, 247],
        content_color: [236, 72, 153],
        root_frame: [0.0, 60.0, 40.0, 20.0],
        item_frame: [0.0, 60.0, 16.0, 20.0],
        content_frame: [0.0, 60.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.5,
        calc_length_px: 4.0,
    },
    Scene {
        id: "definite-small",
        root_color: [71, 85, 105],
        item_color: [250, 204, 21],
        content_color: [132, 204, 22],
        root_frame: [0.0, 80.0, 10.0, 20.0],
        item_frame: [0.0, 80.0, 1.0, 20.0],
        content_frame: [0.0, 80.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.5,
        calc_length_px: 4.0,
    },
    Scene {
        id: "zero-cap",
        root_color: [17, 24, 39],
        item_color: [59, 130, 246],
        content_color: [244, 63, 94],
        root_frame: [0.0, 100.0, 10.0, 20.0],
        item_frame: [0.0, 100.0, 0.0, 20.0],
        content_frame: [0.0, 100.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.4,
        calc_length_px: 4.0,
    },
    Scene {
        id: "negative-cap",
        root_color: [30, 41, 59],
        item_color: [16, 185, 129],
        content_color: [234, 179, 8],
        root_frame: [0.0, 120.0, 10.0, 20.0],
        item_frame: [0.0, 120.0, 0.0, 20.0],
        content_frame: [0.0, 120.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.2,
        calc_length_px: 4.0,
    },
    Scene {
        id: "equivalent-author-order",
        root_color: [55, 48, 163],
        item_color: [192, 132, 252],
        content_color: [249, 168, 212],
        root_frame: [0.0, 140.0, 40.0, 20.0],
        item_frame: [0.0, 140.0, 16.0, 20.0],
        content_frame: [0.0, 140.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: false,
        percentage: 0.5,
        calc_length_px: 4.0,
    },
    Scene {
        id: "length-minus-percent-cyclic-column",
        root_color: [15, 118, 110],
        item_color: [7, 89, 133],
        content_color: [217, 70, 239],
        root_frame: [0.0, 160.0, 50.0, 20.0],
        item_frame: [0.0, 160.0, 10.0, 20.0],
        content_frame: [0.0, 160.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.2,
        calc_length_px: 20.0,
    },
    Scene {
        id: "length-minus-percent-cyclic-row",
        root_color: [22, 101, 52],
        item_color: [101, 163, 13],
        content_color: [14, 116, 144],
        root_frame: [0.0, 180.0, 20.0, 40.0],
        item_frame: [0.0, 180.0, 20.0, 20.0],
        content_frame: [0.0, 180.0, 20.0, 40.0],
        calc_in_columns: false,
        length_minus_percentage: true,
        percentage: -0.5,
        calc_length_px: 40.0,
    },
    Scene {
        id: "length-minus-percent-definite-column",
        root_color: [124, 45, 18],
        item_color: [194, 65, 12],
        content_color: [56, 189, 248],
        root_frame: [0.0, 220.0, 40.0, 20.0],
        item_frame: [0.0, 220.0, 40.0, 20.0],
        content_frame: [0.0, 220.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.25,
        calc_length_px: 50.0,
    },
    Scene {
        id: "length-minus-percent-definite-small",
        root_color: [76, 29, 149],
        item_color: [30, 64, 175],
        content_color: [251, 113, 133],
        root_frame: [0.0, 240.0, 10.0, 20.0],
        item_frame: [0.0, 240.0, 5.0, 20.0],
        content_frame: [0.0, 240.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.5,
        calc_length_px: 10.0,
    },
    Scene {
        id: "length-minus-percent-zero-cap",
        root_color: [30, 58, 138],
        item_color: [20, 184, 166],
        content_color: [77, 124, 15],
        root_frame: [0.0, 260.0, 10.0, 20.0],
        item_frame: [0.0, 260.0, 0.0, 20.0],
        content_frame: [0.0, 260.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.5,
        calc_length_px: 5.0,
    },
    Scene {
        id: "length-minus-percent-negative-cap",
        root_color: [131, 24, 67],
        item_color: [202, 138, 4],
        content_color: [244, 114, 182],
        root_frame: [0.0, 280.0, 10.0, 20.0],
        item_frame: [0.0, 280.0, 0.0, 20.0],
        content_frame: [0.0, 280.0, 20.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.5,
        calc_length_px: 2.0,
    },
    Scene {
        id: "length-minus-percent-reversed-term-order",
        root_color: [49, 46, 129],
        item_color: [245, 158, 11],
        content_color: [45, 212, 191],
        root_frame: [0.0, 300.0, 40.0, 20.0],
        item_frame: [0.0, 300.0, 40.0, 20.0],
        content_frame: [0.0, 300.0, 50.0, 20.0],
        calc_in_columns: true,
        length_minus_percentage: true,
        percentage: -0.25,
        calc_length_px: 50.0,
    },
];

pub(super) fn verify() -> Result<String, String> {
    let (session, startup_report) = RuntimeSession::new_runtime_gpu_with_root_html(SOURCE)
        .map_err(|error| format!("Root HTML runtime 생성 실패: {error}"))?;
    let mut media = CssMediaEnvironment::MOBILE;
    media.color_scheme = CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .map_err(|error| format!("Chrome 비교 viewport 설정 실패: {error:?}"))?;

    let initial = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let (initial_revision, initial_scene_results) =
        assert_ready_matches_chrome(&session, &initial)?;

    let invalid = session.eval(INVALID_SCRIPT, TaskPriority::UserVisible);
    require(
        invalid.status == 0,
        format!("invalid-neighbor DOM 변경 실행 실패: {}", invalid.report),
    )?;
    require(
        invalid.report.contains("host_document_changed=true"),
        format!(
            "invalid-neighbor가 HostDocument에 반영되지 않음: {}",
            invalid.report
        ),
    )?;
    let invalid_document = session
        .snapshot_document_for_runtime_fixture()
        .map_err(|error| format!("invalid-neighbor HostDocument snapshot 실패: {error}"))?;
    assert_style_attribute(&invalid_document, INVALID_STYLE)?;

    let failed = session.wait_for_layout_snapshot(Duration::from_secs(5));
    require(
        failed.state == RuntimeLayoutState::Failed,
        format!(
            "추가 Grid track이 fail-closed 되지 않음: state={:?} error={:?} requested={:?}",
            failed.state, failed.error, failed.requested
        ),
    )?;
    let failed_revision = failed
        .requested
        .as_ref()
        .map(|key| key.document_revision)
        .ok_or_else(|| "실패한 문서 revision 요청이 없음".to_owned())?;
    require(
        failed_revision > initial_revision,
        format!(
            "실패 revision이 초기 revision보다 크지 않음: {failed_revision} <= {initial_revision}"
        ),
    )?;
    require(
        failed.error.is_some(),
        "실패 상태에 layout 오류가 없음".to_owned(),
    )?;
    require(
        !failed
            .completed
            .as_ref()
            .is_some_and(|completed| completed.key.document_revision == failed_revision),
        "실패한 문서 revision을 Ready layout으로 공개함".to_owned(),
    )?;

    let restored = session.eval(RESTORE_SCRIPT, TaskPriority::UserVisible);
    require(
        restored.status == 0,
        format!("유효 CSS 복구 변경 실행 실패: {}", restored.report),
    )?;
    require(
        restored.report.contains("host_document_changed=true"),
        format!(
            "복구 CSS가 HostDocument에 반영되지 않음: {}",
            restored.report
        ),
    )?;
    let restored_document = session
        .snapshot_document_for_runtime_fixture()
        .map_err(|error| format!("복구 HostDocument snapshot 실패: {error}"))?;
    assert_style_attribute(&restored_document, RESTORED_STYLE)?;

    let recovered = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let (recovered_revision, scene_results) = assert_ready_matches_chrome(&session, &recovered)?;
    require(
        recovered_revision > failed_revision,
        format!(
            "복구 revision이 실패 revision보다 크지 않음: {recovered_revision} <= {failed_revision}"
        ),
    )?;
    require(
        initial_scene_results == scene_results,
        "복구 후 scene별 typed track 또는 frame이 초기 결과와 다름".to_owned(),
    )?;

    Ok(format!(
        "root_html_fit_content_calc_recovery=pass scenes={} candidate_scenes={} prior_regression_scenes={} same_runtime_session=1 initial_revision={} invalid_revision={} recovered_revision={} scene_results=[{}] startup={}",
        SCENES.len(),
        CANDIDATE_SCENE_COUNT,
        SCENES.len() - CANDIDATE_SCENE_COUNT,
        initial_revision,
        failed_revision,
        recovered_revision,
        scene_results,
        startup_report
    ))
}

fn assert_ready_matches_chrome(
    session: &RuntimeSession,
    layout: &RuntimeLayoutSnapshot,
) -> Result<(u64, String), String> {
    require(
        layout.state == RuntimeLayoutState::Ready,
        format!(
            "Root HTML layout 준비 실패: state={:?} error={:?}",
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
        cascade.state == spinon_runtime::RuntimeUaCascadeState::Ready,
        format!(
            "CSS cascade 준비 실패: state={:?} error={:?}",
            cascade.state, cascade.error
        ),
    )?;
    let cascade_completed = cascade
        .completed
        .as_ref()
        .ok_or_else(|| "Ready cascade에 완료 정보가 없음".to_owned())?;
    require(
        completed.key == cascade_completed.key,
        "layout와 cascade revision key가 다름".to_owned(),
    )?;

    let render_key = render.key();
    require(
        render_key.generation().get() == completed.key.generation
            && render_key.document_revision().get() == completed.key.document_revision
            && render_key.render_tree_revision().get() == completed.key.render_tree_revision
            && render_key.style_revision() == completed.key.style_revision
            && render_key.environment_revision().get() == completed.key.environment_revision,
        "render snapshot revision key가 layout과 다름".to_owned(),
    )?;

    let grids = cascade_completed.roots[0]
        .styles
        .elements
        .iter()
        .filter_map(|style| style.grid_layout.as_ref())
        .collect::<Vec<_>>();
    require(
        grids.len() == SCENES.len(),
        format!(
            "Grid scene 수가 다름: actual={} expected={}",
            grids.len(),
            SCENES.len()
        ),
    )?;
    let node_ids = node_ids_by_html_id(session)?;

    let mut scene_results = Vec::with_capacity(SCENES.len());
    for (index, scene) in SCENES.iter().enumerate() {
        let grid = grids[index];
        let tracks: &[ComputedCssGridTrackSize] = if scene.calc_in_columns {
            grid.columns.as_ref()
        } else {
            grid.rows.as_ref()
        };
        require(
            tracks.len() == 1,
            format!("{} calc track 수가 다름: {}", scene.id, tracks.len()),
        )?;
        let expected_expression = if scene.length_minus_percentage {
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(scene.percentage),
                ComputedCssMath::LengthPx(scene.calc_length_px),
            ])
        } else {
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(scene.percentage),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(scene.calc_length_px))),
            ])
        };
        require(
            matches!(
                &tracks[0],
                ComputedCssGridTrackSize::FitContent(
                    ComputedCssGridTrackLengthPercentage::Calc(expression)
                ) if expression == &expected_expression
            ),
            format!("{} typed calc track 보존 실패: {tracks:?}", scene.id),
        )?;

        let root_frame = frame_for_html_id(completed, &node_ids, scene.id)?;
        let item_frame = frame_for_html_id(completed, &node_ids, &format!("{}-item", scene.id))?;
        let content_frame =
            frame_for_html_id(completed, &node_ids, &format!("{}-content", scene.id))?;
        assert_frame(root_frame, scene.root_frame, scene.id, "root")?;
        assert_frame(item_frame, scene.item_frame, scene.id, "grid item")?;
        assert_frame(
            content_frame,
            scene.content_frame,
            scene.id,
            "fixed content",
        )?;
        assert_frame(
            frame_for_color(render, scene.root_color)?,
            scene.root_frame,
            scene.id,
            "root paint",
        )?;
        if scene.item_frame[2] > 0.0 && scene.item_frame[3] > 0.0 {
            assert_frame(
                frame_for_color(render, scene.item_color)?,
                scene.item_frame,
                scene.id,
                "grid item paint",
            )?;
        }
        assert_frame(
            frame_for_color(render, scene.content_color)?,
            scene.content_frame,
            scene.id,
            "fixed content paint",
        )?;
        scene_results.push(format!(
            "{}:track={:?};root={};item={};content={}",
            scene.id,
            tracks[0],
            format_frame(root_frame),
            format_frame(item_frame),
            format_frame(content_frame),
        ));
    }
    Ok((completed.key.document_revision, scene_results.join("|")))
}

fn format_frame(frame: [f32; 4]) -> String {
    format!(
        "({:.2},{:.2},{:.2},{:.2})",
        frame[0], frame[1], frame[2], frame[3]
    )
}

fn node_ids_by_html_id(
    session: &RuntimeSession,
) -> Result<std::collections::BTreeMap<String, u64>, String> {
    let document = session
        .snapshot_document_for_runtime_fixture()
        .map_err(|error| format!("HostDocument snapshot 실패: {error}"))?;
    let id_attribute =
        AttributeName::new(None, "id").ok_or_else(|| "id attribute 이름 생성 실패".to_owned())?;
    let mut pending = document.root_children().collect::<Vec<_>>();
    let mut ids = std::collections::BTreeMap::new();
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

fn frame_for_html_id(
    completed: &spinon_runtime::RuntimeLayoutCompleted,
    node_ids: &std::collections::BTreeMap<String, u64>,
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

fn frame_for_color(scene: &RuntimeRenderSnapshot, rgb: [u8; 3]) -> Result<[f32; 4], String> {
    let color = OpaqueCssSrgb::new(rgb[0], rgb[1], rgb[2]);
    let render_box = scene
        .boxes()
        .iter()
        .find(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(actual) if actual == color)
        })
        .ok_or_else(|| format!("render snapshot에 색상 {color:?} 요소가 없음"))?;
    let frame = render_box.frame_css_px();
    Ok([frame.x(), frame.y(), frame.width(), frame.height()])
}

fn assert_frame(
    actual: [f32; 4],
    expected: [f32; 4],
    scene: &str,
    node: &str,
) -> Result<(), String> {
    for (component, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        require(
            actual.is_finite() && (actual - expected).abs() <= 0.02,
            format!(
                "{scene} {node} frame component {component}: actual={actual:?}, expected={expected:?} ± 0.02 CSS px"
            ),
        )?;
    }
    Ok(())
}

fn assert_style_attribute(snapshot: &HostDocumentSnapshot, expected: &str) -> Result<(), String> {
    let id_name =
        AttributeName::new(None, "id").ok_or_else(|| "id attribute 이름 생성 실패".to_owned())?;
    let style_name = AttributeName::new(None, "style")
        .ok_or_else(|| "style attribute 이름 생성 실패".to_owned())?;
    let mut pending = snapshot.root_children().collect::<Vec<_>>();
    while let Some(handle) = pending.pop() {
        let node = snapshot
            .node(handle)
            .ok_or_else(|| "HostDocument snapshot에 stale node handle이 있음".to_owned())?;
        if let HostNodeKind::Element(element) = node.kind() {
            let id_matches = element
                .attribute(&id_name)
                .is_some_and(|value| value.to_string_lossy() == "cyclic-column");
            if id_matches {
                let actual = element
                    .attribute(&style_name)
                    .map(|value| value.to_string_lossy())
                    .ok_or_else(|| "cyclic-column style attribute가 없음".to_owned())?;
                return require(
                    actual == expected,
                    format!("cyclic-column style attribute 불일치: actual={actual:?}"),
                );
            }
        }
        if let Some(children) = snapshot.children(handle) {
            pending.extend(children);
        }
    }
    Err("HostDocument에서 cyclic-column을 찾지 못함".to_owned())
}

fn require(condition: bool, message: String) -> Result<(), String> {
    if condition { Ok(()) } else { Err(message) }
}
