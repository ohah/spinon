use super::intrinsic_width::{compare_line_cases, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/text-intrinsic-height.html"
));

#[test]
fn text_intrinsic_height_moves_siblings_and_hit_targets() {
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-intrinsic-height.json"
    ));
    compare_scene(
        HTML,
        scene,
        "width:min-content;height:max-content",
        "width:max-content;height:max-content",
    );
}

#[test]
fn text_intrinsic_height_tracks_final_line_width() {
    let cases = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-intrinsic-height-cases.json"
    ));
    compare_line_cases(HTML, cases, 1632);
}

#[test]
fn text_intrinsic_height_requires_a_visible_paragraph_in_a_supported_parent() {
    let prefix = HTML.split_once("<body>").unwrap().0;
    for (parent, body) in [
        ("block", ""),
        ("block", "   "),
        ("block", "<span style=\"display:none\">H</span>"),
        ("block", "H<div>H</div>"),
        ("block", "H<span><b><i>H</i></b></span>"),
        ("grid", "H"),
    ] {
        let source = format!(
            r#"{prefix}<body><div style="display:{parent}"><div class="label" style="height:max-content">{body}</div></div><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let snapshot = super::render(&source);
        assert!(snapshot.completed.is_none(), "{parent} {body}");
        assert!(snapshot.error.is_some(), "{parent} {body}");
    }
}
