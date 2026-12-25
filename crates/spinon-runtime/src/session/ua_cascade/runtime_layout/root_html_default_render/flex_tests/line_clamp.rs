//! `-webkit-line-clamp`로 정한 수만큼의 줄만 높이에 넣고, 마지막 줄의 끝을 `…`로 줄입니다. 여백을 자식과 합치지
//! 않는 `display:flow-root`도 함께 확인합니다.

use std::time::{Duration, Instant};

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/line-clamp.json"
));

#[test]
fn clamped_lines_are_painted_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 489, [9., 130., 30.]);
}

#[test]
fn clamped_lines_are_painted_like_chrome_on_a_phone_screen() {
    let pixels = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/line-clamp-2.625.json"
    ));
    super::rounded_corners::compare_pixels(pixels, 80, [10., 130., 30.]);
}

#[test]
fn clamped_lines_receive_input_like_chrome() {
    // 인라인 요소를 누르면 문단이 입력을 받는다.
    let owner = |html: &str, target| match target {
        'b' | 'e' if !html.contains("<button") => 's',
        target => target,
    };
    let counts = super::input_targets::compare(PIXELS, owner);
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 첫 소식을 펼치면 네 줄이 모두 보이고, `flow-root`가 아니게 된 상자는 글의 여백을 밖으로 내보낸다.
#[test]
fn an_opened_story_pushes_the_rest_down() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c16/root-html-line-clamp.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-line-clamp.json"
    ));
    let (text, note) = (r#"<p class="text">"#, r#"class="note""#);
    assert_eq!(html.matches(note).count(), 1);
    let changed = html
        .replacen(text, r#"<p class="text open">"#, 1)
        .replace(note, r#"class="note plain""#);
    let measured = |name: &str| matches!(name, "h1" | "article" | "h2" | "p" | "section");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 2, 3, 11]);
}

fn page(font: &str, style: &str, content: &str) -> String {
    format!(
        "<!doctype html><html><head><style>body,p,b,button{{font:10px/16px {font}}}.box{{width:60px;{style}}}</style></head><body>{content}</body></html>"
    )
}

/// `-webkit-box`가 이긴 요소에서만 줄 수를 세고, 자손에게는 이어지지 않는다.
#[test]
fn only_the_winning_box_counts_its_lines() {
    const CLAMP: &str = "display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:1";
    let text = "XX XX XX XX XX XX";
    let paragraph = format!("<p class=box>{text}</p>");
    let item = format!("<ul><li class=box>{text}</li></ul>");
    let flex = format!("<div style='display:flex'>{item}{paragraph}</div>");
    let inside = format!("<div class=wrap>{paragraph}</div>");
    for (sheets, content, expected) in [
        (vec![format!(".box{{{CLAMP}}}")], &paragraph, 16.),
        (vec![format!(".box{{{CLAMP}}}")], &item, 16.),
        (vec![format!(".box{{{CLAMP}}}")], &flex, 16.),
        (
            vec![format!(".box{{{CLAMP}}}"), ".box{display:block}".into()],
            &paragraph,
            48.,
        ),
        // 뒤에 있는 시트에는 접두사가 붙은 이름이 없다.
        (
            vec![
                format!(".box{{{CLAMP}}}"),
                "li.box{display:list-item}".into(),
            ],
            &item,
            48.,
        ),
        (
            vec![format!(".box{{{CLAMP}}}"), "li.box{display:revert}".into()],
            &item,
            48.,
        ),
        (
            vec![
                ".box{display:-webkit-box!important}".into(),
                format!(".box{{{CLAMP}}}"),
                ".box{display:block}".into(),
            ],
            &paragraph,
            16.,
        ),
        (
            vec![
                format!(".box{{{CLAMP}}}"),
                ".box{-webkit-line-clamp:0}".into(),
            ],
            &paragraph,
            16.,
        ),
        (
            vec![
                format!(".box{{{CLAMP}}}"),
                ".box{-webkit-line-clamp:none}".into(),
            ],
            &paragraph,
            48.,
        ),
        (
            vec![
                format!(".box{{{CLAMP}}}"),
                ".box{-webkit-box-orient:horizontal;display:block}".into(),
            ],
            &paragraph,
            48.,
        ),
        // 옛 브라우저를 위한 선언이 앞에 있는 Flex 상자의 목록 항목
        (
            vec!["ul{display:-webkit-box;display:-ms-flexbox;display:flex}".into()],
            &item,
            48.,
        ),
        (
            vec![
                format!(".wrap{{{CLAMP};display:block}}"),
                ".box{display:-webkit-box;-webkit-box-orient:vertical}".into(),
            ],
            &inside,
            48.,
        ),
    ] {
        let sheets: String = sheets
            .iter()
            .map(|sheet| format!("<style>{sheet}</style>"))
            .collect();
        let html = format!(
            "<!doctype html><html><head><style>body,p,b,ul,li{{margin:0;padding:0;font:10px/16px Ahem}}.box{{width:60px;overflow:hidden}}</style>{sheets}</head><body>{content}</body></html>"
        );
        let scene = super::scene_with_height(&html, 400.);
        let boxes = scene.boxes().iter().map(|item| item.frame_css_px());
        let heights: Vec<_> = boxes
            .filter(|frame| frame.width() == 60.)
            .map(|frame| frame.height())
            .collect();
        assert_eq!(heights.last(), Some(&expected), "{html}");
    }
}

