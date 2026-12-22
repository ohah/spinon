use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{HTML, runtime_inputs_in_viewport, viewport};
use serde_json::Value;
use spinon_style::CssViewport;

/// Android와 iOS 앱이 화면에 그리는 장면을 같은 Chrome 기준과 먼저 대조한다.
#[test]
fn mobile_flex_order_scene_matches_chrome_geometry_and_top_boxes() {
    assert_scene(
        include_str!("../../../../../tests/fixtures/css/c12/flex-order-surface.json"),
        include_str!("../../../../../tests/fixtures/css/references/c12-4-flex-order-surface.json"),
    );
}

#[test]
fn mobile_flex_line_scene_matches_chrome_geometry_and_top_boxes() {
    assert_scene(
        include_str!("../../../../../tests/fixtures/css/c12/flex-line-surface.json"),
        include_str!("../../../../../tests/fixtures/css/references/c12-4-flex-line-surface.json"),
    );
}

fn assert_scene(fixture: &str, reference: &str) {
    let fixture: Value = serde_json::from_str(fixture).unwrap();
    let chrome: Value = serde_json::from_str(reference).unwrap();
    let boxes = fixture["nodes"].as_array().unwrap();
    let mut styles = vec![
        "display:block;position:relative;box-sizing:border-box;width:320px;height:240px;background-color:#112233",
        "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
    ];
    let mut names = vec!["", ""];
    let mut parents = vec![None, Some(0)];
    for item in boxes {
        styles.push(item["style"].as_str().unwrap());
        parents.push(Some(
            item["parentId"]
                .as_str()
                .map_or(1, |id| names.iter().position(|&name| name == id).unwrap()),
        ));
        names.push(item["id"].as_str().unwrap());
    }
    let (input, nodes) = runtime_inputs_in_viewport(
        &styles,
        &parents,
        &vec!["div"; styles.len()],
        &vec![HTML; styles.len()],
        &[],
        CssViewport {
            width_css_px: 320.,
            height_css_px: 240.,
            ..viewport()
        },
    );
    for (observed, id) in chrome["nodes"].as_array().unwrap().iter().zip(&nodes[2..]) {
        let frame = input.output.layout.frames[id];
        for (index, value) in [frame.x, frame.y, frame.width, frame.height]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                f64::from(value),
                observed[1][index].as_f64().unwrap(),
                "{observed}"
            );
        }
    }
    let scene = render(&input).unwrap();
    let drawn: Vec<_> = scene
        .boxes()
        .iter()
        .map(|b| nodes.iter().position(|id| *id == b.node_id()).unwrap())
        .collect();
    let mut mismatches = Vec::new();
    for (sample, hits) in chrome["samples"]
        .as_array()
        .unwrap()
        .iter()
        .zip(chrome["hits"].as_array().unwrap())
    {
        let expected: Vec<_> = hits
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect();
        let painted: Vec<_> = drawn
            .iter()
            .rev()
            .map(|&index| names[index])
            .filter(|name| expected.contains(name))
            .collect();
        let point = |key: &str| sample[key].as_f64().unwrap() as f32;
        let hit = scene
            .hit_test_css_point(point("xPixel"), point("yPixel"))
            .unwrap()
            .node_id();
        let target = names[nodes.iter().position(|id| *id == hit).unwrap()];
        if painted != expected || target != expected[0] {
            mismatches.push(format!("{painted:?} hit={target}"));
        }
    }
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}
