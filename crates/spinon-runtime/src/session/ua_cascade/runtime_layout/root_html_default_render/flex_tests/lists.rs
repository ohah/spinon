use serde_json::Value;

#[test]
fn markers_say_the_same_words_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/list-markers.json"
    )))
    .unwrap();
    let lists = reference["cases"].as_array().unwrap();
    assert_eq!(lists.len(), 85);
    let mut count = 0;
    for list in lists {
        let content = list["html"].as_str().unwrap();
        let html = format!(
            r#"<!doctype html><html><head></head><body>{content}<main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let (snapshot, root, _, input) =
            super::prepared_html_without_markers(&html, super::screen(4000., 1.));
        let mut actual = Vec::new();
        let mut pending = vec![root];
        while let Some(handle) = pending.pop() {
            actual.extend(
                input
                    .marker_sources
                    .get(&handle.id())
                    .map(|marker| marker.words()),
            );
            let children: Vec<_> = snapshot.children(handle).into_iter().flatten().collect();
            pending.extend(children.into_iter().rev());
        }
        let expected: Vec<String> = serde_json::from_value(list["markers"].clone()).unwrap();
        assert_eq!(actual, expected, "{content}");
        count += actual.len();
    }
    assert_eq!(count, 775);
}

#[test]
fn markers_paint_the_same_pixels_as_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/list-pixels.json"
    ));
    super::rounded_corners::compare_pixels(reference, 44, [6., 115., 20.]);
}

#[test]
fn markers_give_input_to_their_items() {
    let html = r#"<!doctype html><html><head><style>body{margin:0;font-family:Ahem;font-size:20px;line-height:28px}ul,ol{margin:0;padding-left:100px}</style></head><body><ul><li>X</li></ul><ol><li style="padding:10px;border:3px solid">X</li></ol><main id="app">Spinon 루트 HTML</main></body></html>"#;
    let (document, _, _, input) = super::prepared_html(html, 400.);
    let scene = super::scene_with_height(html, 400.);
    let target = |x: f32, y: f32| {
        let hit = scene.hit_test_css_point(x, y).unwrap();
        let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
        match node.kind() {
            spinon_core::HostNodeKind::Element(element) => element.local_name().to_owned(),
            _ => panic!("요소가 아닌 대상"),
        }
    };
    // Chrome에서 읽은 영역. 점은 82~89, 숫자는 40~100이고 세로로는 표시가 놓인 줄 전체다.
    for (x, y, expected) in [
        (81., 14., "ul"),
        (82., 1., "li"),
        (88.5, 27., "li"),
        (90., 14., "ul"),
        (38., 55., "ol"),
        (41., 42., "li"),
        (98., 68., "li"),
        (60., 39., "ol"),
        (60., 70., "ol"),
    ] {
        assert_eq!(target(x, y), expected, "{x},{y}");
    }
}

#[test]
fn unsupported_markers_do_not_publish_a_scene() {
    for (style, supported) in [
        ("list-style:square", true),
        ("list-style:inside", false),
        ("list-style:none inside", true),
        ("list-style-image:linear-gradient(red, blue)", false),
        ("list-style-type:korean-hangul-formal", false),
        ("list-style-type:symbols('*' '-')", false),
        ("list-style-type:''", true),
    ] {
        let html = format!(
            r#"<!doctype html><html><body><ul style="{style}"><li>글</li></ul><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let layout = super::render(&html);
        let is_failed = layout.state == crate::RuntimeLayoutState::Failed;
        assert_eq!(is_failed, !supported, "{style} {:?}", layout.error);
    }
}

#[test]
fn renumbered_list_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c25/root-html-lists.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-lists.json"
    ));
    let before = r#"<ol id="steps">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"<ol id="steps" start="8">"#);
    let measured = |name: &str| matches!(name, "section" | "ul" | "ol" | "li" | "p");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[2]);
}
