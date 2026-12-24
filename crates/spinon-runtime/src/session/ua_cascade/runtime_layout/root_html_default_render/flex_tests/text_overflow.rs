//! 상자의 너비를 넘은 줄을 `text-overflow:ellipsis`로 줄입니다.

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-overflow.json"
));

#[test]
fn shortened_lines_are_painted_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 375, [9., 130., 30.]);
}

#[test]
fn shortened_lines_are_painted_like_chrome_on_a_phone_screen() {
    let pixels = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/text-overflow-2.625.json"
    ));
    super::rounded_corners::compare_pixels(pixels, 80, [10., 130., 30.]);
}

#[test]
fn shortened_lines_receive_input_like_chrome() {
    // 인라인 요소를 누르면 문단이 입력을 받는다.
    let owner = |html: &str, target| match target {
        'b' | 'e' if !html.contains("<button") && !html.contains("display:flex") => 's',
        target => target,
    };
    let counts = super::input_targets::compare(PIXELS, owner);
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 목록을 좁히면 긴 제목이 더 줄고, 마지막 제목의 뒤에 있는 표시가 숨는다. 상자의 자리는 그대로 남는다.
#[test]
fn a_narrower_list_shortens_its_titles() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c16/root-html-text-overflow.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-text-overflow.json"
    ));
    let list = r#"<article id="list">"#;
    assert_eq!(html.matches(list).count(), 1);
    let changed = html.replace(list, r#"<article id="list" style="width:236px">"#);
    let measured = |name: &str| matches!(name, "h1" | "article" | "section" | "p" | "i" | "b");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 3, 8]);
}

/// 줄임표만 있는 값이 아니면 이유를 알린다.
#[test]
fn unsupported_values_are_reported() {
    for value in ["ellipsis clip", "\"-\" ellipsis"] {
        let style = format!("width:20px;overflow:hidden;white-space:nowrap;text-overflow:{value}");
        let html = format!("<!doctype html><html><body><p style='{style}'>XXXX</p></body></html>");
        let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(&html).unwrap();
        session
            .set_root_html_environment(360., 650., 1., spinon_style::CssMediaEnvironment::MOBILE)
            .unwrap();
        let snapshot = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
        let error = snapshot.error.unwrap();
        assert_eq!(error.code, "unsupported_root_html_default_render_style");
        assert_eq!(error.property.unwrap(), format!("text-overflow: {value}"));
    }
}

/// 줄을 나누는 문단에서 상자 바로 뒤의 줄바꿈은 다음 줄로 넘어갈 수 있다. 그 앞의 여백 때문에 상자를 숨기지 않는다.
#[test]
fn a_box_before_a_padded_break_stays() {
    let shows_box = |space: &str| {
        let style = "body,p{margin:0;font:10px/16px Ahem}i{display:inline-block;width:70px;height:9px;background:#000}";
        let own = format!("width:90px;overflow:hidden;white-space:{space};text-overflow:ellipsis");
        let content = "XX<i></i><b style='padding:0 3px'><br>X</b>";
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body><p style='{own}'>{content}</p></body></html>"
        );
        let scene = super::scene_with_height(&html, 400.);
        let mut boxes = scene.boxes().iter();
        let item = boxes.find(|item| item.frame_css_px().height() == 9.);
        item.unwrap().clip_css_px().contains(30., 8.)
    };
    assert_eq!(["normal", "nowrap"].map(shows_box), [true, false]);
}

/// `body`의 `overflow`는 화면에 적용되므로 `body`에 직접 쓴 글은 줄이지 않는다.
#[test]
fn text_of_the_page_itself_is_not_shortened() {
    let glyphs = |tag: &str| {
        let style = "body,p{margin:0;font:10px/16px Ahem}";
        let own = "width:40px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis";
        let html = match tag {
            "body" => format!("<body style='{own}'>XXXXXX</body>"),
            _ => format!("<body><p style='{own}'>XXXXXX</p></body>"),
        };
        let html = format!("<!doctype html><html><head><style>{style}</style></head>{html}</html>");
        let scene = super::scene_with_height(&html, 400.);
        scene
            .texts()
            .iter()
            .map(|text| text.glyphs().len())
            .sum::<usize>()
    };
    assert_eq!([glyphs("p"), glyphs("body")], [4, 6]);
}

/// 줄마다 글자와 요소가 많아도 줄이는 시간이 크게 늘지 않는다.
#[test]
fn many_shortened_lines_are_painted_in_time() {
    let started = std::time::Instant::now();
    let words = "<b>XX</b><em></em> ".repeat(300);
    let line = format!(
        "<p style='margin:0;width:80px;overflow:hidden;white-space:nowrap;text-overflow:ellipsis'>{words}</p>"
    );
    let style = "body,p,b,em{font:10px/16px Ahem}";
    let html = format!(
        "<!doctype html><html><head><style>{style}</style></head><body>{}</body></html>",
        line.repeat(20)
    );
    super::scene_with_height(&html, 400.);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
}
