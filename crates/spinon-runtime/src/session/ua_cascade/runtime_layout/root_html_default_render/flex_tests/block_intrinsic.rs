use serde_json::Value;
use spinon_core::{HostNodeHandle, HostNodeKind, NodeId, StyleRevision};
use spinon_layout::LayoutOutput;
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};

use super::prepared_html;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/block-intrinsic-size.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/block-intrinsic-size.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/block-intrinsic-size-cases.json"
));
const APP: &str = r#"<main id="app">Spinon 루트 HTML</main></body></html>"#;

fn near(actual: &[f32], expected: &[f32]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 0.1)
}

fn is_element(doc: &spinon_core::HostDocumentSnapshot, handle: HostNodeHandle, name: &str) -> bool {
    matches!(doc.node(handle).unwrap().kind(), HostNodeKind::Element(e) if e.local_name() == name)
}

#[test]
fn block_intrinsic_size_moves_siblings_and_hit_targets() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    for state in ["initial", "changed", "initial"] {
        let html = if state == "changed" {
            assert_eq!(HTML.matches("style=\"width:min-content\"").count(), 1);
            HTML.replace("style=\"width:min-content\"", "style=\"width:max-content\"")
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
        let reference: Vec<[f32; 4]> = serde_json::from_value(scene[state].clone()).unwrap();
        let boxes = super::document_boxes(&rendered);
        let boxes: Vec<_> = boxes
            .iter()
            .filter(|b| {
                let handle = input.node_handles[&b.node_id()];
                ["div", "button", "img"]
                    .iter()
                    .any(|name| is_element(&doc, handle, name))
            })
            .collect();
        assert_eq!(boxes.len(), reference.len(), "{state}");
        for (index, (b, expected)) in boxes.iter().zip(&reference).enumerate() {
            let r = b.frame_css_px();
            let actual = [r.x(), r.y(), r.width(), r.height()];
            assert!(
                near(&actual, expected),
                "{state} {index} {expected:?} -> {actual:?}"
            );
        }
        // 첫 카드의 오른쪽 아래 모서리, 옆 표식과 마지막 막대에서 입력 대상을 확인한다.
        for index in [1, 4, reference.len() - 1] {
            let [x, y, width, height] = reference[index];
            let hit = rendered
                .hit_test_css_point(x + width - 1., y + height - 1.)
                .unwrap();
            assert_eq!(hit.node_id(), boxes[index].node_id(), "{state} {index}");
        }
    }
}

/// 카드 안의 상자와 문단의 줄 너비를 문서 순서대로 모은다.
fn collect(
    doc: &spinon_core::HostDocumentSnapshot,
    out: &LayoutOutput,
    owner: HostNodeHandle,
    boxes: &mut Vec<[f32; 4]>,
    lines: &mut Vec<f32>,
) {
    let mut blocks = doc.children(owner).unwrap().filter(|child| {
        matches!(doc.node(*child).unwrap().kind(), HostNodeKind::Element(_))
            && !is_element(doc, *child, "span")
            && out.frames.contains_key(&child.id())
    });
    let mut visit = |child: HostNodeHandle, lines: &mut Vec<f32>| {
        let f = out.frames[&child.id()];
        if f.width > 0. || f.height > 0. {
            boxes.push([f.x, f.y, f.width, f.height]);
        }
        collect(doc, out, child, boxes, lines);
    };
    if let Some(text) = out.text_layouts.get(&owner.id()) {
        lines.extend(text.layout.lines.iter().map(|line| line.advance));
    }
    if let Some(segments) = out.text_flow_layouts.get(&owner.id()) {
        // 글자와 블록이 섞이면 익명 문단의 항목 번호 사이에 블록이 놓인다.
        let mut next = 0;
        for segment in segments {
            for _ in next..segment.item_index {
                visit(blocks.next().unwrap(), lines);
            }
            lines.extend(segment.snapshot.layout.lines.iter().map(|l| l.advance));
            next = segment.item_index + 1;
        }
    }
    for child in blocks {
        visit(child, lines);
    }
}

