//! 그러데이션 배경을 Chrome과 같은 픽셀로 칠합니다.

use serde_json::Value;

use super::raster::Raster;
use super::rounded_corners::{difference, raster_of_cards};

/// Chrome은 그러데이션에 한 단계의 점묘를 섞는다. 그만큼과 반올림의 차이만 허용한다.
const DITHER: f64 = 2.1;

/// 카드 하나에서 이웃한 색의 범위를 벗어나도 되는 픽셀의 비율
const STRAYS: f64 = 0.0013;

/// Chrome에서 몇 행과 몇 열마다 하나씩 읽은 픽셀이다. 행마다 시작하는 열이 다르다.
struct Reference {
    json: Value,
    scale: f64,
    step: usize,
    /// 이웃한 색 사이에 있어도 되는 픽셀의 비율
    edges: f64,
}

impl Reference {
    fn new(source: &str, edges: f64) -> Self {
        let json: Value = serde_json::from_str(source).unwrap();
        Self {
            scale: json["scale"].as_f64().unwrap(),
            step: json["step"].as_u64().unwrap() as usize,
            edges,
            json,
        }
    }

    fn cases(&self) -> &[Value] {
        self.json["cases"].as_array().unwrap()
    }

    fn style(&self) -> &str {
        self.json["style"].as_str().unwrap()
    }

    fn cell(&self) -> [i32; 2] {
        [0, 1].map(|axis| self.json["cell"][axis].as_i64().unwrap() as i32)
    }

    /// 읽은 픽셀의 자리와 색
    fn pixels(&self, case: &Value) -> Vec<([i32; 2], [f64; 3])> {
        let mut pixels = Vec::new();
        for (index, row) in case["pixels"].as_array().unwrap().iter().enumerate() {
            let runs = row.as_array().unwrap().chunks(2);
            let colors = runs.flat_map(|run| {
                let count = run[0].as_u64().unwrap() as usize;
                let color = u32::from_str_radix(run[1].as_str().unwrap(), 16).unwrap();
                let channel = |shift: u32| f64::from(color >> shift & 255);
                std::iter::repeat_n([channel(16), channel(8), channel(0)], count)
            });
            for (column, color) in colors.enumerate() {
                let x = index % self.step + column * self.step;
                pixels.push(([x as i32, (index * self.step) as i32], color));
            }
        }
        pixels
    }

    /// 색이 갑자기 바뀌는 곳에서는 이웃한 픽셀의 색 사이에 있으면 된다. 둥근 테두리의 곡선이나 소수 크기로
    /// 되풀이하는 그림에서는 몇 픽셀이 조금 더 다를 수 있다. 허용한 범위를 벗어나면 다른 픽셀을 알린다.
    fn difference(&self, case: &Value, raster: &Raster, top: i32) -> Option<(f64, String)> {
        let [width, height] = self
            .cell()
            .map(|side| (f64::from(side) * self.scale) as i32);
        let pixels = self.pixels(case);
        let (mut edges, mut strays, mut first) = (0, 0, None);
        let mut largest = 0_f64;
        for ([x, y], expected) in &pixels {
            let actual = raster.at([*x, top + y]);
            if difference(actual, *expected) <= DITHER {
                continue;
            }
            let near = |at: i32, end: i32| (at - 1).max(0)..=(at + 1).min(end - 1);
            let mut range = [actual, actual];
            for (y, x) in near(*y, height).flat_map(|y| near(*x, width).map(move |x| (y, x))) {
                let color = raster.at([x, top + y]);
                for channel in 0..3 {
                    range[0][channel] = range[0][channel].min(color[channel]);
                    range[1][channel] = range[1][channel].max(color[channel]);
                }
            }
            let beyond = (0..3).map(|channel| {
                let color = expected[channel];
                (range[0][channel] - color).max(color - range[1][channel])
            });
            let beyond = beyond.fold(0., f64::max);
            if beyond <= DITHER {
                edges += 1;
            } else {
                strays += 1;
                largest = largest.max(beyond);
                first.get_or_insert((x, y, actual.map(f64::round), expected));
            }
        }
        let share = |count: i32| f64::from(count) / pixels.len() as f64;
        let (edges, strays) = (share(edges), share(strays));
        let is_same = strays <= STRAYS && largest <= 30. && edges <= self.edges;
        let text = || format!("{strays:.4} {largest:.1} {edges:.3} {first:?}");
        (!is_same).then(|| (strays, text()))
    }
}

