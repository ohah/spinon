//! 널리 쓰는 초기화 CSS를 고치지 않고 넣은 문서를 비교합니다.

use serde_json::Value;

macro_rules! resets {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/resets/",
            $name,
            ".css"
        )))),*]
    };
}

const RESETS: [(&str, &str); 9] = resets![
    "normalize",
    "modern-normalize",
    "bootstrap-reboot",
    "tailwind-3-preflight",
    "tailwind-4-preflight",
    "sanitize",
    "the-new-css-reset",
    "destyle",
    "ress",
];

/// 문서의 `css`가 가리키는 초기화 CSS를 넣고, 글꼴만 비교에 쓰는 것으로 바꾼다.
fn page(css: &str, base: &str, html: &str) -> String {
    let (_, reset) = RESETS.iter().find(|(name, _)| *name == css).unwrap();
    format!(
        "<!doctype html><html><head><style>{base}</style><style>{reset}</style><style>*{{font-family:Ahem!important;font-weight:400!important;font-style:normal!important}}</style></head><body>{html}</body></html>"
    )
}

/// Bootstrap은 어두운 `kbd`의 모서리를 둥글린다. Chrome은 돌출된 테두리가 있는 화면에서 곡선을 네 점만 찍어 칠한다.
fn limit(css: &str, html: &str) -> f64 {
    if css == "bootstrap-reboot" && html.contains("<kbd") {
        90.
    } else {
        20.
    }
}

/// 이 Mac의 Chrome은 글자를 조금 굵게 칠한다. 제목처럼 큰 글자의 위쪽 끝에서는 채널 차이가 151까지 난다.
fn compare(reference: &str, limits: [f64; 3]) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let scale = reference["scale"].as_f64().unwrap();
    let cell = [0, 1].map(|axis| reference["cell"][axis].as_f64().unwrap());
    let size = cell.map(|side| (side * scale) as i32);
    let viewport = spinon_style::CssViewport {
        width_css_px: cell[0] as f32,
        ..super::screen(cell[1] as f32, scale as f32)
    };
    let base = reference["style"].as_str().unwrap();
    let mut wrong = Vec::new();
    let mut counts = [0; RESETS.len()];
    for case in reference["cases"].as_array().unwrap() {
        let [css, html] = ["css", "html"].map(|key| case[key].as_str().unwrap());
        counts[RESETS.iter().position(|(name, _)| *name == css).unwrap()] += 1;
        let scene = super::scene_on(&page(css, base, html), viewport);
        let scene = scene.with_page_scale_transform(scale as f32, 1.).unwrap();
        let raster = super::raster::Raster::new_at_scale(&scene, scale, size, [255.; 3]);
        let difference = super::rounded_corners::compare_away_from_text(
            &raster,
            case,
            size,
            0,
            scale,
            limits,
            limit(css, html),
        );
        wrong.extend(difference.map(|text| format!("{css} {text}")));
    }
    assert!(counts.iter().all(|count| *count > 0));
    let list = wrong[..wrong.len().min(8)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

#[test]
fn pages_with_popular_resets_are_painted_like_chrome() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/reset-pages.json"
    ));
    compare(pages, [9., 155., 32.]);
}

#[test]
fn pages_with_popular_resets_are_painted_like_chrome_on_a_phone_screen() {
    let pages = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/reset-pages-2.625.json"
    ));
    compare(pages, [10., 155., 32.]);
}

const SCREEN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c04/root-html-resets.html"
));

/// Tailwind의 초기화 CSS를 층에 넣은 화면의 상자를 두 상태에서 비교한다.
#[test]
fn the_settings_screen_keeps_its_boxes() {
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-resets.json"
    ));
    let measured = |name: &str| matches!(name, "h1" | "ul" | "li" | "button" | "p" | "h2");
    super::box_baselines::compare_states(SCREEN, &changed_screen(), scene, measured, &[]);
}

fn changed_screen() -> String {
    let mut changed = SCREEN.to_owned();
    for (from, to) in [
        ("소식</p><button>", r#"소식</p><button class="on">"#),
        (r#"<li class="locked">"#, r#"<li class="">"#),
        (r#"<p class="tip">"#, r#"<p class="tip quiet">"#),
    ] {
        assert_eq!(changed.matches(from).count(), 1, "{from}");
        changed = changed.replace(from, to);
    }
    changed
}

/// 켠 버튼과 끈 버튼, 도움말 글자, 빈 곳에서 마우스 포인터의 모양을 본다.
#[test]
fn the_settings_screen_shows_what_can_be_pressed() {
    let changed = changed_screen();
    for (html, locked) in [(SCREEN, "not-allowed"), (changed.as_str(), "pointer")] {
        let (_, _, scene) = super::box_baselines::render(html);
        for (x, y, expected) in [
            (260., 88., "pointer"),
            (260., 145., "pointer"),
            (260., 200., locked),
            (
                260.,
                175.,
                if locked == "pointer" { "auto" } else { locked },
            ),
            (40., 268., "help"),
            (330., 268., "auto"),
            (260., 340., "auto"),
        ] {
            assert_eq!(scene.cursor_at(x, y).name(), expected, "{x},{y} {locked}");
        }
    }
}
