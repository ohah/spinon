use serde_json::Value;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-transform.json"
));

/// 문단마다 배치에 쓴 글을 문서의 순서대로 모은다.
fn laid_out_texts(body: &str) -> Vec<String> {
    let html = format!(
        r#"<!doctype html><html><head></head><body>{body}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let (document, root, styles, mut input) = super::prepared_html(&html, 780.);
    super::box_baselines::use_korean_fallback(&mut input);
    let viewport = styles.viewport;
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &document,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let mut pending = vec![root];
    let mut texts = Vec::new();
    while let Some(handle) = pending.pop() {
        let node = document.node(handle).unwrap();
        let is_paragraph = matches!(node.kind(), spinon_core::HostNodeKind::Element(element) if element.local_name() == "p");
        if is_paragraph {
            let text = &output.layout.text_layouts[&handle.id()];
            texts.push(text.layout.text.clone());
        }
        let children: Vec<_> = document.children(handle).into_iter().flatten().collect();
        pending.extend(children.into_iter().rev());
    }
    texts
}

#[test]
fn shorthands_change_the_font_and_background_at_once() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c16/root-html-font-shorthand.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-font-shorthand.json"
    ));
    let before = r#"style="background:var(--card) none""#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"style="font:bold 18px/1.6 sans-serif;background:#ffe9a8;text-transform:capitalize""#,
    );
    let measured = |name: &str| matches!(name, "h1" | "h2" | "article" | "p" | "button");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 1]);
    let background = |html: &str| {
        let (_, _, scene) = super::box_baselines::render(html);
        let mut colors = super::document_boxes(&scene)
            .into_iter()
            .filter_map(|item| item.paint().color())
            .map(|color| {
                [color.red(), color.green(), color.blue()]
                    .map(|channel| (channel * 255.).round() as u8)
            });
        colors.nth(1).unwrap()
    };
    assert_eq!(background(html), [255, 255, 255]);
    assert_eq!(background(&changed), [255, 233, 168]);
}

#[test]
fn markers_and_buttons_keep_their_own_case() {
    // Chrome의 기본 스타일은 목록의 표시와 버튼에 `text-transform:none`을 쓴다.
    let html = r#"<!doctype html><html><body style="text-transform:uppercase"><ul style="list-style-type:'p'"><li>p</li></ul><button style="display:block;font:inherit">p</button><p>p</p><main id="app">Spinon 루트 HTML</main></body></html>"#;
    let (_, _, scene) = super::box_baselines::render(html);
    // Ahem의 p는 기준선 아래만 칠하고 P는 글자 상자를 가득 칠한다.
    let heights = scene
        .texts()
        .iter()
        .map(|text| text.glyphs()[0].height_px());
    let heights: Vec<_> = heights.take(4).collect();
    let [marker, item, button, paragraph] = heights[..] else {
        panic!("{heights:?}");
    };
    assert!(item > 2 * marker, "{heights:?}");
    assert_eq!([paragraph, button], [item, marker], "{heights:?}");
}

#[test]
fn transformed_words_match_chrome_across_nested_elements() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    // 검사용 글꼴에 있는 글자로만 된 문단이다. 나머지는 글꼴이 필요 없는 엔진의 검사에서 비교한다.
    let has_glyphs = |case: &&Value| {
        let text = case["html"].as_str().unwrap();
        text.chars()
            .all(|character| character.is_ascii() || ('가'..='힣').contains(&character))
    };
    let cases: Vec<_> = reference["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(has_glyphs)
        .collect();
    assert!(cases.len() > 140, "{}", cases.len());
    let mut errors = Vec::new();
    for cases in cases.chunks(60) {
        let body: String = cases
            .iter()
            .map(|case| case["html"].as_str().unwrap())
            .collect();
        let texts = laid_out_texts(&body);
        assert_eq!(texts.len(), cases.len());
        for (actual, case) in texts.iter().zip(cases) {
            let expected = case["text"].as_str().unwrap();
            if actual.trim() != expected.trim() {
                errors.push(format!(
                    "{}\n  Chrome {expected}\n  Spinon {actual}",
                    case["html"]
                ));
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
}
