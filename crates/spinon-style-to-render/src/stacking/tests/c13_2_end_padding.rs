use super::{
    SystemReserve, build_runtime_render_snapshot_with_reserve,
    overflow_runtime_inputs_with_viewport,
};
use serde_json::Value;

const OBSERVATIONS: &str =
    include_str!("../../../../../tests/fixtures/css/references/c13-2-block-end-padding.json");

fn measure(owner: &str, child: &str, grandchild: Option<&str>) -> [f32; 6] {
    let parent = format!(
        "display:block;box-sizing:border-box;position:relative;width:260px;height:148px;overflow:auto;border:2px solid #333;padding:6px;{owner}"
    );
    let child = format!("display:block;box-sizing:border-box;{child}");
    let styles = [
        parent.as_str(),
        child.as_str(),
        grandchild.unwrap_or_default(),
    ];
    let n = if grandchild.is_some() { 3 } else { 2 };
    let (input, nodes) = overflow_runtime_inputs_with_viewport(
        &styles[..n],
        &[None, Some(0), Some(1)][..n],
        360.,
        260.,
    );
    let mut scene = build_runtime_render_snapshot_with_reserve(
        &input.document,
        input.root,
        &input.output,
        input.current,
        &mut SystemReserve,
    )
    .unwrap();
    let mut result = [0.; 6];
    let mut requested = (0., 0.);
    for request in [352., 5000., 0.] {
        scene = scene
            .with_scroll_offsets(
                scene.key().scroll_state_revision(),
                &[(nodes[0], request, request)],
            )
            .unwrap();
        let scroll = scene
            .scroll_containers()
            .iter()
            .find(|v| v.owner() == nodes[0])
            .unwrap();
        let port = scroll.scrollport_css_px();
        if request == 5000. {
            result = [
                port.width(),
                port.height(),
                scroll.scrollable_width_css_px(),
                scroll.scrollable_height_css_px(),
                scroll.offset_x_css_px(),
                scroll.offset_y_css_px(),
            ];
        } else if request == 0. {
            assert_eq!(
                (scroll.offset_x_css_px(), scroll.offset_y_css_px()),
                (0., 0.)
            );
        } else {
            requested = (scroll.offset_x_css_px(), scroll.offset_y_css_px());
        }
    }
    assert_eq!(requested, (result[4].min(352.), result[5].min(352.)));
    result
}

fn expected(values: &Value, first: usize) -> [f32; 6] {
    assert_eq!(values.as_array().unwrap().len(), first + 6);
    std::array::from_fn(|i| values[first + i].as_f64().unwrap() as f32)
}

#[test]
fn block_scroll_range_matches_chrome_with_direct_children() {
    let data: Value = serde_json::from_str(OBSERVATIONS).unwrap();
    assert_eq!(data["viewport"], serde_json::json!([360, 260, 1]));
    assert!(data["browser"].as_str().unwrap().contains("Chrome/159."));
    assert_eq!(
        expected(&data["inner"], 0),
        [256., 144., 612., 498., 356., 354.]
    );
    let cases = data["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 16);
    for case in cases {
        let child = case[0].as_str().unwrap();
        assert_eq!(measure("", child, None), expected(case, 1), "{child}");
    }
}

#[test]
fn direct_padding_does_not_extend_overflow_of_a_grandchild() {
    let data: Value = serde_json::from_str(OBSERVATIONS).unwrap();
    for (name, child) in [
        ("nested", "width:10px;height:10px"),
        ("clip", "width:10px;height:10px;overflow:clip"),
    ] {
        assert_eq!(
            measure("", child, Some("display:block;width:600px;height:360px")),
            expected(&data[name], 0),
            "{name}"
        );
    }
    assert_eq!(
        measure(
            "padding-right:15px;padding-bottom:13px",
            "width:600px;height:360px",
            None
        ),
        expected(&data["asymmetric"], 0)
    );
    assert_eq!(
        measure(
            "width:328px;height:228px;padding:8px",
            "width:540px;height:560px",
            None
        ),
        expected(&data["outer"], 0)
    );
}

#[test]
fn a_moving_parent_does_not_count_its_own_offset_as_overflow() {
    let expected = [256., 144., 612., 372., 356., 228.];
    for owner in [
        "display:flow-root",
        "left:17px;top:23px",
        "left:-17px;top:-23px",
    ] {
        assert_eq!(
            measure(owner, "width:600px;height:360px", None),
            expected,
            "{owner}"
        );
    }
}
