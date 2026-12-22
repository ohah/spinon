use serde_json::Value;
use spinon_core::{HostNodeKind, StyleRevision};
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};

use super::prepared_html;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/text-intrinsic-width.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-intrinsic-width.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/text-intrinsic-width-cases.json"
));

#[test]
fn text_intrinsic_width_moves_siblings_and_hit_targets() {
    compare_scene(HTML, SCENE, "width:min-content", "width:max-content");
}

pub(super) fn compare_scene(html: &str, scene: &str, before: &str, after: &str) {
    let scene: Value = serde_json::from_str(scene).unwrap();
    for state in ["initial", "changed", "initial"] {
        let html = if state == "initial" {
            html.to_owned()
        } else {
            let from = format!("style=\"{before}\"");
            assert_eq!(html.matches(&from).count(), 1);
            html.replace(&from, &format!("style=\"{after}\""))
        };
        let (doc, root, styles, mut input) = prepared_html(&html, 780.);
        for p in input.paragraph_styles.values_mut() {
            if p.font_family == "Ahem" {
                p.font_family = "Ahem, \"Noto Sans KR\"".into();
            }
        }
        for run in input.inline_run_styles.values_mut() {
            run.font_family = "Ahem, \"Noto Sans KR\"".into();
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
        let boxes = super::document_boxes(&rendered);
        let boxes = boxes.iter().filter(|b| {
            let node = doc.node(input.node_handles[&b.node_id()]).unwrap();
            matches!(node.kind(), HostNodeKind::Element(e) if matches!(e.local_name(),"div"|"button"))
        }).collect::<Vec<_>>();
        let reference = scene[state].as_array().unwrap();
        assert_eq!(boxes.len(), 26);
        assert_eq!(reference.len(), boxes.len());
        for (i, (b, sample)) in boxes.iter().zip(reference).enumerate() {
            let r = b.frame_css_px();
            let expected: [f32; 4] = serde_json::from_value(sample["box"].clone()).unwrap();
            let actual = [r.x(), r.y(), r.width(), r.height()];
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| (a - b).abs() <= 0.5),
                "{state} {i} {expected:?} -> {actual:?}"
            );
            if let Some(lines) = sample["lines"].as_array() {
                let text = rendered
                    .texts()
                    .iter()
                    .find(|t| t.node_id() == b.node_id())
                    .unwrap();
                // 버튼의 글자는 상자 안에 따로 배치한 문단의 위치만큼 옮겨 그린다.
                let inset = out.layout.text_flow_layouts.get(&b.node_id());
                let inset = inset.map_or((0., 0.), |s| (s[0].frame.x, s[0].frame.y));
                assert!((text.origin_x_css_px() + inset.0 - expected[0] - 10.).abs() <= 0.5);
                assert!((text.origin_y_css_px() + inset.1 - expected[1] - 6.).abs() <= 0.5);
                let baselines = text
                    .glyphs()
                    .iter()
                    .map(|g| g.baseline_y_px())
                    .collect::<std::collections::BTreeSet<_>>();
                assert_eq!(baselines.len(), lines.len(), "{state} {i}");
                if !input.inline_run_styles.is_empty() && matches!(i, 1 | 8) {
                    let glyphs = text.glyphs();
                    let accent = spinon_render::RuntimeSrgbColor::new(
                        162. / 255.,
                        24. / 255.,
                        72. / 255.,
                        1.,
                    )
                    .unwrap();
                    let colors = text.glyph_colors().unwrap();
                    assert_eq!(colors.len(), glyphs.len());
                    assert_eq!(colors.len(), if i == 1 { 5 } else { 7 });
                    let expected = if i == 1 { 1..3 } else { 3..5 };
                    for (index, color) in colors.iter().enumerate() {
                        assert_eq!(color == &accent, expected.contains(&index));
                    }
                }
                let id = rendered
                    .hit_test_css_point(
                        expected[0] + expected[2] - 1.,
                        expected[1] + expected[3] - 1.,
                    )
                    .unwrap()
                    .node_id();
                assert_eq!(id, b.node_id(), "{state} {i}");
            }
        }
    }
}

