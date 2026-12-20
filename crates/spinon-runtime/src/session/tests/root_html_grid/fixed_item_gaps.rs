use super::*;

const SOURCE: &str = include_str!(
    "../../../../../../tests/fixtures/css/c11/root-html-grid-gap-author-precomparison.html"
);

fn run(source: &str) -> crate::session::RuntimeLayoutSnapshot {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(source).unwrap();
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(390., 844., 1., media)
        .unwrap();
    session.wait_for_layout_snapshot(Duration::from_secs(5))
}

#[test]
fn fixed_item_gaps_only_offset_their_own_axis() {
    for (gap, expected_x, expected_y) in [
        ("0px 10px", 50., 30.),
        ("5px 0px", 40., 35.),
        ("2.5px 4.5px", 44.5, 32.5),
    ] {
        let source = SOURCE.replace("gap: 5px 10px;", &format!("gap: {gap};"));
        assert_ne!(source, SOURCE);
        let result = run(&source);
        assert_eq!(
            result.state,
            crate::session::RuntimeLayoutState::Ready,
            "{gap} {:?}",
            result.error
        );
        let completed = result.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        let last = scene
            .boxes()
            .iter()
            .find(|b| {
                b.paint()
                    == spinon_render::RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(
                        242, 201, 76,
                    ))
            })
            .unwrap();
        let frame = last.frame_css_px();
        assert_eq!(
            [frame.x(), frame.y(), frame.width(), frame.height()],
            [expected_x, expected_y, 80., 30.],
            "{gap}"
        );
    }
}

#[test]
fn nonzero_gap_rejects_a_single_auto_dimension_on_the_last_item() {
    for dimension in ["width", "height"] {
        for gap in ["5px 0px", "0px 10px"] {
            let source = SOURCE
                .replace(
                    ".cell-d {",
                    &format!(".cell-d {{ {dimension}: auto !important;"),
                )
                .replace("gap: 5px 10px;", &format!("gap: {gap};"));
            assert!(source.contains(&format!("{dimension}: auto !important;")));
            assert!(source.contains(&format!("gap: {gap};")));
            let result = run(&source);
            assert_eq!(
                result.state,
                crate::session::RuntimeLayoutState::Failed,
                "{dimension} {gap}"
            );
            assert_eq!(result.error.unwrap().code, "layout_failed");
            assert!(result.completed.is_none());
            let zero = source.replace(&format!("gap: {gap};"), "gap: 0px;");
            let control = run(&zero);
            assert_eq!(
                control.state,
                crate::session::RuntimeLayoutState::Ready,
                "{dimension} {:?}",
                control.error
            );
        }
    }
}
