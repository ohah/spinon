use super::{prepared_html, render, scene_with_height};
use serde_json::Value;
use sha2::{Digest, Sha256};
use spinon_core::HostNodeKind;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-ratio.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-ratio.json"
));

const LIMITED_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-ratio-limits.html"
));
const LIMITED_REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-ratio-limits.json"
));

#[test]
fn image_ratio_default_html_presents_decoded_pixels() {
    let result = render(HTML);
    assert_eq!(
        result.state,
        crate::RuntimeLayoutState::Ready,
        "{:?}",
        result.error
    );
    let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
    assert_eq!(scene.images().len(), 20);
}

#[test]
fn image_ratio_matches_chrome_before_and_after_overriding_auto() {
    compare_scene(
        HTML,
        REFERENCE,
        "aspect-ratio:auto 2 / 1",
        "aspect-ratio:1 / 1",
    );
}

#[test]
fn image_ratio_limits_follow_changes_in_height() {
    compare_scene(
        LIMITED_HTML,
        LIMITED_REFERENCE,
        "width:72px;aspect-ratio:2;max-height:36px",
        "width:72px;aspect-ratio:2;min-height:60px",
    );
}

const PERCENT_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/image-percent-limits.html"
));

#[test]
fn image_percent_limits_move_both_axes() {
    compare_scene(
        PERCENT_HTML,
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-percent-limits.json"
        )),
        "width:144px;aspect-ratio:2;max-width:30%",
        "width:144px;aspect-ratio:2;max-width:50%",
    );
}

#[test]
fn image_percent_limits_in_block_grid_and_flex() {
    compare_sizes(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-percent-limits-cases.json"
        )),
        1512,
    );
}

#[path = "image_ratio/math.rs"]
mod math;

fn compare_scene(initial: &str, reference: &str, from: &str, to: &str) {
    let expected: Value = serde_json::from_str(reference).unwrap();
    assert_eq!(
        expected["inputSha256"],
        Sha256::digest(initial.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let changed = initial.replacen(from, to, 1);
    for (html, key) in [
        (initial, "initial"),
        (changed.as_str(), "changed"),
        (initial, "initial"),
    ] {
        let (doc, root, styles, prepared) = prepared_html(html, 780.);
        let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles.clone(),
            styles.viewport,
            prepared.resources().unwrap(),
        )
        .unwrap();
        let scene = scene_with_height(html, 780.);
        let nodes = styles.elements.iter().filter(|style| {
            let Some(handle) = prepared.node_handles.get(&style.node_id) else {
                return false;
            };
            matches!(doc.node(*handle).unwrap().kind(), HostNodeKind::Element(el) if matches!(el.local_name(), "img" | "div"))
        }).collect::<Vec<_>>();
        let frames = expected[key].as_array().unwrap();
        assert_eq!(nodes.len(), 29);
        assert_eq!(frames.len(), nodes.len());
        let mut count = 0;
        for (i, (style, item)) in nodes.iter().zip(frames).enumerate() {
            let [x, y, width, height]: [f32; 4] =
                serde_json::from_value(item["box"].clone()).unwrap();
            let layout = output.layout.frames[&style.node_id];
            assert_eq!(
                [layout.x, layout.y, layout.width, layout.height],
                [x, y, width, height],
                "{key} 위치 {i}"
            );
            if let Some(ratio) = item["ratio"].as_str() {
                count += 1;
                let im = scene
                    .images()
                    .iter()
                    .find(|im| im.node_id() == style.node_id)
                    .unwrap();
                assert_eq!(style.properties["aspect-ratio"], ratio, "{key} 비율 {i}");
                assert_eq!((im.width(), im.height()), (24, 16));
                assert!(im.source().matches(scene.key()));
                let frame = scene
                    .boxes()
                    .iter()
                    .find(|b| b.node_id() == style.node_id)
                    .unwrap()
                    .frame_css_px();
                assert_eq!(
                    [frame.x(), frame.y(), frame.width(), frame.height()],
                    [x, y, width, height],
                    "{key} 그림 {i}"
                );
                assert_eq!(
                    scene
                        .hit_test_css_point(x + width - 1., y + height - 1.)
                        .unwrap()
                        .node_id(),
                    style.node_id
                );
                if i == 18 {
                    let object = im.object_rect_css_px(frame).unwrap();
                    assert_eq!(
                        [object.x(), object.y(), object.width(), object.height()],
                        [x, y + 12., 72., 48.]
                    );
                }
            }
        }
        assert_eq!(count, 20);
    }
}

const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/image-ratio-cases.json"
));

