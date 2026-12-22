use std::collections::BTreeMap;

use serde_json::Value;
use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId, StyleRevision};
use spinon_layout::LayoutOutput;
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};

use super::prepared_html;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/button-content-alignment.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/button-content-alignment.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/button-content-alignment-cases.json"
));
const PEER: &str = r#"<div style="font-family:sans-serif;font-size:32px;line-height:60px">H</div>"#;
const APP: &str = r#"<main id="app">Spinon 루트 HTML</main></body></html>"#;

fn near(actual: &[f32], expected: &[f32]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 0.1)
}

fn numbers(value: &Value) -> Vec<f32> {
    serde_json::from_value(value.clone()).unwrap()
}

fn local_name(doc: &HostDocumentSnapshot, handle: HostNodeHandle) -> Option<&str> {
    match doc.node(handle).unwrap().kind() {
        HostNodeKind::Element(element) => Some(element.local_name()),
        _ => None,
    }
}

fn sorted(mut values: Vec<f32>) -> Vec<f32> {
    values.sort_by(f32::total_cmp);
    values.dedup();
    values
}

#[test]
fn button_content_moves_with_height_and_keeps_hit_targets() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    for state in ["initial", "changed", "initial"] {
        let html = if state == "changed" {
            let (from, to) = (
                r#"id="first" style="height:60px""#,
                r#"id="first" style="height:84px""#,
            );
            assert_eq!(HTML.matches(from).count(), 1);
            HTML.replace(from, to)
        } else {
            HTML.to_owned()
        };
        let (doc, root, styles, mut input) = prepared_html(&html, 780.);
        for p in input.paragraph_styles.values_mut() {
            if p.font_family == "Ahem" {
                p.font_family = "Ahem, \"Noto Sans KR\"".into();
            }
        }
        let viewport = styles.viewport;
        let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles,
            viewport,
            input.resources().unwrap(),
        )
        .unwrap();
        let current =
            CurrentLayoutInputs::for_host_document(&doc, StyleRevision::INITIAL, viewport);
        let rendered = build_runtime_render_snapshot(&doc, root, &out, current).unwrap();
        let rendered = super::super::attach(&doc, root, &out, &input, None, rendered).unwrap();
        // 실제로 그리는 글자의 기준선을 화면 좌표로 모은다.
        let glyphs: BTreeMap<NodeId, Vec<f32>> = rendered
            .texts()
            .iter()
            .map(|text| {
                let top = text.origin_y_css_px();
                let baselines = text
                    .glyphs()
                    .iter()
                    .map(|glyph| top + glyph.baseline_y_px() as f32)
                    .collect();
                (text.node_id(), sorted(baselines))
            })
            .collect();
        let boxes: Vec<_> = rendered
            .boxes()
            .iter()
            .filter(|b| {
                let name = local_name(&doc, input.node_handles[&b.node_id()]);
                matches!(name, Some("div" | "button"))
            })
            .collect();
        let reference = scene[state].as_array().unwrap();
        assert_eq!(boxes.len(), reference.len(), "{state}");
        for (index, (b, sample)) in boxes.iter().zip(reference).enumerate() {
            let r = b.frame_css_px();
            let actual = [r.x(), r.y(), r.width(), r.height()];
            let expected = numbers(&sample["box"]);
            assert!(
                near(&actual, &expected),
                "{state} {index} {expected:?} -> {actual:?}"
            );
            // Flex 버튼의 글자는 텍스트 노드가 소유한다.
            let handle = input.node_handles[&b.node_id()];
            let direct = doc
                .children(handle)
                .unwrap()
                .filter(|child| local_name(&doc, *child).is_none())
                .map(|child| child.id());
            let baselines = sorted(
                std::iter::once(b.node_id())
                    .chain(direct)
                    .filter_map(|id| glyphs.get(&id))
                    .flatten()
                    .copied()
                    .collect(),
            );
            let expected = numbers(&sample["baselines"]);
            assert!(
                near(&baselines, &expected),
                "{state} {index} {expected:?} -> {baselines:?}"
            );
        }
        // 첫 버튼의 아래쪽 여백, 가운데로 옮긴 블록, 옆 표식에서 입력 대상을 확인한다.
        for index in [1, 2, 9, reference.len() - 1] {
            let [x, y, width, height] = numbers(&reference[index]["box"])[..] else {
                unreachable!()
            };
            let hit = rendered
                .hit_test_css_point(x + width - 1., y + height - 1.)
                .unwrap();
            assert_eq!(hit.node_id(), boxes[index].node_id(), "{state} {index}");
        }
    }
}