/// 아직 그리지 못하는 상자는 이유를 알린다.
#[test]
fn unsupported_boxes_are_reported() {
    const CLAMP: &str = "display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:2";
    let unclamped = "display:-webkit-box;-webkit-box-orient:vertical;";
    let text = "<p class=box>XX XX XX</p>";
    let block = "<div class=box>XX<p>XX</p></div>";
    let nested = "<div class=box><b>XX<p>XX</p></b></div>";
    let absolute = "<div class=box>XX<p style='position:absolute'>XX</p></div>";
    let button = "<button class=box>XX XX XX</button>";
    let clamped = "-webkit-line-clamp: 2";
    let unknown = "display: -webkit-box";
    for (style, content, expected) in [
        ("display:-webkit-box", text, Some(unknown)),
        (
            "display:-webkit-box;-webkit-line-clamp:2",
            text,
            Some(unknown),
        ),
        (
            &format!("{unclamped}-webkit-box-pack:center"),
            text,
            Some(unknown),
        ),
        (
            &format!("{unclamped}-webkit-box-align:end"),
            text,
            Some(unknown),
        ),
        (unclamped, block, Some(unknown)),
        (unclamped, absolute, Some(unknown)),
        (unclamped, text, None),
        (CLAMP, block, Some(clamped)),
        (CLAMP, nested, Some(clamped)),
        (CLAMP, button, Some(clamped)),
        (CLAMP, absolute, None),
        (CLAMP, text, None),
        (&format!("{CLAMP};-webkit-box-pack:center"), text, None),
        (&format!("{CLAMP};display:block"), block, None),
    ] {
        let html = page("sans-serif", style, content);
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&html).unwrap();
        session
            .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let snapshot = session.wait_for_layout_snapshot(Duration::from_secs(5));
        let error = snapshot.error.and_then(|error| error.property);
        assert_eq!(error.as_deref(), expected, "{style} {content}");
    }
}

/// 줄마다 글자와 요소가 많아도 줄이는 시간이 크게 늘지 않는다.
#[test]
fn many_clamped_paragraphs_are_painted_in_time() {
    let started = Instant::now();
    let words = "<b>XX</b><em></em> ".repeat(300);
    let style = "display:-webkit-box;-webkit-box-orient:vertical;-webkit-line-clamp:20";
    let paragraph = format!("<p class=box>{words}</p>");
    super::scene_with_height(&page("Ahem", style, &paragraph.repeat(20)), 400.);
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
}
