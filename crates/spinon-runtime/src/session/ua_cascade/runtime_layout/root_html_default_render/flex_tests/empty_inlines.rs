//! 글이 없는 인라인 요소입니다. 여백과 테두리만큼 자리를 차지하고 배경을 그립니다.

use std::collections::BTreeMap;

use serde_json::Value;
use spinon_core::{HostNodeHandle, HostNodeKind, NodeId};

/// 문단의 크기와, 인라인 요소가 줄마다 차지하는 테두리 상자, 글자가 이어지는 구간의 왼쪽과 위, 너비입니다.
#[derive(Debug, Default)]
struct Paragraph {
    size: [f32; 2],
    inlines: Vec<Vec<[f32; 4]>>,
    texts: Vec<[f32; 3]>,
}

fn paragraphs(html: &str) -> Result<Vec<Paragraph>, String> {
    let viewport = super::screen(40_000., 1.);
    let (document, root, styles, input) = super::prepared_html_on(html, viewport);
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &document,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .map_err(|error| error.to_string())?;
    let layout = &output.layout;
    let descendants = |root: HostNodeHandle| {
        let mut found = Vec::new();
        let mut pending = vec![root];
        while let Some(handle) = pending.pop() {
            found.push(handle);
            let children: Vec<_> = document.children(handle).into_iter().flatten().collect();
            pending.extend(children.into_iter().rev());
        }
        found
    };
    let name = |handle: &HostNodeHandle| match document.node(*handle).unwrap().kind() {
        HostNodeKind::Element(element) => element.local_name().to_owned(),
        _ => String::new(),
    };
    let sections = descendants(root).into_iter();
    let sections = sections.filter(|handle| name(handle) == "section");
    let paragraph = |section: HostNodeHandle| {
        let origin = layout.frames[&section.id()];
        let mut result = Paragraph {
            size: [origin.width, origin.height],
            ..Paragraph::default()
        };
        let mut inlines = BTreeMap::<NodeId, Vec<[f32; 4]>>::new();
        let inside = descendants(section);
        for handle in &inside {
            let node = handle.id();
            let Some(frame) = layout.frames.get(&node) else {
                continue;
            };
            let own = layout.text_layouts.get(&node);
            let own = own.map(|text| ([0., 0.], &text.layout));
            let parts = layout.text_flow_layouts.get(&node).into_iter().flatten();
            let parts = parts.map(|item| ([item.frame.x, item.frame.y], &item.snapshot.layout));
            for ([left, top], text) in own.into_iter().chain(parts) {
                let (left, top) = (frame.x + left - origin.x, frame.y + top - origin.y);
                for item in &text.inline_boxes {
                    let rect = item.rect;
                    let rect = [left + rect.x, top + rect.y, rect.width, rect.height];
                    inlines.entry(item.node).or_default().push(rect);
                }
                for fragment in &text.text_fragments {
                    let run = &text.runs[fragment.first_glyph.0];
                    let ascent = run.font_metrics.ascent.round();
                    let y = top + run.baseline - ascent;
                    result.texts.push([left + fragment.x, y, fragment.width]);
                }
            }
        }
        let elements = inside
            .iter()
            .filter(|handle| matches!(&*name(handle), "em" | "span"));
        let rects = elements.map(|handle| inlines.remove(&handle.id()).unwrap_or_default());
        result.inlines = rects.collect();
        result
    };
    Ok(sections.map(paragraph).collect())
}

/// 넓이가 없는 상자를 빼고 위와 왼쪽부터 놓습니다. 이어진 글자 구간은 합칩니다.
fn sorted<const N: usize>(values: &[[f32; N]], merges: bool) -> Vec<[f32; N]> {
    let mut values: Vec<_> = values
        .iter()
        .copied()
        .filter(|value| value[2] > 0.01)
        .collect();
    values.sort_by_key(|value| [value[1], value[0]].map(|value| (value * 8.).round() as i64));
    let mut result = Vec::<[f32; N]>::new();
    for value in values {
        match result.last_mut() {
            Some(last)
                if merges
                    && (last[1] - value[1]).abs() < 0.06
                    && last[0] + last[2] > value[0] - 0.06 =>
            {
                last[2] = last[2].max(value[0] + value[2] - last[0]);
            }
            _ => result.push(value),
        }
    }
    result
}

fn is_near<const N: usize>(a: &[[f32; N]], b: &[[f32; N]]) -> bool {
    let near = |(a, b): (&[f32; N], &[f32; N])| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.12);
    a.len() == b.len() && a.iter().zip(b).all(near)
}

fn numbers<const N: usize>(value: &Value) -> [f32; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap() as f32)
}

