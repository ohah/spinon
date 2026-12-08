use super::RuntimeSession;
use spinon_core::{AttributeName, HostNodeKind};
use spinon_render::{OpaqueCssSrgb, RuntimePaint, RuntimeRenderSnapshot};
use spinon_style::{
    ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize, ComputedCssMath,
};
use std::time::Duration;

const SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-fit-content-calc-subtraction-runtime.html"
);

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
    length_px: f32,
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
        length_px: 4.0,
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
        length_px: 2.0,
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
        length_px: 4.0,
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
        length_px: 4.0,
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
        length_px: 4.0,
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
        length_px: 4.0,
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
        length_px: 4.0,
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
        length_px: 20.0,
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
        length_px: 40.0,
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
        length_px: 50.0,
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
        length_px: 10.0,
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
        length_px: 5.0,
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
        length_px: 2.0,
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
        length_px: 50.0,
    },
];

#[test]
fn parsed_root_html_fit_content_calc_subtraction_matches_chrome_geometry() {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(SOURCE)
        .expect("고정 Root HTML을 기본 GPU runtime 문서로 파싱해야 한다");
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("Chrome oracle와 같은 viewport를 설정해야 한다");
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_ready_matches_chrome(&session, &layout);
}

fn assert_ready_matches_chrome(
    session: &RuntimeSession,
    layout: &crate::session::RuntimeLayoutSnapshot,
) {
    let cascade = session.ua_cascade_snapshot();
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "layout error={:?}; cascade state={:?}; cascade error={:?}",
        layout.error,
        cascade.state,
        cascade.error
    );

    let layout_completed = layout
        .completed
        .as_ref()
        .expect("모든 subtraction scene이 기본 Root HTML layout을 완료해야 한다");
    let render = layout_completed
        .render_snapshot
        .as_ref()
        .expect("모든 subtraction scene의 render snapshot이 있어야 한다");
    assert_eq!(
        cascade.state,
        super::RuntimeUaCascadeState::Ready,
        "cascade error={:?}",
        cascade.error
    );
    let cascade_completed = cascade
        .completed
        .expect("같은 HTML 문서의 computed style이 있어야 한다");
    assert_eq!(layout_completed.key, cascade_completed.key);

    let render_key = render.key();
    assert_eq!(
        render_key.generation().get(),
        layout_completed.key.generation
    );
    assert_eq!(
        render_key.document_revision().get(),
        layout_completed.key.document_revision
    );
    assert_eq!(
        render_key.render_tree_revision().get(),
        layout_completed.key.render_tree_revision
    );
    assert_eq!(
        render_key.style_revision(),
        layout_completed.key.style_revision
    );
    assert_eq!(
        render_key.environment_revision().get(),
        layout_completed.key.environment_revision
    );

    let grids = cascade_completed.roots[0]
        .styles
        .elements
        .iter()
        .filter_map(|style| style.grid_layout.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(
        grids.len(),
        SCENES.len(),
        "모든 grid root가 계산되어야 한다"
    );
    let node_ids = node_ids_by_html_id(session);

    for (index, scene) in SCENES.iter().enumerate() {
        let grid = grids[index];
        let tracks: &[ComputedCssGridTrackSize] = if scene.calc_in_columns {
            grid.columns.as_slice()
        } else {
            grid.rows.as_slice()
        };
        assert_eq!(tracks.len(), 1, "{} calc track count", scene.id);
        let ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
            expression,
        )) = &tracks[0]
        else {
            panic!("{} calc term was not retained: {tracks:?}", scene.id);
        };
        let expected_expression = if scene.length_minus_percentage {
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(scene.percentage),
                ComputedCssMath::LengthPx(scene.length_px),
            ])
        } else {
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(scene.percentage),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(scene.length_px))),
            ])
        };
        assert_eq!(
            expression, &expected_expression,
            "{} canonical typed calc terms",
            scene.id
        );

        assert_frame(
            frame_for_html_id(layout_completed, &node_ids, scene.id),
            scene.root_frame,
            scene.id,
            "root",
        );
        assert_frame(
            frame_for_html_id(layout_completed, &node_ids, &format!("{}-item", scene.id)),
            scene.item_frame,
            scene.id,
            "grid item",
        );
        assert_frame(
            frame_for_html_id(
                layout_completed,
                &node_ids,
                &format!("{}-content", scene.id),
            ),
            scene.content_frame,
            scene.id,
            "fixed content",
        );

        assert_frame(
            frame_for_color(render, scene.root_color),
            scene.root_frame,
            scene.id,
            "root paint",
        );
        if scene.item_frame[2] > 0.0 && scene.item_frame[3] > 0.0 {
            assert_frame(
                frame_for_color(render, scene.item_color),
                scene.item_frame,
                scene.id,
                "grid item paint",
            );
        }
        assert_frame(
            frame_for_color(render, scene.content_color),
            scene.content_frame,
            scene.id,
            "fixed content paint",
        );
    }
}

fn node_ids_by_html_id(session: &RuntimeSession) -> std::collections::BTreeMap<String, u64> {
    let document = session
        .snapshot_document_for_runtime_fixture()
        .expect("parsed Root HTML document should be snapshotable");
    let id_attribute = AttributeName::new(None, "id").unwrap();
    let mut pending = document.root_children().collect::<Vec<_>>();
    let mut node_ids = std::collections::BTreeMap::new();
    while let Some(handle) = pending.pop() {
        let node = document
            .node(handle)
            .expect("document handle should resolve");
        if let HostNodeKind::Element(element) = node.kind()
            && let Some(id) = element.attribute(&id_attribute)
        {
            let id = id.to_string_lossy();
            assert!(
                node_ids.insert(id.clone(), handle.id().get()).is_none(),
                "duplicate id {id}"
            );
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
    node_ids: &std::collections::BTreeMap<String, u64>,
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

fn frame_for_color(scene: &RuntimeRenderSnapshot, rgb: [u8; 3]) -> [f32; 4] {
    let color = OpaqueCssSrgb::new(rgb[0], rgb[1], rgb[2]);
    let render_box = scene
        .boxes()
        .iter()
        .find(|render_box| {
            matches!(render_box.paint(), RuntimePaint::Opaque(actual) if actual == color)
        })
        .unwrap_or_else(|| panic!("render snapshot에 색상 {color:?} 요소가 없다"));
    let frame = render_box.frame_css_px();
    [frame.x(), frame.y(), frame.width(), frame.height()]
}

fn assert_frame(actual: [f32; 4], expected: [f32; 4], scene: &str, node: &str) {
    for (component, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        assert!(
            actual.is_finite() && (actual - expected).abs() <= 0.02,
            "{scene} {node} frame component {component}: actual={actual:?}, expected={expected:?} ± 0.02 CSS px"
        );
    }
}
