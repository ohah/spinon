use super::intrinsic_width::{compare_lines, compare_scene};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/inline-intrinsic-width.html"
));

#[test]
fn inline_intrinsic_width_moves_siblings_and_hit_targets() {
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-intrinsic-width.json"
    ));
    compare_scene(HTML, scene, "font-size:12px", "font-size:20px");
}

#[test]
fn inline_intrinsic_width_measures_each_wrapped_line() {
    let cases = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/inline-intrinsic-width-cases.json"
    ));
    compare_lines(HTML, cases);
}

#[test]
fn inline_intrinsic_width_requires_a_single_visible_paragraph() {
    for content in [
        "<span> </span>",
        "<span class='hidden'>H</span>",
        "<span></span>",
        "<span>H<div>H</div></span>",
        "H<span><b><i>H</i></b></span>",
        "<span>H</span><div>H</div>",
    ] {
        let prefix = HTML.split_once("<body>").unwrap().0;
        let source = format!(
            r#"{prefix}<body><div class="block"><div class="label max">{content}</div></div><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let result = super::render(&source);
        assert!(
            result.completed.is_none() && result.error.is_some(),
            "{content}"
        );
    }
}

#[test]
fn inline_intrinsic_width_keeps_same_font_color_boundaries() {
    let prefix = HTML.split_once("<body>").unwrap().0;
    let html = format!(
        r#"{prefix}<body><div class="block"><button class="label max">H<span class="accent">H<b>H</b></span>H</button></div><main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let (doc, root, styles, mut input) = super::prepared_html(&html, 360.);
    for style in input.inline_run_styles.values_mut() {
        style.font_family = "Ahem".into();
    }
    let viewport = styles.viewport;
    let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &doc,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let current = spinon_style_to_render::CurrentLayoutInputs::for_host_document(
        &doc,
        spinon_core::StyleRevision::INITIAL,
        viewport,
    );
    let scene =
        spinon_style_to_render::build_runtime_render_snapshot(&doc, root, &out, current).unwrap();
    let scene = super::super::attach(&doc, root, &out, &input, None, scene).unwrap();
    let label = &scene.texts()[0];
    let colors = label.glyph_colors().unwrap();
    assert_eq!(out.layout.frames[&label.node_id()].width, 84.);
    assert_eq!(colors.len(), 4);
    assert_eq!(colors[0], colors[3]);
    assert_eq!(colors[1], colors[2]);
    assert_ne!(colors[0], colors[1]);
}

#[test]
fn inline_intrinsic_width_rejects_conflicting_sources_in_one_glyph() {
    use spinon_core::NodeId;
    use spinon_layout::TextSourceRange;
    use spinon_render::RuntimeSrgbColor;
    let owner = NodeId::new(1).unwrap();
    let child = NodeId::new(2).unwrap();
    let base = RuntimeSrgbColor::new(0., 0., 0., 1.).unwrap();
    let accent = RuntimeSrgbColor::new(1., 0., 0., 1.).unwrap();
    let sources = [
        TextSourceRange {
            node: NodeId::new(3).unwrap(),
            source_utf16: 0..1,
            paragraph_utf8: 0..1,
            inline_ancestors: vec![],
        },
        TextSourceRange {
            node: NodeId::new(4).unwrap(),
            source_utf16: 0..1,
            paragraph_utf8: 1..3,
            inline_ancestors: vec![child],
        },
    ];
    let mut colors = std::collections::BTreeMap::from([(owner, base)]);
    let resolve = super::super::glyph_color;
    assert_eq!(
        resolve(owner, &sources, &colors).unwrap_err().code,
        "root_html_default_render_run_color_missing"
    );
    colors.insert(child, accent);
    assert_eq!(
        resolve(owner, &sources, &colors).unwrap_err().code,
        "root_html_default_render_mixed_run_color"
    );
    colors.insert(child, base);
    assert_eq!(resolve(owner, &sources, &colors).unwrap(), base);
}