fn assert_same(mut wrong: Vec<(f64, String)>) {
    wrong.sort_by(|a, b| b.0.total_cmp(&a.0));
    let list: Vec<_> = wrong.iter().take(60).map(|item| item.1.as_str()).collect();
    let list = list.join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

fn compare_cards(source: &str, edges: f64) {
    let reference = Reference::new(source, edges);
    let mut wrong = Vec::new();
    for cases in reference.cases().chunks(20) {
        let (raster, [_, height]) =
            raster_of_cards(cases, reference.style(), reference.cell(), reference.scale);
        for (number, case) in cases.iter().enumerate() {
            let difference = reference.difference(case, &raster, number as i32 * height);
            wrong.extend(difference.map(|(share, text)| {
                let html = case["html"].as_str().unwrap();
                (share, format!("다름 {text} {html}"))
            }));
        }
    }
    assert_same(wrong);
}

/// 문서마다 화면을 따로 열고, 기준에 적힌 만큼 스크롤한다.
fn compare_pages(source: &str) {
    let reference = Reference::new(source, 0.08);
    let (scale, cell) = (reference.scale, reference.cell());
    let viewport = spinon_style::CssViewport {
        width_css_px: cell[0] as f32,
        ..super::screen(cell[1] as f32, scale as f32)
    };
    let mut wrong = Vec::new();
    for case in reference.cases() {
        let [root, body, content] = ["root", "body", "html"].map(|key| case[key].as_str().unwrap());
        let html = format!(
            r#"<!doctype html><html style="{root}"><head><style>{}</style></head><body style="{body}">{content}</body></html>"#,
            reference.style()
        );
        let scene = super::scene_on(&html, viewport);
        let scene = scene.with_page_scale_transform(scale as f32, 1.).unwrap();
        let scroll = [0, 1].map(|axis| case["scroll"][axis].as_f64().unwrap());
        let pixels = scroll.map(|css| (css * scale).round() as i32);
        let scene = scene.with_page_scroll_px(pixels);
        assert_eq!(scene.page_scroll_px(), pixels, "{html}");
        let size = cell.map(|side| (f64::from(side) * scale) as i32);
        let canvas = scene.page_background().unwrap();
        let canvas = [0, 1, 2].map(|channel| f64::from(canvas[channel]));
        let raster = Raster::new_at_scale(&scene, scale, size, canvas);
        let difference = reference.difference(case, &raster, 0);
        wrong.extend(difference.map(|(share, text)| {
            let text = format!("다름 {text} {scroll:?} html={root} body={body} {content}");
            (share, text)
        }));
    }
    assert_same(wrong);
}

macro_rules! reference {
    ($name:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/",
            $name,
            ".json"
        ))
    };
}

#[test]
fn gradient_shapes_match_chrome() {
    compare_cards(reference!("gradient-shapes"), 0.08);
}

#[test]
fn gradient_shapes_match_chrome_on_a_phone_screen() {
    compare_cards(reference!("gradient-shapes-2.625"), 0.08);
}

#[test]
fn placed_gradients_match_chrome() {
    compare_cards(reference!("gradient-places"), 0.08);
}

#[test]
fn placed_gradients_match_chrome_on_a_phone_screen() {
    compare_cards(reference!("gradient-places-2.625"), 0.08);
}

/// 자주 쓰는 방법과, 무작위 카드에서는 드문 자리와 크기를 모았다.
#[test]
fn common_uses_and_rare_sizes_match_chrome() {
    compare_cards(reference!("gradient-uses"), 0.02);
}

#[test]
fn common_uses_and_rare_sizes_match_chrome_on_a_phone_screen() {
    compare_cards(reference!("gradient-uses-2.625"), 0.02);
}

/// 여러 줄에 걸친 인라인 요소에서는 모든 줄을 이어 붙인 상자에 그림을 놓는다.
#[test]
fn inline_gradients_match_chrome() {
    // 글자의 가장자리도 있다.
    compare_cards(reference!("gradient-inlines"), 0.12);
}

#[test]
fn inline_gradients_match_chrome_on_a_phone_screen() {
    compare_cards(reference!("gradient-inlines-2.625"), 0.12);
}

/// `html`과 `body`의 배경은 페이지 전체에 번지고, 그림의 자리는 언제나 `html` 상자에서 잰다.
#[test]
fn page_gradients_match_chrome() {
    compare_pages(reference!("gradient-pages"));
}

#[test]
fn page_gradients_match_chrome_on_a_phone_screen() {
    compare_pages(reference!("gradient-pages-2.625"));
}

/// 그러데이션만 있는 인라인 요소도 배경색이 있는 요소처럼 상자를 만들어, 글자가 그 상자를 따라간다.
#[test]
fn a_gradient_makes_an_inline_box_like_a_color() {
    let baselines = |background: &str| {
        let html = format!(
            r#"<!doctype html><html><head><style>body{{margin:0}}p{{margin:0;padding-top:2.429px;font:10px/7px Ahem}}i{{display:inline-block;width:18px;height:13px}}</style></head><body><p><b style="background:{background}">XXX</b> <i></i></p></body></html>"#
        );
        let scene = super::scene_on(&html, super::screen(80., 2.625));
        let glyphs = scene.texts().iter().flat_map(|text| text.glyphs());
        glyphs
            .map(|glyph| glyph.baseline_y_px())
            .collect::<Vec<_>>()
    };
    let gradient = baselines("linear-gradient(#ffe9a8,#ffe9a8)");
    assert_eq!(gradient, baselines("#ffe9a8"));
    assert_ne!(gradient, baselines("none"));
}

