use super::{Duration, RuntimeSession};
use crate::session::RuntimeLayoutState;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!("../../../../../tests/fixtures/css/c10/flex-block-baseline.html");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/flex-block-baseline.json");

#[test]
fn block_descendants_share_the_selected_glyph_baseline_across_scales() {
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(
        reference["inputSha256"],
        Sha256::digest(HTML.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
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
        let texts = scene.texts();
        assert_eq!(texts.len(), 12);
        assert_eq!(scene.boxes().len(), 32);
        let baseline = |i: usize, last: bool| {
            let text = &texts[i];
            assert_eq!(text.device_scale_factor(), scale);
            let glyph = if last {
                text.glyphs().last()
            } else {
                text.glyphs().first()
            }
            .unwrap();
            text.origin_y_css_px() * scale + glyph.baseline_y_px() as f32
        };
        for (small, large, last, other) in [
            (0, 1, false, 0),
            (2, 3, true, 2),
            (4, 6, false, 5),
            (8, 9, true, 7),
        ] {
            let y = baseline(large, false);
            assert!((baseline(small, last) - y).abs() <= 1., "{small} {scale}");
            let distance = if other == small { 24. } else { 30. };
            assert!(((baseline(other, !last) - y).abs() - distance * scale).abs() <= 1.);
        }
    }
}