fn example(template: &str, items: &[Value]) -> String {
    let mut html = template.split_once("<body>").unwrap().0.to_owned() + "<body>";
    for opt in items {
        let tag = opt["tag"].as_str().unwrap();
        let width = opt["width"].as_str().unwrap();
        let parent = opt["parent"].as_u64().unwrap();
        let more = opt["style"].as_str().unwrap_or_default();
        let parent_style = opt["container"].as_str().unwrap_or_default();
        let content = opt["markup"].as_str().unwrap_or("HHH HH HH");
        let (class, direction) = match opt["layout"].as_str().unwrap() {
            "block" => ("block", ""),
            "flex" => ("row", ""),
            "column" => ("row", ";flex-direction:column"),
            "stretch" => ("row", ";flex-direction:column;align-items:stretch"),
            "column-reverse" => ("row", ";flex-direction:column-reverse"),
            "row-reverse" => ("row", ";flex-direction:row-reverse"),
            _ => unreachable!(),
        };
        html.push_str(&format!(r#"<div class="{class}" style="width:{parent}px{direction};{parent_style}"><{tag} class="label" style="width:{width};{more}">{content}</{tag}></div>"#));
    }
    html + "<main id=\"app\">Spinon 루트 HTML</main></body></html>"
}

#[test]
fn text_intrinsic_width_measures_each_wrapped_line() {
    compare_lines(HTML, CASES);
}

pub(super) fn compare_lines(template: &str, reference: &str) {
    compare_line_cases(template, reference, 1536);
}

pub(super) fn compare_line_cases(template: &str, reference: &str, count: usize) {
    let cases: Vec<Value> = serde_json::from_str(reference).unwrap();
    assert_eq!(cases.len(), count);
    let mut errors = Vec::new();
    for (group, items) in cases.chunks(32).enumerate() {
        let html = example(template, items);
        let (doc, root, styles, mut input) = prepared_html(&html, 5000.);
        for run in input.inline_run_styles.values_mut() {
            run.font_family = "Ahem".into();
        }
        let viewport = styles.viewport;
        let labels = styles.elements.iter().filter_map(|s| {
            let node = doc.node(input.node_handles[&s.node_id])?;
            matches!(node.kind(), HostNodeKind::Element(e) if e.local_name()=="div" || e.local_name()=="button").then_some(s.node_id)
        }).skip(1).step_by(2).collect::<Vec<_>>();
        assert_eq!(labels.len(), items.len());
        let result = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles,
            viewport,
            input.resources().unwrap(),
        );
        let output = match result {
            Ok(v) => v.layout,
            Err(e) => {
                errors.push(format!("그룹 {group} {e:?}"));
                continue;
            }
        };
        for (index, (sample, id)) in items.iter().zip(labels).enumerate() {
            let r = output.frames[&id];
            let text = output
                .text_layouts
                .get(&id)
                .unwrap_or_else(|| &output.text_flow_layouts[&id][0].snapshot);
            let lines = &text.layout.lines;
            let actual = [r.width, r.height];
            let expected: [f32; 2] = serde_json::from_value(sample["box"].clone()).unwrap();
            let widths = lines.iter().map(|l| l.advance).collect::<Vec<_>>();
            let reference = sample["lines"].as_array().unwrap();
            if actual
                .iter()
                .zip(expected)
                .any(|(a, b)| (a - b).abs() > 0.5)
                || widths.len() != reference.len()
                || widths.iter().zip(reference).any(|(w, l)| {
                    (*w - l.as_array().unwrap().last().unwrap().as_f64().unwrap() as f32).abs()
                        > 0.5
                })
            {
                errors.push(format!(
                    "{} {expected:?} -> {actual:?} {widths:?}",
                    group * 32 + index
                ));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn text_intrinsic_width_rejects_length_arguments() {
    for (content, sizes) in [
        ("A", "width:max-content;height:fit-content(42px)"),
        ("A", "width:fit-content(42px)"),
    ] {
        let prefix = HTML.split_once("<body>").unwrap().0;
        let source = format!(
            r#"{prefix}<body><div class="block"><button class="label" style="{sizes}">{content}</button></div><main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let snapshot = super::render(&source);
        assert!(snapshot.completed.is_none(), "{content} {sizes}");
        assert!(snapshot.error.is_some(), "{content} {sizes}");
    }
}