/// 사용량과 페이지의 색을 바꿔도 상자와 글은 제자리에 있다.
#[test]
fn a_new_background_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-gradients.html"
    ));
    assert_eq!(html.matches("<body>").count(), 1);
    assert_eq!(html.matches("<section>").count(), 1);
    let changed = html
        .replace(
            "<body>",
            r#"<body style="background:linear-gradient(#f4b183, #edf2f7 420px)">"#,
        )
        .replace(
            "<section>",
            r#"<section style="background:linear-gradient(90deg, #c9507a 75%, #ffffff 75%)">"#,
        );
    let measured = |name: &str| {
        let names = ["h1", "article", "section", "p", "div", "figure", "aside"];
        names.contains(&name)
    };
    let scene = reference!("root-html-gradients");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 5, 7]);
}

/// 그러데이션이 아닌 그림이나 아직 그리지 못하는 방법은 블록과 인라인 요소에서 모두 이유를 알린다.
#[test]
fn unsupported_backgrounds_are_reported() {
    let failure = |tag: &str, style: &str| {
        let html = format!(
            r#"<!doctype html><html><head></head><body><{tag} style="{style}">XX</{tag}></body></html>"#
        );
        super::render(&html).error.map(|error| error.code)
    };
    let gradient = "background-image:linear-gradient(red,blue)";
    for tag in ["section", "b"] {
        for (style, expected) in [
            (
                "background-image:url(photo.png)",
                "unsupported_computed_value",
            ),
            (
                "background:linear-gradient(red,blue) fixed",
                "unsupported_computed_value",
            ),
            (
                "background:-webkit-linear-gradient(red,blue)",
                "unsupported_computed_value",
            ),
            (
                "background:linear-gradient(red min(10px,5%),blue)",
                "unsupported_computed_value",
            ),
            (
                "{};background-size:min(10px,50%)",
                "unsupported_computed_value",
            ),
            (
                "{};background-blend-mode:multiply",
                "unsupported_computed_value",
            ),
            (
                "{};box-decoration-break:clone",
                "unsupported_computed_value",
            ),
            ("{};background-clip:border-area", "cascade_diagnostics"),
            (
                "{};-webkit-background-clip:border-area",
                "cascade_diagnostics",
            ),
            ("background:red border-area", "cascade_diagnostics"),
            (
                "background:linear-gradient(red 10% 20% 30%,blue)",
                "cascade_diagnostics",
            ),
        ] {
            let style = style.replace("{}", gradient);
            assert_eq!(failure(tag, &style), Some(expected), "{tag} {style}");
        }
        for style in [
            "background:linear-gradient(red)",
            "background:linear-gradient(in oklch longer hue,red,blue)",
            "background:repeating-conic-gradient(from .1turn,red 0 25%,blue 0 50%)",
            "--c:red;background:linear-gradient(var(--c) 2em,blue 10vw) 0 0/2rem 5vh",
            "background-image:none,linear-gradient(red,blue)",
            "background-attachment:fixed",
            "background:linear-gradient(red,blue);background-clip:text",
            "background:linear-gradient(red,blue);-webkit-background-clip:text",
            "background:linear-gradient(red,blue) text,red",
        ] {
            assert_eq!(failure(tag, style), None, "{tag} {style}");
        }
    }
    // 화면에 나오지 않는 요소의 값은 확인하지 않는다.
    assert_eq!(
        failure("section", "display:none;background:url(photo.png)"),
        None
    );
}

/// 그러데이션을 많이 놓은 문서도 제때 그린다.
#[test]
fn many_gradients_are_painted_in_time() {
    let started = std::time::Instant::now();
    let row = r#"<p>X<b>XX XXX</b></p>"#.repeat(2_000);
    let html = format!(
        r#"<!doctype html><html><head><style>p{{margin:0;font:10px/16px Ahem;border-radius:9px;background:linear-gradient(45deg,red,blue 0 50%,red),conic-gradient(red,blue)}}b{{background:linear-gradient(transparent 60%,#ffe9a8 60%)}}</style></head><body>{row}</body></html>"#
    );
    let scene = super::scene_with_height(&html, 400.);
    let texts = scene.texts().iter();
    let inline: usize = texts.map(|text| text.backgrounds().len()).sum();
    assert_eq!(inline, 2_000);
    let bounds = [0, 0, 945, i32::MAX];
    let paints = scene.boxes().iter();
    let paints: usize = paints
        .map(|item| scene.background_paints(item, bounds, [2.625; 2]).len())
        .sum();
    assert_eq!(paints, 2_000);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
}