fn compare_group(scene: &Value, items: &[Value], errors: &mut Vec<String>) {
    let mut html = HTML.split_once("<body>").unwrap().0.to_owned() + "<body>";
    for item in items {
        let text = |name: &str| item[name].as_str().unwrap();
        html += &format!(
            r#"<div style="{};width:{}px"><{tag} class="card" style="width:{};height:{}">{}</{tag}></div>"#,
            scene["layouts"][text("layout")].as_str().unwrap(),
            item["parent"],
            text("width"),
            text("height"),
            scene["contents"][text("content")].as_str().unwrap(),
            tag = text("tag"),
        );
    }
    let (doc, root, styles, mut input) = prepared_html(&(html + APP), 5000.);
    for run in input.inline_run_styles.values_mut() {
        run.font_family = "Ahem".into();
    }
    let viewport = styles.viewport;
    let cards: Vec<NodeId> = styles
        .elements
        .iter()
        .map(|style| style.node_id)
        .filter(|id| {
            matches!(doc.node(input.node_handles[id]).unwrap().kind(), HostNodeKind::Element(e)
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
    for (item, id) in items.iter().zip(cards) {
        let card = input.node_handles[&id];
        let spinon_core::HostParent::Node(parent) = doc.parent(card).unwrap() else {
            unreachable!()
        };
        let (frame, outer) = (out.frames[&id], out.frames[&parent.id()]);
        let (mut boxes, mut lines) = (Vec::new(), Vec::new());
        collect(&doc, &out, card, &mut boxes, &mut lines);
        for b in &mut boxes {
            b[0] -= frame.x;
            b[1] -= frame.y;
        }
        let actual = [
            frame.x - outer.x,
            frame.y - outer.y,
            frame.width,
            frame.height,
        ];
        let expected: [f32; 4] = serde_json::from_value(item["box"].clone()).unwrap();
        let expected_boxes: Vec<[f32; 4]> = serde_json::from_value(item["boxes"].clone()).unwrap();
        let expected_lines: Vec<[f32; 2]> = serde_json::from_value(item["lines"].clone()).unwrap();
        let expected_lines: Vec<f32> = expected_lines.iter().map(|line| line[1]).collect();
        let height = item["outer"].as_f64().unwrap() as f32;
        if !near(&actual, &expected)
            || !near(&[outer.height], &[height])
            || boxes.len() != expected_boxes.len()
            || boxes.iter().zip(&expected_boxes).any(|(a, b)| !near(a, b))
            || !near(&lines, &expected_lines)
        {
            errors.push(format!(
                "{} {} {} {} {} {}: {actual:?} {boxes:?} {lines:?} {}",
                item["content"],
                item["tag"],
                item["layout"],
                item["width"],
                item["height"],
                item["parent"],
                outer.height
            ));
        }
    }
}

#[test]
fn block_intrinsic_size_matches_nested_boxes_and_lines() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    assert_eq!(cases.len(), 1980);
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

#[test]
fn block_intrinsic_size_rejects_unmeasured_content() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    let prefix = HTML.split_once("<body>").unwrap().0;
    let image = scene["contents"]["image"].as_str().unwrap();
    let image = &image[..image.find("<div>").unwrap()];
    let percent_image = image.replace("display:block;", "max-width:100%");
    assert_ne!(image, percent_image);
    for (parent, body) in [
        (
            "block",
            format!(r#"<div style="display:flex">{percent_image}</div>"#),
        ),
        ("grid", "<div>H</div>".to_owned()),
        ("block", "<div>H</div><canvas></canvas>".to_owned()),
        ("block", "<div>H</div><input>".to_owned()),
    ] {
        let source = format!(
            r#"{prefix}<body><div style="display:{parent}"><div class="card max">{body}</div></div>{APP}"#
        );
        let snapshot = super::render(&source);
        assert!(snapshot.completed.is_none(), "{parent} {body}");
        assert!(snapshot.error.is_some(), "{parent} {body}");
    }
}
