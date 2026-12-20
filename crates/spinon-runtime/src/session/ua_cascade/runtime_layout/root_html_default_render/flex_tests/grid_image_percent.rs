use super::{prepared_html, render_at_height};

fn render(input: &str) -> crate::RuntimeLayoutSnapshot {
    render_at_height(input, 780.)
}
use serde_json::Value;
use sha2::{Digest, Sha256};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c14/grid-image-percent.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/grid-image-percent.json"
));

fn example(content: &str) -> String {
    let start = HTML.split_once("<body>").unwrap().0;
    let png = HTML
        .split_once("src=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    format!(
        r#"{start}<body>{}<main id="app">Spinon 루트 HTML</main></body></html>"#,
        content.replace("@png", png)
    )
}

fn check(source: &str, expected: &Value, targets: &Value) -> Result<(), String> {
    let result = render(source);
    if let Some(err) = result.error {
        assert!(result.completed.is_none());
        return Err(format!("{err:?}"));
    }
    let scene = result.completed.unwrap().render_snapshot.clone().unwrap();
    let (doc, _, styles, input) = prepared_html(source, 780.);
    let viewport = styles.viewport;
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &doc,
        doc.root_children().next().unwrap(),
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let frames: Vec<[f32; 4]> = serde_json::from_value(expected.clone()).unwrap();
    let mut elements = Vec::new();
    let mut main_id = None;
    let mut hits = Vec::new();
    let mut painted = 0;
    for (&id, &handle) in &input.node_handles {
        let spinon_core::HostNodeKind::Element(element) = doc.node(handle).unwrap().kind() else {
            continue;
        };
        if element.local_name() == "main" {
            main_id = Some(id);
        }
        if !matches!(element.local_name(), "div" | "img") {
            continue;
        }
        let f = output.layout.frames[&id];
        let actual = [f.x, f.y, f.width, f.height];
        let count = elements.len();
        let wanted = frames[count];
        if !actual
            .into_iter()
            .zip(wanted)
            .all(|(a, b)| (a - b).abs() <= 1. / 64.)
        {
            return Err(format!("{} {actual:?} {wanted:?}", count));
        }
        elements.push(id);
        let [x, y, w, h] = wanted;
        if element.local_name() == "img" && w > 0. && h > 0. {
            hits.push((id, x + w / 2., y + h / 2.));
            let edges = &output.layout.used_box_edges[&id];
            let empty = w
                <= edges.border.left
                    + edges.border.right
                    + edges.padding.left
                    + edges.padding.right
                || h <= edges.border.top
                    + edges.border.bottom
                    + edges.padding.top
                    + edges.padding.bottom;
            let image = scene.images().iter().find(|img| img.node_id() == id);
            if empty {
                assert!(image.is_none());
                continue;
            }
            let image = image.ok_or_else(|| format!("그림 누락 {count} {actual:?}"))?;
            assert_eq!([image.width(), image.height()], [24, 16]);
            assert!(image.source().matches(scene.key()));
            let frame = scene
                .boxes()
                .iter()
                .find(|b| b.node_id() == id)
                .unwrap()
                .frame_css_px();
            assert_eq!(
                [frame.x(), frame.y(), frame.width(), frame.height()],
                actual
            );
            painted += 1;
        }
    }
    assert_eq!(elements.len(), frames.len());
    assert_eq!(painted, scene.images().len());
    if let Some(list) = targets.as_array() {
        assert_eq!(list.len(), hits.len());
    }
    for (j, (image, x, y)) in hits.into_iter().enumerate() {
        let id = if targets.is_null() {
            image
        } else if targets[j] == "main" {
            main_id.unwrap()
        } else {
            elements[targets[j].as_u64().unwrap() as usize]
        };
        if scene.hit_test_css_point(x, y).map(|hit| hit.node_id()) != Some(id) {
            return Err(format!("터치 {id:?} {x} {y}"));
        }
    }
    Ok(())
}

#[test]
fn grid_image_percent_initial_changed_and_restored() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(
        reference["inputSha256"],
        Sha256::digest(HTML.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let updated = HTML.replace(
        r#"class="grid"><img id="first" width="50%""#,
        r#"class="grid" style="grid-template-columns:144px 80px 64px"><img id="first" width="75%""#,
    );
    for (html, key) in [
        (HTML, "initial"),
        (updated.as_str(), "changed"),
        (HTML, "initial"),
    ] {
        check(html, &reference[key], &Value::Null).unwrap();
    }
}

#[test]
fn grid_image_percent_tracks_and_baselines() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let cases = reference["edgeCases"].as_array().unwrap();
    assert_eq!(cases.len(), 413);
    for (i, case) in cases.iter().enumerate() {
        let source = case["scene"].as_str().unwrap();
        assert!(case["hits"].is_array());
        if let Err(error) = check(&example(source), &case["frames"], &case["hits"]) {
            panic!("사례 {i} {error} {source}");
        }
    }
}

#[test]
fn grid_image_percent_invalid_input_does_not_publish_partial_frames() {
    let scene = r#"<div class="row"><div class="grid"><img width="50%" src="@png"></div></div>"#;
    for (source, code) in [
        (
            scene.replace("@png", "data:image/png;base64,AAAA"),
            "invalid_root_html_png",
        ),
        (
            scene.replace("@png", "https://spinon.invalid/missing"),
            "unsupported_root_html_image_source",
        ),
        (
            scene.replace("src=", "loading='lazy' src="),
            "unsupported_root_html_image",
        ),
        (
            scene.replace("width=", "srcset='x 2x' width="),
            "unsupported_root_html_image",
        ),
        (
            scene.replace("class=\"row\"", ""),
            "unsupported_computed_value",
        ),
        (
            scene.replace("width=\"50%\"", "style='width:3e38%'"),
            "layout_failed",
        ),
        (
            scene.replace(
                "<img width=\"50%\" src=\"@png\">",
                "<div style='width:50%;height:24px'></div>",
            ),
            "layout_failed",
        ),
    ] {
        let result = render(&example(&source));
        assert_eq!(
            result.state,
            crate::RuntimeLayoutState::Failed,
            "{source} {:?}",
            result.error
        );
        assert!(result.completed.is_none());
        assert_eq!(result.error.unwrap().code, code, "{source}");
    }
    let hidden = example(&scene.replace("width=", "style='display:none' width="));
    let result = render(&hidden);
    assert_eq!(
        result.state,
        crate::RuntimeLayoutState::Ready,
        "{:?}",
        result.error
    );
    assert!(
        result
            .completed
            .unwrap()
            .render_snapshot
            .as_ref()
            .unwrap()
            .images()
            .is_empty()
    );
}