#[test]
fn image_ratio_edges_in_three_formatting_contexts() {
    compare_sizes(CASES, 288);
}

#[test]
fn image_ratio_limits_in_block_grid_and_flex() {
    compare_sizes(
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/image-ratio-limits-cases.json"
        )),
        1200,
    );
}

fn compare_sizes(json: &str, count: usize) {
    let cases: Vec<Value> = serde_json::from_str(json).unwrap();
    assert_eq!(cases.len(), count);
    let png = HTML
        .split_once("src=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let head = HTML.split_once("<body>").unwrap().0;
    let mut errors = Vec::new();
    for (i, item) in cases.iter().enumerate() {
        let layout = item["layout"].as_str().unwrap();
        let size = item["size"].as_str().unwrap();
        let ratio = item["ratio"].as_str().unwrap();
        let grid = if layout == "grid" {
            "grid-template-columns:120px;grid-template-rows:96px;"
        } else {
            ""
        };
        let settings = match layout {
            "block" | "grid" => format!("display:{layout}"),
            _ => format!(
                "display:flex;align-items:flex-start;flex-direction:{}",
                if layout == "flex" { "row" } else { layout }
            ),
        };
        let container = format!("{settings};width:120px;height:96px;{grid}");
        let html = format!(
            r#"{head}<body><div class="row"><div style="{container}"><img src="{png}" style="{size};aspect-ratio:{ratio}"></div></div><main id="app">Spinon</main></body></html>"#
        );
        let (doc, root, styles, prepared) = prepared_html(&html, 780.);
        let result = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles.clone(),
            styles.viewport,
            prepared.resources().unwrap(),
        );
        let img = styles.elements.iter().find(|s| {
            let Some(handle) = prepared.node_handles.get(&s.node_id) else {
                return false;
            };
            matches!(doc.node(*handle).unwrap().kind(), HostNodeKind::Element(el) if el.local_name() == "img")
        }).unwrap();
        let expected: [f32; 2] = serde_json::from_value(item["box"].clone()).unwrap();
        let key = format!("{i} {layout} {size} {ratio}");
        let output = match result {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{key} {e:?}"));
                continue;
            }
        };
        let frame = output.layout.frames[&img.node_id];
        let actual = [frame.width, frame.height];
        if !actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 1. / 64.)
            || img.properties["aspect-ratio"] != item["computed"]
        {
            errors.push(format!(
                "{key} {:?} {:?} -> {actual:?} {:?}",
                expected, item["computed"], img.properties["aspect-ratio"]
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn image_ratio_limits_require_complete_image_metadata() {
    verify_missing_or_pending(&PERCENT_HTML.replace(
        "width:144px;aspect-ratio:2;max-width:30%",
        "width:72px;height:32px;aspect-ratio:2;max-width:30%",
    ));
    let html = LIMITED_HTML.replace(
        "width:72px;aspect-ratio:2;max-height:36px",
        "width:72px;height:32px;aspect-ratio:2;min-height:36px",
    );
    verify_missing_or_pending(&html);
}

fn verify_missing_or_pending(html: &str) {
    let (doc, root, styles, prepared) = prepared_html(html, 780.);
    let mut resources = prepared.resources().unwrap();
    let sizes = resources.intrinsic_sizes.take().unwrap();
    let viewport = styles.viewport;
    let first = *sizes.sizes().keys().next().unwrap();
    for pending in [false, true] {
        let entries = sizes.sizes().iter().filter_map(|(&node, &size)| {
            if node != first {
                Some((node, size))
            } else if pending {
                Some((node, spinon_layout::LayoutIntrinsicSize::new(0., 0.)))
            } else {
                None
            }
        });
        let mut resources = prepared.resources().unwrap();
        resources.intrinsic_sizes = Some(
            spinon_layout::LayoutIntrinsicSizeSnapshot::new(
                sizes.source(),
                sizes.revision(),
                entries,
            )
            .unwrap(),
        );
        let error = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles.clone(),
            viewport,
            resources,
        )
        .unwrap_err();
        let spinon_style_to_layout::StyleLayoutError::Layout(error) = error else {
            panic!("이미지 크기 오류가 필요합니다 {error:?}");
        };
        if pending {
            assert!(
                matches!(error, spinon_layout::LayoutError::UnsupportedIntrinsicSizing { node, .. } if node == first)
            );
        } else {
            assert!(
                matches!(error, spinon_layout::LayoutError::MissingIntrinsicSize(node) if node == first)
            );
        }
    }
}

#[test]
fn image_ratio_keeps_constraints_and_resource_errors() {
    let head = HTML.split_once("<body>").unwrap().0;
    for (tag, src, rule, error) in [
        ("div", "", "", "unsupported_computed_value"),
        (
            "div",
            "",
            "max-height:calc(50% + 1px)",
            "unsupported_computed_value",
        ),
        (
            "div",
            "",
            "min-width:calc(30% + 1px)",
            "unsupported_computed_value",
        ),
        ("img", "x", "", "unsupported_root_html_image_source"),
        (
            "img",
            "data:image/png;base64,AAAA",
            "",
            "invalid_root_html_png",
        ),
    ] {
        let close = if tag == "div" { "</div>" } else { "" };
        let html = format!(
            r#"{head}<body><div class="row"><{tag} src="{src}" style="width:64px;aspect-ratio:2;{rule}">{close}</div><main id="app">Spinon</main></body></html>"#
        );
        let result = render(&html);
        assert!(result.completed.is_none(), "{tag} {rule}");
        let failure = result.error.unwrap();
        assert_eq!(failure.code, error, "{tag} {rule} {failure:?}");
    }
}

#[test]
fn image_percent_limits_use_parent_content_or_grid_area() {
    const PARENTS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/css/references/image-percent-limits-parents.json"
    ));
    compare_parents(PERCENT_HTML, PARENTS, 16);
}