/// 카드 안의 상자와 글자 기준선을 카드의 왼쪽 위를 기준으로 모은다.
fn collect(
    doc: &HostDocumentSnapshot,
    out: &LayoutOutput,
    card: HostNodeHandle,
) -> (Vec<[f32; 4]>, Vec<f32>) {
    let origin = out.frames[&card.id()];
    let (mut boxes, mut baselines) = (Vec::new(), Vec::new());
    let mut pending = vec![card];
    while let Some(handle) = pending.pop() {
        let id = handle.id();
        if let Some(frame) = out.frames.get(&id) {
            let top = frame.y - origin.y;
            let hidden = frame.width == 0. && frame.height == 0.;
            if handle != card && local_name(doc, handle).is_some_and(|n| n != "span") && !hidden {
                boxes.push([frame.x - origin.x, top, frame.width, frame.height]);
            }
            if let Some(text) = out.text_layouts.get(&id) {
                let edges = out.used_box_edges[&id];
                let top = top + edges.border.top + edges.padding.top;
                baselines.extend(text.layout.lines.iter().map(|line| top + line.baseline));
            }
            for segment in out.text_flow_layouts.get(&id).into_iter().flatten() {
                let top = top + segment.frame.y;
                let lines = &segment.snapshot.layout.lines;
                baselines.extend(lines.iter().map(|line| top + line.baseline));
            }
        }
        let children: Vec<_> = doc.children(handle).unwrap().collect();
        pending.extend(children.into_iter().rev());
    }
    (boxes, sorted(baselines))
}

fn compare_group(scene: &Value, items: &[Value], errors: &mut Vec<String>) {
    let mut html = HTML.split_once("<body>").unwrap().0.to_owned() + "<body>";
    for item in items {
        let text = |name: &str| item[name].as_str().unwrap();
        let table = |name: &str, key: &str| scene[name][text(key)].as_str().unwrap();
        html += &format!(
            r#"<div style="{};width:240px"><{tag} class="card" style="display:{};{}">{}</{tag}>{}</div>"#,
            table("layouts", "layout"),
            text("display"),
            table("sizes", "size"),
            table("contents", "content"),
            if matches!(text("layout"), "baseline" | "last") {
                PEER
            } else {
                ""
            },
            tag = text("tag"),
        );
    }
    let (doc, root, styles, mut input) = prepared_html(&(html + APP), 5000.);
    for run in input.inline_run_styles.values_mut() {
        run.font_family = "Ahem".into();
    }
    let viewport = styles.viewport;
    let cards: Vec<HostNodeHandle> = styles
        .elements
        .iter()
        .map(|style| input.node_handles[&style.node_id])
        .filter(|handle| {
            matches!(doc.node(*handle).unwrap().kind(), HostNodeKind::Element(e)
            if e.attributes().iter().any(|(name, value)| {
                name.local_name() == "class" && value.to_string_lossy() == "card"
            }))
        })
        .collect();
    assert_eq!(cards.len(), items.len());
    let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &doc,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap_or_else(|error| panic!("{} {error:?}", items[0]))
    .layout;
    for (item, card) in items.iter().zip(cards) {
        let spinon_core::HostParent::Node(parent) = doc.parent(card).unwrap() else {
            unreachable!()
        };
        let (frame, outer) = (out.frames[&card.id()], out.frames[&parent.id()]);
        let actual = [
            frame.x - outer.x,
            frame.y - outer.y,
            frame.width,
            frame.height,
        ];
        let (boxes, baselines) = collect(&doc, &out, card);
        let expected_boxes: Vec<[f32; 4]> = serde_json::from_value(item["boxes"].clone()).unwrap();
        let height = item["outer"].as_f64().unwrap() as f32;
        if !near(&actual, &numbers(&item["box"]))
            || !near(&[outer.height], &[height])
            || boxes.len() != expected_boxes.len()
            || boxes.iter().zip(&expected_boxes).any(|(a, b)| !near(a, b))
            || !near(&baselines, &numbers(&item["baselines"]))
        {
            errors.push(format!(
                "{} {} {} {} {}: {actual:?} {boxes:?} {baselines:?} {}",
                item["tag"],
                item["display"],
                item["content"],
                item["size"],
                item["layout"],
                outer.height
            ));
        }
    }
}

#[test]
fn button_content_alignment_matches_boxes_and_baselines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    assert_eq!(cases.len(), 1150);
    let mut errors = Vec::new();
    for items in cases.chunks(30) {
        compare_group(&scene, items, &mut errors);
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
}
