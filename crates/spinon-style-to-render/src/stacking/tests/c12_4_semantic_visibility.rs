use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{
    HTML, runtime_inputs_in_viewport, runtime_inputs_with_elements, viewport, visibility_error,
};
use serde_json::{Value, json};
use spinon_style::{CssOrigin, CssViewport, StylesheetSource};

const ELEMENTS: [&str; 7] = [
    "main", "section", "header", "article", "nav", "aside", "footer",
];
const FIXTURE: &str =
    include_str!("../../../../../tests/fixtures/css/c12/semantic-visibility.json");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-4-semantic-visibility.json");

#[test]
fn semantic_boxes_follow_chrome_geometry_paint_and_hit_targets() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let chrome: Value = serde_json::from_str(REFERENCE).unwrap();
    let boxes = fixture["nodes"].as_array().unwrap();
    let mut parents = vec![None, Some(0)];
    let mut names = vec!["div", "div"];
    for (index, item) in boxes.iter().enumerate() {
        let name = item["tag"].as_str().unwrap();
        assert_eq!(name, ELEMENTS[index]);
        assert_eq!(item["id"], name);
        names.push(name);
        parents.push(Some(match item["parentId"].as_str() {
            None => 1,
            Some(id) => names.iter().position(|&tag| tag == id).unwrap(),
        }));
    }
    for (state, expected, order) in [
        ("hidden", &chrome, vec![0, 1, 5, 8]),
        (
            "visible",
            &chrome["controls"]["visible"],
            vec![0, 1, 2, 3, 5, 6, 4, 7, 8],
        ),
        ("none", &chrome["controls"]["none"], vec![0, 1]),
    ] {
        let mut styles = vec![
            "display:block;position:relative;box-sizing:border-box;width:320px;height:240px;background-color:#112233",
            "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
        ];
        styles.extend(boxes.iter().map(|item| item["style"].as_str().unwrap()));
        let updated = styles[2].replace("visibility:hidden", "visibility:visible");
        let suppressed = updated.replace("display:block", "display:none");
        styles[2] = match state {
            "visible" => &updated,
            "none" => &suppressed,
            _ => styles[2],
        };
        let (input, nodes) = runtime_inputs_in_viewport(
            &styles,
            &parents,
            &names,
            &[HTML; 9],
            &[],
            CssViewport {
                width_css_px: 320.,
                height_css_px: 240.,
                ..viewport()
            },
        );
        let scene = render(&input).unwrap();
        let drawn: Vec<_> = scene.boxes().iter().map(|b| b.node_id()).collect();
        assert_eq!(
            drawn,
            order.iter().map(|&i| nodes[i]).collect::<Vec<_>>(),
            "{state}"
        );
        assert_eq!(scene.paint_commands().len(), order.len());
        for (i, id) in nodes.iter().enumerate().skip(2) {
            let r = input.output.layout.frames[id];
            let observed = &expected["nodes"][i - 2];
            assert_eq!(observed[0], names[i]);
            for (k, v) in [r.x, r.y, r.width, r.height].into_iter().enumerate() {
                assert_eq!(
                    v as f64,
                    observed[1][k].as_f64().unwrap(),
                    "{state} {}",
                    names[i]
                );
            }
            assert_eq!(observed[3], json!(usize::from(state != "none")));
        }
        for (i, point) in chrome["points"].as_array().unwrap().iter().enumerate() {
            let x = point[0].as_f64().unwrap() as f32;
            let y = point[1].as_f64().unwrap() as f32;
            let target = expected["hits"][i][0]
                .as_str()
                .map_or(if i == 4 { 0 } else { 1 }, |name| {
                    names.iter().position(|&tag| tag == name).unwrap()
                });
            assert_eq!(
                scene.hit_test_css_point(x, y).unwrap().node_id(),
                nodes[target],
                "{state} {point}"
            );
        }
    }
}

#[test]
fn structural_roots_and_children_keep_their_flex_slots() {
    for name in ELEMENTS {
        let (input, nodes) = runtime_inputs_with_elements(
            &[
                "display:flex;width:120px;height:70px;--state:hidden",
                "display:block;order:1;width:50px;height:30px",
                "display:block;order:2;width:40px;height:35px;visibility:visible",
            ],
            &[None, Some(0), Some(0)],
            &[name, name, name],
            &[HTML; 3],
            &[StylesheetSource {
                origin: CssOrigin::Author,
                base_url: "https://spinon.invalid/semantic.css".to_owned(),
                id: "semantic".to_owned(),
                css: format!("{name}#c124-node-0 {{ visibility:var(--state); }}"),
            }],
        );
        let scene = render(&input).unwrap();
        assert_eq!(scene.boxes().len(), 1, "{name}");
        assert_eq!(scene.root_frame_css_px().unwrap().width(), 120.);
        assert!(scene.hit_test_css_point(25., 15.).is_none());
        assert_eq!(
            scene.hit_test_css_point(55., 15.).unwrap().node_id(),
            nodes[2]
        );
        assert_eq!(input.output.layout.frames[&nodes[1]].width, 50.);
        assert_eq!(input.output.layout.frames[&nodes[2]].x, 50.);
    }
}

#[test]
fn structural_names_do_not_expand_namespace_or_prefix_admission() {
    for (name, namespace) in ELEMENTS.map(|name| (name, "urn:other")).into_iter().chain([
        ("MAIN", HTML),
        ("main-panel", HTML),
        ("sections", HTML),
        ("h1", HTML),
        ("address", HTML),
    ]) {
        let (input, _) = runtime_inputs_with_elements(
            &[
                "display:block;width:120px;height:60px",
                "display:block;width:25px;height:20px;visibility:hidden",
            ],
            &[None, Some(0)],
            &["div", name],
            &[HTML, namespace],
            &[StylesheetSource {
                origin: CssOrigin::Author,
                base_url: "https://spinon.invalid/semantic.css".to_owned(),
                id: "namespace".to_owned(),
                css: "* {display:block;visibility:hidden}".to_owned(),
            }],
        );
        visibility_error(render(&input).unwrap_err());
    }
}