fn compare_parents(input: &str, parents: &str, count: usize) {
    let cases: Vec<Value> = serde_json::from_str(parents).unwrap();
    assert_eq!(cases.len(), count);
    let head = input.split_once("<body>").unwrap().0;
    let png = input
        .split_once("src=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let mut errors = Vec::new();
    for (i, item) in cases.iter().enumerate() {
        let parent = item["parent"].as_str().unwrap();
        let size = item["style"].as_str().unwrap();
        let html = format!(
            r#"{head}<body><div class="row"><div style="{parent}"><img src="{png}" style="{size};aspect-ratio:2"></div></div><main id="app">Spinon</main></body></html>"#
        );
        let (doc, root, styles, prepared) = prepared_html(&html, 780.);
        let result = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles.clone(),
            styles.viewport,
            prepared.resources().unwrap(),
        );
        let frames = match result {
            Ok(result) => result.layout.frames,
            Err(e) => {
                errors.push(format!("{i} {e:?}"));
                continue;
            }
        };
        let boxes: Vec<_> = styles
            .elements
            .iter()
            .filter_map(|style| {
                let node = doc.node(*prepared.node_handles.get(&style.node_id)?)?;
                match node.kind() {
                    HostNodeKind::Element(el) if matches!(el.local_name(), "div" | "img") => {
                        Some(frames[&style.node_id])
                    }
                    _ => None,
                }
            })
            .collect();
        assert_eq!(boxes.len(), 3);
        let (area, image) = (boxes[1], boxes[2]);
        let actual = [
            image.x - area.x,
            image.y - area.y,
            image.width,
            image.height,
            area.width,
            area.height,
        ];
        let expected = item["box"]
            .as_array()
            .unwrap()
            .iter()
            .chain(item["outer"].as_array().unwrap())
            .map(|v| v.as_f64().unwrap() as f32)
            .collect::<Vec<_>>();
        if actual.as_slice() != expected.as_slice() {
            errors.push(format!("{i} {expected:?} -> {actual:?}"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
