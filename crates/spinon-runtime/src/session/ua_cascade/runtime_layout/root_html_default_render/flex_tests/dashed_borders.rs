#[test]
fn every_dashed_syntax_paints_the_same_lines_as_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/dash-style-pixels.json"
    ));
    super::rounded_corners::compare_pixels(reference, 50, [2.01, 130., 16.]);
}

#[test]
fn dotted_coupon_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-dashed-borders.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-dashed-borders.json"
    ));
    let before = r#"<article id="card">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<article id="card" style="border-style:dotted;border-color:#244878">"#,
    );
    let measured = |name: &str| {
        let names = ["article", "p", "ul", "li", "aside", "section", "footer"];
        names.contains(&name)
    };
    super::box_baselines::compare_states(html, &changed, scene, measured, &[1, 2, 7]);
}
