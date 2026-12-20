use super::*;
use spinon_render::{OpaqueCssSrgb as Color, RuntimePaint};

const AUTHOR: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-grid-author-precomparison.html"
);
const IMPLICIT: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-grid-implicit-rows-runtime.html"
);
const ROOT: Color = Color::new(16, 24, 32);
const RED: Color = Color::new(229, 72, 77);
const GREEN: Color = Color::new(58, 143, 91);
const BLUE: Color = Color::new(59, 130, 246);

fn run(source: &str) -> crate::session::RuntimeLayoutSnapshot {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(source).unwrap();
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(1280., 633., 1., media)
        .unwrap();
    session.wait_for_layout_snapshot(Duration::from_secs(5))
}

fn authored_dense() -> String {
    AUTHOR.replace(
        "grid-template-rows: 70px;",
        "grid-template-rows: 70px;\n        grid-auto-flow: row dense;",
    )
}

fn assert_dense(source: &str, expected: &[(Color, [f32; 4])]) {
    assert!(source.contains("grid-auto-flow: row dense;"));
    let content = source.replace("border-box", "content-box");
    assert_ne!(content, source);
    for input in [source, &content] {
        let result = run(input);
        assert_eq!(
            result.state,
            crate::session::RuntimeLayoutState::Ready,
            "{:?}",
            result.error
        );
        let completed = result.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        for &(color, [x, y, w, h]) in expected {
            let paint = RuntimePaint::Opaque(color);
            let item = scene
                .boxes()
                .iter()
                .find(|item| item.paint() == paint)
                .unwrap();
            let frame = item.frame_css_px();
            assert_eq!(
                [frame.x(), frame.y(), frame.width(), frame.height()],
                [x, y, w, h]
            );
            if color != ROOT {
                assert_eq!(
                    scene
                        .hit_test_css_point(x + w / 2., y + h / 2.)
                        .unwrap()
                        .paint(),
                    paint
                );
            }
        }
        let opaque = scene
            .boxes()
            .iter()
            .filter(|item| matches!(item.paint(), RuntimePaint::Opaque(_)))
            .count();
        assert_eq!(opaque, expected.len());
    }
}

#[test]
fn dense_preserves_fixed_tracks_and_implicit_rows_for_both_box_models() {
    let dense = authored_dense();
    let width_only = dense.replace("display: grid;", "display: grid; border-left-width: 1px;");
    assert_ne!(width_only, dense);
    // 기본 선 스타일이 none이면 지정한 너비가 있어도 사용 너비는 0이다.
    for input in [&dense, &width_only] {
        assert_dense(
            input,
            &[
                (ROOT, [0., 0., 120., 70.]),
                (RED, [0., 0., 40., 70.]),
                (GREEN, [40., 0., 80., 70.]),
            ],
        );
    }
    let implicit = IMPLICIT.replace(
        "grid-auto-rows: 15px;",
        "grid-auto-flow: row dense;\n        grid-auto-rows: 15px;",
    );
    assert_dense(
        &implicit,
        &[
            (ROOT, [0., 0., 100., 40.]),
            (RED, [0., 0., 40., 20.]),
            (BLUE, [45., 0., 55., 20.]),
            (GREEN, [0., 25., 40., 15.]),
        ],
    );
}

#[test]
fn dense_rejects_nonzero_padding_and_borders_without_publishing() {
    for model in ["content-box", "border-box"] {
        for (edge, property) in [
            ("padding-left: 1px;", "padding-left"),
            (
                "border-left-width: 1px; border-left-style: solid;",
                "border-left-width",
            ),
        ] {
            let source = authored_dense()
                .replace("border-box", model)
                .replace("display: grid;", &format!("display: grid; {edge}"));
            assert!(source.contains(edge));
            let result = run(&source);
            assert_eq!(
                result.state,
                crate::session::RuntimeLayoutState::Failed,
                "{model} {edge}"
            );
            let failure = result.error.as_ref().unwrap();
            assert_eq!(failure.code, "unsupported_computed_value", "{model} {edge}");
            assert_eq!(
                failure.property.as_deref(),
                Some(property),
                "{model} {edge}"
            );
            assert!(result.completed.is_none(), "{model} {edge}");
        }
    }
}
