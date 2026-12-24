//! 글 사이의 요소와 상자를 `vertical-align`으로 위아래로 옮긴 줄입니다.

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/vertical-align-pixels.json"
));

/// 줄의 높이와 기준선, 옮긴 요소와 상자의 자리가 Chrome과 같다.
#[test]
fn aligned_boxes_and_text_share_lines_like_chrome() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/vertical-align.json"
    ));
    super::inline_atoms::compare_paragraphs(reference, 1500);
}

/// 첨자는 부모의 글자 크기로 자리를 정하고 자기 글자는 한 단계 작다. 높이는 Chrome 159에서 쟀다.
#[test]
fn subscripts_and_superscripts_shift_the_line() {
    for (tag, height) in [("sub", 26.), ("sup", 26.65625)] {
        let html = format!(
            "<!doctype html><html><head><style>p{{font:20px/20px Ahem;margin:0}}</style></head><body><p style='background:#eee'>X<{tag}>X</{tag}></p></body></html>"
        );
        let scene = super::scene_with_height(&html, 400.);
        let line = scene.boxes().last().unwrap().frame_css_px();
        assert_eq!(line.height(), height, "{tag}");
    }
}

/// 기준선을 둘 이상 적은 값은 Chrome이 버린다. 계산한 값만 보고는 알 수 없으므로 알려 주고 멈춘다. 블록에서는
/// 효과가 없으므로 받는다.
#[test]
fn unsupported_values_fail_only_on_inline_content() {
    let render = |style: &str, tag: &str| {
        super::render(&format!(
            r#"<!doctype html><html><body><div style="{style}">X<{tag} style="{style}">X</{tag}></div></body></html>"#
        ))
    };
    for style in [
        "vertical-align:middle 5px",
        "vertical-align:first",
        "vertical-align:center",
        "vertical-align:max(10%,2px)",
    ] {
        let error = render(style, "span").error.unwrap();
        assert_eq!(error.code, "unsupported_computed_value", "{style}");
        assert!(format!("{error:?}").contains("vertical-align"), "{error:?}");
        assert!(render(style, "div").error.is_none(), "{style}");
    }
    for style in ["middle", "inherit", "calc(1px + 10%)", "0", "0%"] {
        let layout = render(&format!("vertical-align:{style}"), "span");
        assert!(layout.error.is_none(), "{style} {:?}", layout.error);
    }
}

/// 스타일 대신 이미지의 자리와 여백을 정하던 속성은 무시하지 않고 알린다.
#[test]
fn legacy_image_attributes_are_reported() {
    let render = |attribute: &str| {
        super::render(&format!(
            r#"<!doctype html><html><body><p>X<img {attribute} src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII="></p></body></html>"#
        ))
    };
    assert!(render("alt=''").error.is_none());
    for attribute in ["align=middle", "border=1", "hspace=4", "vspace=4"] {
        let error = render(attribute).error.unwrap();
        assert_eq!(error.code, "unsupported_root_html_image", "{attribute}");
    }
}

/// 꼬리표를 줄의 아래로 내리고 물의 양을 올리면 두 번째 줄이 높아지고 아래의 카드가 내려간다.
#[test]
fn a_raised_amount_makes_its_line_taller() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c15/root-html-vertical-align.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-vertical-align.json"
    ));
    let mut changed = html.to_owned();
    for (before, after) in [
        (
            r#"class="badge">"#,
            r#"class="badge" style="vertical-align:bottom;background:#2f855a">"#,
        ),
        (
            r#"class="amount">"#,
            r#"class="amount" style="vertical-align:16px">"#,
        ),
    ] {
        assert_eq!(html.matches(before).count(), 1);
        changed = changed.replace(before, after);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p" | "span");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3]);
}

/// 줄의 끝에 맞춘 요소를 깊게 겹쳐도 계산이 세제곱으로 늘지 않는다.
#[test]
fn deeply_nested_alignment_is_laid_out_in_time() {
    let depth = 100;
    let open = r#"<span style="vertical-align:top;background:#eee">X <span style="vertical-align:4px;padding:1px">"#;
    let html = format!(
        "<!doctype html><html><head><style>div{{font:10px/10px Ahem;width:60px}}</style></head><body><div>{}X{}</div></body></html>",
        open.repeat(depth),
        "</span></span>".repeat(depth),
    );
    let started = std::time::Instant::now();
    super::scene_with_height(&html, 4000.);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn aligned_boxes_and_text_overlap_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 240, [9., 130., 30.]);
}

#[test]
fn aligned_boxes_and_text_overlap_like_chrome_on_a_phone_screen() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/vertical-align-pixels-2.625.json"
    ));
    super::rounded_corners::compare_pixels(reference, 80, [10., 60., 10.]);
}

#[test]
fn aligned_boxes_and_text_receive_input_like_chrome() {
    let counts = super::input_targets::compare(PIXELS, |_, target| target);
    assert!(counts[0] > 100_000, "{counts:?}");
}
