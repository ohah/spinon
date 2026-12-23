use serde_json::Value;

use super::raster::Raster;

fn difference(a: [f64; 3], b: [f64; 3]) -> f64 {
    let channels = a.iter().zip(b).map(|(a, b)| (a - b).abs());
    channels.fold(0., f64::max)
}

#[test]
fn shadows_paint_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/shadow-pixels.json"
    )))
    .unwrap();
    let number = |value: &Value| value.as_i64().unwrap() as i32;
    let [width, height] = [0, 1].map(|index| number(&reference["cell"][index]));
    let step = number(&reference["step"]);
    let cases = reference["cases"].as_array().unwrap();
    let cells: String = cases
        .iter()
        .map(|case| {
            let html = case["html"].as_str().unwrap();
            format!(
                r#"<div style="overflow:hidden;width:{width}px;height:{height}px">{html}</div>"#
            )
        })
        .collect();
    let style = reference["style"].as_str().unwrap();
    let html = format!(
        r#"<!doctype html><html><head><style>{style}</style></head><body>{cells}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    let size = [width, height * cases.len() as i32];
    let scene = super::scene_with_height(&html, size[1] as f32 + 100.);
    let raster = Raster::new(&scene, size, [255.; 3]);
    let columns = (width / step) as usize;
    let (mut total, mut far) = (0, 0);
    for (number, case) in cases.iter().enumerate() {
        let pixels = case["pixels"].as_str().unwrap();
        let channel = |at: usize| f64::from(u8::from_str_radix(&pixels[at..at + 2], 16).unwrap());
        let (mut worst, mut sum, mut count) = ((0., [0; 2], [0.; 3], [0.; 3]), 0., 0);
        for index in 0..pixels.len() / 6 {
            let expected = [0, 2, 4].map(|at| channel(6 * index + at));
            let at = [index % columns, index / columns].map(|at| at as i32 * step + 1);
            let actual = raster.at([at[0], at[1] + number as i32 * height]);
            // 곡선의 픽셀은 Chrome이 몇 단계로만 섞는다. 이웃한 픽셀의 색을 벗어나지 않으면 자리는 같다.
            let near = |axis: usize, end: i32| (at[axis] - 1).max(0)..=(at[axis] + 1).min(end - 1);
            let mut outside = 0_f64;
            for (channel, expected) in expected.iter().enumerate() {
                let around = near(1, height).flat_map(|y| {
                    let top = number as i32 * height;
                    near(0, width).map(move |x| [x, y + top])
                });
                let (low, high) = around
                    .map(|at| raster.at(at)[channel])
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
                        (low.min(value), high.max(value))
                    });
                outside = outside.max(low - expected).max(expected - high);
            }
            let off = difference(actual, expected);
            if outside > worst.0 {
                worst = (outside, at, actual, expected);
            }
            far += i32::from(outside > 3.);
            sum += off;
            count += 1;
        }
        assert!(worst.0 < 20., "{number} {worst:?} {}", case["html"]);
        assert!(
            sum < 1.1 * f64::from(count),
            "{number} {} {}",
            sum / f64::from(count),
            case["html"]
        );
        total += count;
    }
    // 곡선이 지나는 픽셀에서만 조금 벗어난다.
    assert!(total > 300_000 && far < 80, "{far} / {total}");
}

#[test]
fn shadows_do_not_receive_input() {
    let html = r#"<!doctype html><html><head></head><body style="margin:0"><section style="padding:20px"><article style="width:40px;height:20px;box-shadow:10px 10px 4px 8px #000"></article></section><main id="app">Spinon 루트 HTML</main></body></html>"#;
    let (document, _, _, input) = super::prepared_html(html, 400.);
    let scene = super::scene_with_height(html, 400.);
    let target = |x, y| {
        let hit = scene.hit_test_css_point(x, y).unwrap();
        let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
        match node.kind() {
            spinon_core::HostNodeKind::Element(element) => element.local_name().to_owned(),
            _ => panic!("요소가 아닌 대상"),
        }
    };
    assert_eq!(target(59., 39.), "article");
    for (x, y) in [(61., 30.), (40., 41.), (75., 55.)] {
        assert_eq!(target(x, y), "section");
    }
}

#[test]
fn inline_shadows_are_rejected() {
    let html = |display: &str| {
        format!(
            r#"<!doctype html><html><head><style>mark {{ box-shadow:0 0 4px #000; display:{display} }}</style></head><body><p>글 <mark>그림자</mark></p><main id="app">Spinon 루트 HTML</main></body></html>"#
        )
    };
    let failure = |display| super::render(&html(display)).error.map(|error| error.code);
    assert_eq!(
        failure("inline"),
        Some("unsupported_root_html_default_render_inline_paint")
    );
    assert_eq!(failure("block"), None);
}

#[test]
fn raised_card_keeps_every_box_in_place() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c22/root-html-box-shadow.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-box-shadow.json"
    ));
    let before = r#"<article id="card">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(
        before,
        r#"<article id="card" style="box-shadow:0 2px 4px rgb(20 42 70 / .3),0 18px 32px -6px rgb(20 42 70 / .6)">"#,
    );
    let measured = |name: &str| {
        matches!(
            name,
            "ul" | "li" | "article" | "p" | "aside" | "div" | "section"
        )
    };
    super::box_baselines::compare_states(html, &changed, scene, measured, &[5, 6]);
}