#[test]
fn empty_elements_share_lines_like_chrome() {
    let reference: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/empty-inlines.json"
    )))
    .unwrap();
    let style = reference["style"].as_str().unwrap();
    let mut wrong = Vec::new();
    let mut elements = 0;
    for cases in reference["cases"].as_array().unwrap().chunks(40) {
        let content: String = cases
            .iter()
            .map(|case| case["html"].as_str().unwrap())
            .collect();
        let document = |content: &str| {
            format!(
                "<!doctype html><html><head><style>{style}</style></head><body>{content}</body></html>"
            )
        };
        let placed = match paragraphs(&document(&content)) {
            Ok(placed) => placed,
            Err(_) => {
                for case in cases {
                    let html = case["html"].as_str().unwrap();
                    if let Err(error) = paragraphs(&document(html)) {
                        wrong.push(format!("{html}\n  {error}"));
                    }
                }
                continue;
            }
        };
        assert_eq!(placed.len(), cases.len());
        for (case, actual) in cases.iter().zip(placed) {
            let list = |value: &Value| value.as_array().unwrap().clone();
            let size = numbers::<2>(&case["size"]);
            let texts: Vec<_> = list(&case["texts"]).iter().map(numbers::<3>).collect();
            let inlines = list(&case["inlines"]).into_iter();
            let inlines: Vec<Vec<_>> = inlines
                .map(|rects| list(&rects).iter().map(numbers::<4>).collect())
                .collect();
            elements += inlines.len();
            // Chrome은 오른쪽에서 왼쪽으로 쓰는 줄에서 맞닿은 조각도 나누어 알려 준다.
            let is_rtl = case["html"].as_str().unwrap().contains("direction:rtl");
            let texts = [&texts, &actual.texts].map(|texts| sorted(texts, true));
            let rects: Vec<_> = inlines
                .iter()
                .zip(&actual.inlines)
                .map(|(expected, actual)| [expected, actual].map(|rects| sorted(rects, is_rtl)))
                .collect();
            let same = is_near(&[size], &[actual.size])
                && is_near(&texts[0], &texts[1])
                && inlines.len() == actual.inlines.len()
                && rects.iter().all(|[a, b]| is_near(a, b));
            if !same {
                let rects = rects
                    .iter()
                    .enumerate()
                    .filter(|(_, [a, b])| !is_near(a, b));
                let rects: Vec<_> = rects.take(3).collect();
                wrong.push(format!(
                    "{}\n  크기 {size:?} {:?} 요소 {rects:?} 글자 {texts:?}",
                    case["html"].as_str().unwrap(),
                    actual.size,
                ));
            }
        }
    }
    let list = wrong[..wrong.len().min(400)].join("\n");
    assert!(wrong.is_empty(), "{}가지가 다름\n{list}", wrong.len());
    assert!(elements > 1000, "{elements}");
}

const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/empty-inline-pixels.json"
));

#[test]
fn empty_elements_overlap_like_chrome() {
    super::rounded_corners::compare_pixels(PIXELS, 203, [9., 130., 30.]);
}

#[test]
fn empty_elements_overlap_like_chrome_on_a_phone_screen() {
    let reference = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/empty-inline-pixels-2.625.json"
    ));
    super::rounded_corners::compare_pixels(reference, 80, [10., 60., 10.]);
}

#[test]
fn empty_elements_receive_input_like_chrome() {
    // 글 사이의 요소를 누르면 문단이 입력을 받는다.
    let owner = |_: &str, target| match target {
        'e' | 'b' => 's',
        target => target,
    };
    let counts = super::input_targets::compare(PIXELS, owner);
    assert!(counts[0] > 100_000, "{counts:?}");
}

/// 첫 구간의 선을 늘이면 마지막 도시가 다음 줄로 넘어가고 아래의 카드가 내려간다.
#[test]
fn a_longer_leg_wraps_the_last_city() {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/c15/root-html-empty-inline.html"
    ));
    let scene = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/root-html-empty-inline.json"
    ));
    let mut changed = html.to_owned();
    for (before, after) in [
        (
            r#"id="leg" class="leg""#,
            r#"id="leg" class="leg" style="padding:0 78px""#,
        ),
        (
            r#"id="done" class="part done""#,
            r#"id="done" class="part done" style="padding:0 75px""#,
        ),
    ] {
        assert_eq!(html.matches(before).count(), 1);
        changed = changed.replace(before, after);
    }
    let measured = |name: &str| matches!(name, "h1" | "article" | "p");
    super::box_baselines::compare_states(html, &changed, scene, measured, &[0, 2, 4]);
}

/// 줄보다 넓은 상자 뒤에서 글이 없는 요소와 공백으로 시작하는 요소는 통째로 다음 줄에 놓인다.
#[test]
fn an_element_after_a_wide_box_stays_on_one_line() {
    let box_of = |width: u32| format!("<i style='width:{width}px;height:5px'></i>");
    let html = format!(
        "<!doctype html><html><head><style>body{{margin:0}}body,section,span,em,i{{font:10px/10px Ahem}}i{{display:inline-block}}</style></head><body><section style='width:90px'>{}<span style='padding:0 6px'><em></em> {}XX</span></section></body></html>",
        box_of(103),
        box_of(8),
    );
    let placed = paragraphs(&html).unwrap();
    assert_eq!(placed[0].size, [90., 20.]);
    let [outer] = placed[0].inlines[0][..] else {
        panic!("{placed:?}");
    };
    assert_eq!([outer[0], outer[1]], [0., 10.]);
}

/// 글이 없는 요소를 깊게 겹치거나 많이 늘어놓아도 배치하는 시간이 크게 늘지 않는다.
#[test]
fn many_empty_elements_are_laid_out_in_time() {
    let open = "<em style='padding:0 1px'>".repeat(200);
    let close = "</em>".repeat(200);
    let long = "X <em style='padding:0 6px'></em> ".repeat(1500);
    let html = format!(
        "<!doctype html><html><head><style>div{{font:10px/10px Ahem;width:300px}}</style></head><body><div>{open}{close}</div><div>{long}</div></body></html>"
    );
    let started = std::time::Instant::now();
    super::scene_with_height(&html, 40_000.);
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
}
