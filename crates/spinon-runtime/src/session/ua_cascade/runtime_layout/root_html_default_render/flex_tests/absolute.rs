//! 기준 상자에서 자리를 정하는 `absolute`와 `fixed` 상자입니다.

use serde_json::Value;
use spinon_core::{HostElement, HostNodeKind};

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/absolute.json"
));

const BOXES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/absolute-boxes.json"
));

#[test]
fn absolute_boxes_paint_the_same_pixels_as_chrome() {
    super::rounded_corners::compare_pixels(REFERENCE, 318, [6., 130., 30.]);
}

/// 휴대전화의 배율에서도 같은 자리에 그린다.
#[test]
fn absolute_boxes_paint_the_same_pixels_on_a_phone_screen() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/absolute-2.625.json"
    ));
    super::rounded_corners::compare_pixels(reference, 90, [10., 60., 10.]);
}

#[test]
fn absolute_boxes_receive_input_like_chrome() {
    let counts = super::input_targets::compare(REFERENCE, |_, target| target);
    // 바깥 상자가 칸을 채우므로 칸 자신이 받는 점은 없다.
    assert!(counts[0] > 330_000 && counts[1] == 0, "{counts:?}");
}

/// `is_target`인 요소의 상자를 문서 순서로 돌려준다.
fn boxes(html: &str, height: f32, is_target: impl Fn(&HostElement) -> bool) -> Vec<[f32; 4]> {
    let (document, _, _, input) = super::prepared_html(html, height);
    let scene = super::scene_with_height(html, height);
    let boxes = super::document_boxes(&scene);
    let targets = boxes.iter().filter(|item| {
        let node = document.node(input.node_handles[&item.node_id()]).unwrap();
        matches!(node.kind(), HostNodeKind::Element(element) if is_target(element))
    });
    let frames = targets.map(|item| item.frame_css_px());
    frames
        .map(|frame| [frame.x(), frame.y(), frame.width(), frame.height()])
        .collect()
}

fn expected(case: &Value) -> [f32; 4] {
    [0, 1, 2, 3].map(|index| case["box"][index].as_f64().unwrap() as f32)
}

fn is_near(actual: [f32; 4], expected: [f32; 4]) -> bool {
    let pairs = actual.iter().zip(expected);
    pairs.into_iter().all(|(a, b)| (a - b).abs() < 0.06)
}

/// 위치를 정하지 않은 상자가 글 사이에서 원래 있던 자리에 놓이는지 비교한다.
#[test]
fn boxes_without_offsets_stay_where_the_text_left_them() {
    let reference: Value = serde_json::from_str(BOXES).unwrap();
    let style = reference["anchorStyle"].as_str().unwrap();
    let cases = reference["anchors"].as_array().unwrap();
    let page = reference["anchorsPerPage"].as_u64().unwrap() as usize;
    let mut wrong = Vec::new();
    for cases in cases.chunks(page) {
        let content: String = cases
            .iter()
            .map(|case| case["html"].as_str().unwrap())
            .collect();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let is_target = |element: &HostElement| {
            let mut names = element.attributes().keys();
            names.any(|name| name.local_name() == "class")
        };
        let placed = boxes(&html, 4000., is_target);
        assert_eq!(placed.len(), cases.len());
        for (case, actual) in cases.iter().zip(placed) {
            if !is_near(actual, expected(case)) {
                wrong.push(format!("{} {actual:?} {}", case["html"], case["box"]));
            }
        }
    }
    let list = wrong[..wrong.len().min(20)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
}

/// 화면을 기준으로 놓은 상자의 자리와, 화면 전체에서 입력을 받는 요소를 비교한다. 기준 상자가 아닌 조상은
/// 고정한 상자를 자르지 않는다.
#[test]
fn fixed_boxes_are_placed_in_the_screen() {
    let reference: Value = serde_json::from_str(BOXES).unwrap();
    let style = reference["fixedStyle"].as_str().unwrap();
    let [width, height] = [0, 1].map(|index| reference["screen"][index].as_i64().unwrap() as i32);
    let step = reference["fixedStep"].as_i64().unwrap() as i32;
    let mut wrong = Vec::new();
    let mut compared = 0;
    for case in reference["fixed"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let actual = boxes(&html, height as f32, |element| {
            matches!(element.local_name(), "footer" | "nav")
        });
        if !is_near(actual[0], expected(case)) {
            wrong.push(format!("{content} {:?} {}", actual[0], case["box"]));
        }
        let (document, _, _, input) = super::prepared_html(&html, height as f32);
        let scene = super::scene_with_height(&html, height as f32);
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| (x, y)));
        for ((x, y), expected) in points.zip(case["hits"].as_str().unwrap().chars()) {
            if expected == '?' {
                continue;
            }
            let [x, y] = [x, y].map(|at| (at * step + step / 2) as f32);
            // 아무 상자도 없는 자리를 Chrome은 html이라고 답한다.
            let hit = scene.hit_test_css_point(x, y);
            let actual = hit.map_or("html", |hit| {
                let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
                let HostNodeKind::Element(element) = node.kind() else {
                    panic!("요소가 아닌 대상")
                };
                element.local_name()
            });
            if !actual.starts_with(expected) {
                wrong.push(format!("{content} {x},{y} {actual} {expected}"));
                break;
            }
            compared += 1;
        }
    }
    let list = wrong[..wrong.len().min(20)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
    assert!(compared > 50_000, "{compared}");
}

