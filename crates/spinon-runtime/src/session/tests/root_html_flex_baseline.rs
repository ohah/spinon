use super::{Duration, RuntimeSession};
use crate::session::RuntimeLayoutState;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!("../../../../../tests/fixtures/css/c10/flex-text-baseline.html");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/flex-text-baseline.json");
const FONT: &[u8] = include_bytes!("../../../../../tests/fixtures/resources/c15/Ahem.ttf");

#[test]
fn chrome_reference_matches_the_input_and_pinned_font() {
    let sha = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(reference["inputSha256"], sha(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], sha(FONT));
}

#[test]
fn flex_baseline_glyphs_follow_the_same_line_across_scale_changes() {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(HTML).unwrap();
    for scale in [1., 2.625, 3., 1.] {
        session
            .set_root_html_environment(360., 400., scale, spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let result = session.wait_for_layout_snapshot(Duration::from_secs(5));
        assert_eq!(
            result.state,
            RuntimeLayoutState::Ready,
            "{:?} {:?}",
            result.error,
            session.ua_cascade_snapshot().error
        );
        let completed = result.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        assert_eq!(scene.texts().len(), 11);
        assert_eq!(scene.boxes().len(), 20);
        for (row, last) in [false, true, false, true, false].into_iter().enumerate() {
            let small = &scene.texts()[row * 2];
            let large = &scene.texts()[row * 2 + 1];
            assert_eq!(small.device_scale_factor(), scale);
            assert_eq!(large.device_scale_factor(), scale);
            let top = small.origin_y_css_px() * scale;
            let first = top + small.glyphs().first().unwrap().baseline_y_px() as f32;
            let end = top + small.glyphs().last().unwrap().baseline_y_px() as f32;
            let other = large.origin_y_css_px() * scale
                + large.glyphs().first().unwrap().baseline_y_px() as f32;
            assert!(
                (end - first - 24. * scale).abs() <= 1.,
                "줄바꿈 {row} {first} {end}"
            );
            let aligned = if last { end } else { first };
            assert!(
                (aligned - other).abs() <= 1.,
                "기준선 {row} {scale} {aligned} {other}"
            );
        }
    }
}
