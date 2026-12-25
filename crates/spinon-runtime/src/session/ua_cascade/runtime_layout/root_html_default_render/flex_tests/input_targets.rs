//! 점마다 입력을 받는 요소를 Chrome에서 읽은 기준과 비교합니다.

use serde_json::Value;

/// 기준에 적힌 요소의 첫 글자를 `owner`로 바꿔 비교하고, 요소가 받은 점과 칸이 받은 점의 수를 돌려줍니다.
pub(super) fn compare(reference: &str, owner: impl Fn(&str, char) -> char) -> [usize; 2] {
    compare_with(reference, |html, actual, expected| {
        actual == owner(html, expected)
    })
}

/// 점마다 입력을 받은 요소와 기준에 적힌 요소의 첫 글자를 `is_same`으로 비교합니다.
pub(super) fn compare_with(
    reference: &str,
    is_same: impl Fn(&str, char, char) -> bool,
) -> [usize; 2] {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let number = |value: &Value| value.as_i64().unwrap() as i32;
    let [width, height] = [0, 1].map(|index| number(&reference["cell"][index]));
    let step = number(&reference["step"]);
    let style = reference["style"].as_str().unwrap();
    let mut counts = [0; 2];
    let mut wrong = Vec::new();
    for (index, case) in reference["cases"].as_array().unwrap().iter().enumerate() {
        let content = case["html"].as_str().unwrap();
        let html = format!(
            r#"<!doctype html><html><head><style>{style}</style></head><body><address style="overflow:hidden;font-style:normal;width:{width}px;height:{height}px">{content}</address><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let (document, _, _, input) = super::prepared_html(&html, 400.);
        let scene = super::scene_with_height(&html, 400.);
        let points = (0..height / step).flat_map(|y| (0..width / step).map(move |x| (x, y)));
        for ((x, y), expected) in points.zip(case["hits"].as_str().unwrap().chars()) {
            // 바로 옆에서 대상이 달라지는 점이다.
            if expected == '?' {
                continue;
            }
            let [x, y] = [x, y].map(|at| (at * step + step / 2) as f32);
            let hit = scene.hit_test_css_point(x, y).unwrap();
            let node = document
                .node(input.node_handles[&hit.node_id().originating_element()])
                .unwrap();
            let actual = match node.kind() {
                spinon_core::HostNodeKind::Element(element) => element.local_name(),
                _ => panic!("요소가 아닌 대상"),
            };
            let actual = if actual == "address" {
                '-'
            } else {
                actual.chars().next().unwrap()
            };
            if !is_same(content, actual, expected) {
                wrong.push(format!("{index}: {x},{y} {actual} != {expected} {content}"));
                break;
            }
            counts[usize::from(actual == '-')] += 1;
        }
    }
    assert!(
        wrong.is_empty(),
        "{}가지가 다름\n{}",
        wrong.len(),
        wrong[..wrong.len().min(8)].join("\n")
    );
    counts
}
