use super::RuntimeSession;
use spinon_render::{OpaqueCssSrgb, RuntimePaint, RuntimeRenderSnapshot};
use spinon_style::{
    ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize, ComputedCssMath,
};
use std::time::Duration;

const SOURCE: &str = include_str!(
    "../../../../../tests/fixtures/css/c11/root-html-cyclic-fit-content-calc-runtime.html"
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
    calc_length_px: f32,
}

const SCENES: [Scene; 4] = [
    Scene {
        id: "cyclic-column",
        root_color: [16, 24, 32],
        item_color: [229, 72, 77],
        content_color: [249, 115, 22],
        root_frame: [0.0, 0.0, 50.0, 20.0],
        item_frame: [0.0, 0.0, 29.0, 20.0],
        content_frame: [0.0, 0.0, 50.0, 20.0],
        calc_in_columns: true,
        calc_length_px: 4.0,
    },
    Scene {
        id: "cyclic-row",
        root_color: [31, 41, 55],
        item_color: [6, 182, 212],
        content_color: [34, 197, 94],
        root_frame: [0.0, 20.0, 20.0, 40.0],
        item_frame: [0.0, 20.0, 20.0, 22.0],
        content_frame: [0.0, 20.0, 20.0, 40.0],
        calc_in_columns: false,
        calc_length_px: 2.0,
    },
    Scene {
        id: "definite-column",
        root_color: [51, 65, 85],
        item_color: [168, 85, 247],
        content_color: [236, 72, 153],
        root_frame: [0.0, 60.0, 40.0, 20.0],
        item_frame: [0.0, 60.0, 24.0, 20.0],
        content_frame: [0.0, 60.0, 50.0, 20.0],
        calc_in_columns: true,
        calc_length_px: 4.0,
    },
    Scene {
        id: "definite-small",
        root_color: [71, 85, 105],
        item_color: [250, 204, 21],
        content_color: [132, 204, 22],
        root_frame: [0.0, 80.0, 10.0, 20.0],
        item_frame: [0.0, 80.0, 9.0, 20.0],
        content_frame: [0.0, 80.0, 20.0, 20.0],
        calc_in_columns: true,
        calc_length_px: 4.0,
    },
];

#[test]
fn parsed_root_html_cyclic_fit_content_calc_matches_chrome_geometry() {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(SOURCE)
        .expect("고정 Root HTML을 기본 GPU runtime 문서로 파싱해야 한다");
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(1280.0, 633.0, 1.0, media)
        .expect("Chrome 비교와 같은 viewport를 설정해야 한다");
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_ready_matches_chrome(&session, &layout);
}

fn assert_ready_matches_chrome(
    session: &RuntimeSession,
    layout: &crate::session::RuntimeLayoutSnapshot,
) {
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "layout error={:?}",
        layout.error
    );

    let layout_completed = layout
        .completed
        .as_ref()
        .expect("네 scene 모두 기본 Root HTML layout을 완료해야 한다");
    let render = layout_completed
        .render_snapshot
        .as_ref()
        .expect("네 scene의 render snapshot이 있어야 한다");
    let cascade = session.ua_cascade_snapshot();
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
        layout_completed.key.generation,
        "render generation"
    );
    assert_eq!(
        render_key.document_revision().get(),
        layout_completed.key.document_revision,
        "render document revision"
    );
    assert_eq!(
        render_key.render_tree_revision().get(),
        layout_completed.key.render_tree_revision,
        "render tree revision"
    );
    assert_eq!(
        render_key.style_revision(),
        layout_completed.key.style_revision,
        "render style revision"
    );
    assert_eq!(
        render_key.environment_revision().get(),
        layout_completed.key.environment_revision,
        "render environment revision"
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

    for (index, scene) in SCENES.iter().enumerate() {
        let grid = grids[index];
        let tracks: &[ComputedCssGridTrackSize] = if scene.calc_in_columns {
            grid.columns.as_ref()
        } else {
            grid.rows.as_ref()
        };
        assert_eq!(tracks.len(), 1, "{} calc track count", scene.id);
        let ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(
            ComputedCssMath::Sum(terms),
        )) = &tracks[0]
        else {
            panic!("{} calc term was not retained: {tracks:?}", scene.id);
        };
        assert_eq!(
            terms.as_ref(),
            [
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::LengthPx(scene.calc_length_px),
            ],
            "{} typed calc terms",
            scene.id
        );

        assert_frame(
            frame_for_color(render, scene.root_color),
            scene.root_frame,
            scene.id,
            "root",
        );
        assert_frame(
            frame_for_color(render, scene.item_color),
            scene.item_frame,
            scene.id,
            "grid item",
        );
        assert_frame(
            frame_for_color(render, scene.content_color),
            scene.content_frame,
            scene.id,
            "fixed content",
        );
    }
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
