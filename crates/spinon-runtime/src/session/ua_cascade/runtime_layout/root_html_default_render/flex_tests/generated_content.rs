//! `::before`와 `::after`로 요소의 내용 앞뒤에 상자를 덧붙입니다.

use std::time::Duration;

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/generated-content.json"
));

#[test]
fn generated_boxes_are_painted_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 462, [9., 130., 30.]);
}

#[test]
fn generated_boxes_are_painted_like_chrome_on_a_phone_screen() {
    let pixels = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/generated-content-2.625.json"
    ));
    super::rounded_corners::compare_pixels(pixels, 80, [10., 130., 30.]);
}

/// 덧붙인 상자를 누르면 그것을 가진 요소가 입력을 받는다.
#[test]
fn generated_boxes_receive_input_for_their_element() {
    let counts = super::input_targets::compare_with(PIXELS, |_, actual, expected| {
        // 인라인 요소의 글을 누르면 문단이 입력을 받는다.
        let is_paragraph = matches!(actual, 's' | 'p' | 'k' | 'l' | 'h' | 'd' | 'a');
        actual == expected || matches!(expected, 'b' | 'e') && is_paragraph
    });
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 단계를 끝내면 글 뒤에 꼬리표가 생기고, 속성을 바꾸면 거기서 읽은 글이 바뀐다.
#[test]
fn a_finished_step_gets_its_label() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-generated-content.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-generated-content.json"
    ));
    let (step, label) = ("<p>배송 중</p>", r#"data-label="합계""#);
    assert_eq!([step, label].map(|text| html.matches(text).count()), [1, 1]);
    let changed = html
        .replace(step, r#"<p class="done">배송 중</p>"#)
        .replace(label, r#"data-label="결제한 금액""#);
    let measured = |name: &str| matches!(name, "h1" | "section" | "p" | "h2" | "article");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 2, 5, 6]);
}

/// 그리지 않는 상자의 속성은 확인하지 않는다.
#[test]
fn hidden_boxes_are_not_checked() {
    let html = "<!doctype html><html><head><style>p::before{content:'x';display:none;float:left}</style></head><body><p>x</p></body></html>";
    assert_eq!(layout_of(html).error, None);
}

/// 자리도 그림도 없는 띄운 상자는 만들지 않는다. 글이나 여백이 있으면 거부한다.
#[test]
fn invisible_floats_are_dropped() {
    let failure = |style: &str| {
        let html = format!(
            r"<!doctype html><html><head><style>nav li::before{{float:left;{style}}}</style></head><body><nav><ul><li>x</li></ul></nav></body></html>"
        );
        layout_of(&html).error.and_then(|error| error.property)
    };
    assert_eq!(failure(r"content:'\200B'"), None);
    assert_eq!(failure("content:''"), None);
    let refused = Some("::before float: left");
    for style in [
        "content:'x'",
        r"content:'\200B x'",
        r"content:'\200B';padding-left:4px",
        r"content:'\200B';width:4px",
        r"content:'\200B';border:1px solid",
        r"content:'\200B';margin-right:4px",
    ] {
        assert_eq!(failure(style).as_deref(), refused, "{style}");
    }
}

fn layout_of(html: &str) -> crate::RuntimeLayoutSnapshot {
    let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(html).unwrap();
    session
        .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    session.wait_for_layout_snapshot(Duration::from_secs(20))
}

/// 그리지 못하는 상자는 그것을 가진 요소와 가상 요소의 이름으로 알린다.
#[test]
fn unsupported_boxes_name_their_element() {
    let computed = "unsupported_computed_value";
    let drawn = "unsupported_root_html_default_render_style";
    for (rule, code, property) in [
        (
            "content:counter(a)",
            computed,
            "::before content: counter(a)",
        ),
        (
            "content:open-quote",
            computed,
            "::before content: open-quote",
        ),
        ("content:'x';float:left", computed, "::before float: left"),
        (
            "content:'x';position:sticky",
            drawn,
            "::before position: sticky",
        ),
        (
            "content:'x';display:table",
            drawn,
            "::before display: table",
        ),
        (
            "content:'';display:table;height:9px",
            drawn,
            "::before display: table",
        ),
    ] {
        let html = format!(
            "<!doctype html><html><head><style>#a::before{{{rule}}}</style></head><body><p>x</p><p id=a>x</p></body></html>"
        );
        let error = layout_of(&html).error.unwrap();
        let actual = (error.code, error.property.as_deref());
        assert_eq!(actual, (code, Some(property)), "{rule}");
        // `html`, `head`, `style`과 그 글, `body`, 첫 문단과 그 글이 앞에 있다.
        assert_eq!(error.node_id, Some(8), "{rule}");
    }
}
