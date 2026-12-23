use std::time::Duration;

use serde_json::Value;
use spinon_style::{CssColorScheme, CssMediaEnvironment};

#[test]
fn page_and_text_follow_the_same_scheme_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/color-schemes.json"
    )))
    .unwrap();
    let rows = reference["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 208);
    for row in rows {
        let label = format!("{} {} {}", row["preference"], row["meta"], row["root"]);
        let environment = CssMediaEnvironment {
            color_scheme: match row["preference"].as_str() {
                Some("dark") => CssColorScheme::Dark,
                _ => CssColorScheme::Light,
            },
            ..CssMediaEnvironment::MOBILE
        };
        let html = row["html"].as_str().unwrap();
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(html).unwrap();
        let canvas = session
            .resolve_root_html_canvas(360., 640., 1., environment, Duration::from_secs(5))
            .unwrap();
        let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
        let completed = layout.completed.expect("장면을 만들어야 합니다");
        let scene = completed.render_snapshot.as_ref().unwrap();
        let mut colors = scene
            .texts()
            .iter()
            .map(|text| {
                let color = text.color();
                [color.red(), color.green(), color.blue()]
                    .map(|channel| (channel * 255.).round() as u8)
            })
            .collect::<Vec<_>>();
        // 스크립트가 배경을 바꾸면 장면만 새로 만든다. 장면에도 같은 색이 있어야 한다.
        assert_eq!(scene.page_background(), Some(canvas.color_rgba), "{label}");
        let revision = scene.key().scroll_state_revision();
        for copy in [
            scene.with_page_scale_transform(3., 1.).unwrap(),
            scene.with_scroll_state_revision(revision),
            scene.with_scroll_offsets(revision, &[]).unwrap(),
            scene.with_images(Vec::new()).unwrap(),
        ] {
            assert_eq!(copy.page_background(), scene.page_background());
        }
        let [red, green, blue, _] = canvas.color_rgba;
        colors.push([red, green, blue]);
        let expected: Vec<[u8; 3]> = serde_json::from_value(row["colors"].clone()).unwrap();
        assert_eq!(colors, expected, "{label}");
    }
}

#[test]
fn lighter_page_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c19/root-html-color-scheme.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-color-scheme.json"
    ));
    let before = r#"style="color-scheme:dark""#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"style="color-scheme:light""#);
    let measured = |name: &str| matches!(name, "section" | "p" | "aside" | "ul" | "li" | "hr");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 1, 2, 4, 5, 6, 7]);
}