/// 상자의 가장자리에 걸친 점이 어느 요소의 입력인지 비교한다.
#[test]
fn points_on_the_edges_go_to_the_same_element_as_chrome() {
    let reference: Value = serde_json::from_str(BOXES).unwrap();
    let style = reference["fixedStyle"].as_str().unwrap();
    for case in reference["points"].as_array().unwrap() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
        );
        let (document, _, _, input) = super::prepared_html(&html, 300.);
        let scene = super::scene_with_height(&html, 300.);
        let points = case["points"].as_array().unwrap().iter();
        for (point, expected) in points.zip(case["hits"].as_array().unwrap()) {
            let [x, y] = [0, 1].map(|axis| point[axis].as_f64().unwrap() as f32);
            let hit = scene.hit_test_css_point(x, y);
            let is_target = hit.is_some_and(|hit| {
                let node = document.node(input.node_handles[&hit.node_id()]).unwrap();
                matches!(node.kind(), HostNodeKind::Element(element) if element.local_name() == "section")
            });
            assert_eq!(is_target, expected == "section", "{content} {point}");
        }
    }
}

/// `html`과 `body`의 위치도 화면을 기준으로 정한다.
#[test]
fn root_elements_are_positioned_like_chrome() {
    let reference: Value = serde_json::from_str(BOXES).unwrap();
    let height = reference["screen"][1].as_f64().unwrap() as f32;
    for case in reference["roots"].as_array().unwrap() {
        let [root, body] = [0, 1].map(|index| case["styles"][index].as_str().unwrap());
        let html = format!(
            "<!doctype html><html><head><style>html{{{root}}}body{{font:10px/10px Ahem;{body}}}p{{margin:0}}</style></head><body><p>XXX XX</p></body></html>"
        );
        let actual = boxes(&html, height, |element| {
            matches!(element.local_name(), "body" | "p")
        });
        let expected = case["boxes"].as_array().unwrap();
        assert_eq!(actual.len(), expected.len(), "{html}");
        for (actual, expected) in actual.into_iter().zip(expected) {
            let expected = [0, 1, 2, 3].map(|index| expected[index].as_f64().unwrap() as f32);
            assert!(is_near(actual, expected), "{html} {actual:?} {expected:?}");
        }
    }
}

/// HTML 파서가 허용하는 깊이까지 겹친 절대 위치 상자도 개발 빌드의 작업 스레드에서 배치한다.
#[test]
fn deeply_nested_absolute_boxes_are_laid_out() {
    for style in [
        "position:absolute",
        "position:absolute;max-width:40px;padding:1px",
        "position:absolute;display:flex",
        "position:absolute;display:grid;inset:0",
        "position:fixed",
    ] {
        let open = format!(r#"<div style="{style}">"#).repeat(240);
        let html = format!(
            "<!doctype html><html><body>{open}글{}</body></html>",
            "</div>".repeat(240)
        );
        let layout = super::render(&html);
        assert!(layout.error.is_none(), "{style} {:?}", layout.error);
    }
}

#[test]
fn opened_menu_covers_the_text_without_pushing_it() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c12/root-html-absolute.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-absolute.json"
    ));
    let before = r#"<ul id="sort">"#;
    assert_eq!(html.matches(before).count(), 1);
    let changed = html.replace(before, r#"<ul id="sort" style="display:block">"#);
    let measured = |name: &str| !matches!(name, "html" | "body" | "main" | "li");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[1, 3, 6]);
}
