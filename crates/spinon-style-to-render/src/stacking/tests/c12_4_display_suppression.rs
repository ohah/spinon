use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{
    HTML, has_draw_command, runtime_inputs, runtime_inputs_in_viewport,
    runtime_inputs_with_stylesheets, viewport,
};
use crate::StyleRenderError;
use spinon_style::{CssOrigin, StylesheetSource};

const ROOT: &str = "display:block;position:relative;width:120px;height:100px";
const SUPPRESSED: &str = "display:none;visibility:hidden;width:60px;height:40px";
const RESTORED: &str = "visibility:visible;width:40px;height:30px;background-color:#00bbaa";

#[test]
fn display_gate_precedes_visibility_override_and_keeps_the_flow_consistent() {
    for display in ["none", "block", "none"] {
        let panel = format!(
            "display:{display};position:relative;width:110px;height:60px;z-index:1;visibility:hidden;background-color:#e5484d"
        );
        let (input, nodes) = runtime_inputs_in_viewport(
            &[
                "display:block;position:relative;width:320px;height:240px;background-color:#112233",
                "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
                &panel,
                "position:absolute;left:0;top:0;width:110px;height:60px;z-index:2;background-color:#2866f6",
                "position:absolute;left:0;top:0;width:110px;height:60px;z-index:1;visibility:visible;background-color:#00bbaa",
                "display:block;width:110px;height:60px;background-color:#ff8800",
            ],
            &[None, Some(0), Some(1), Some(2), Some(2), Some(1)],
            &["div"; 6],
            &[HTML; 6],
            &[],
            spinon_style::CssViewport {
                width_css_px: 320.,
                height_css_px: 240.,
                ..viewport()
            },
        );
        let snapshot = render(&input).unwrap();
        let expanded = display == "block";
        for (i, &id) in nodes.iter().enumerate().take(5).skip(2) {
            let frame = input.output.layout.frames[&id];
            assert_eq!(
                [frame.x, frame.y, frame.width, frame.height],
                if expanded {
                    [10., 10., 110., 60.]
                } else {
                    [0.; 4]
                }
            );
            assert_eq!(has_draw_command(&snapshot, id), expanded && i == 4);
        }
        assert_eq!(
            input.output.layout.frames[&nodes[5]].y,
            if expanded { 70. } else { 10. }
        );
        let order = if expanded {
            vec![0, 1, 5, 4]
        } else {
            vec![0, 1, 5]
        };
        assert_eq!(
            snapshot
                .boxes()
                .iter()
                .map(|b| b.node_id())
                .collect::<Vec<_>>(),
            order.into_iter().map(|i| nodes[i]).collect::<Vec<_>>()
        );
        for (y, target) in [
            (45., if expanded { 4 } else { 5 }),
            (95., if expanded { 5 } else { 1 }),
        ] {
            assert_eq!(
                snapshot.hit_test_css_point(75., y).unwrap().node_id(),
                nodes[target]
            );
        }
    }
}

#[test]
fn visible_fixed_and_absolute_descendants_cannot_escape_a_suppressed_flex_item() {
    for position in ["fixed", "absolute", "relative", "static"] {
        let restored = format!("position:{position};left:0;top:0;{RESTORED}");
        let (input, nodes) = runtime_inputs(
            &[
                "display:flex;position:relative;width:120px;height:100px",
                "width:20px;height:20px;visibility:hidden",
                SUPPRESSED,
                "width:30px;height:20px",
                &restored,
                "width:50px;height:20px;background-color:#ff8800",
            ],
            &[None, Some(0), Some(0), Some(2), Some(3), Some(0)],
        );
        let snapshot = render(&input).unwrap();
        for id in &nodes[2..=4] {
            for frames in [
                &input.output.layout.frames,
                &input.output.layout.flow_frames,
            ] {
                let f = frames[id];
                assert_eq!([f.x, f.y, f.width, f.height], [0.; 4], "{position}");
            }
        }
        assert_eq!(input.output.layout.frames[&nodes[5]].x, 20.);
        assert_eq!(snapshot.boxes().len(), 2);
        for (x, target) in [(5., 0), (21., 5)] {
            assert_eq!(
                snapshot.hit_test_css_point(x, 5.).unwrap().node_id(),
                nodes[target],
                "{position}"
            );
        }
    }
}

#[test]
fn stylesheet_hidden_descendant_of_display_none_does_not_reject_the_scene() {
    let sheet = StylesheetSource {
        id: "suppressed".to_owned(),
        base_url: "https://spinon.invalid/suppression.css".to_owned(),
        origin: CssOrigin::Author,
        css: "#c124-node-2 { visibility:var(--state) }".to_owned(),
    };
    let (input, nodes) = runtime_inputs_with_stylesheets(
        &[
            ROOT,
            "display:none;--state:hidden",
            "width:40px;height:30px",
            RESTORED,
        ],
        &[None, Some(0), Some(1), Some(2)],
        &[sheet],
    );
    let snapshot = render(&input).unwrap();
    assert_eq!(snapshot.boxes().len(), 1);
    assert_eq!(snapshot.boxes()[0].node_id(), nodes[0]);
}

#[test]
fn display_none_does_not_relax_hidden_element_or_profile_checks() {
    for (candidate, property) in [
        ("visibility:collapse", "visibility"),
        ("visibility:hidden;opacity:0.5", "opacity"),
    ] {
        let (input, nodes) =
            runtime_inputs(&[ROOT, SUPPRESSED, candidate], &[None, Some(0), Some(1)]);
        assert!(
            matches!(render(&input),Err(StyleRenderError::UnsupportedComputedValue {node,property: prop,..}) if node==nodes[2] && prop==property)
        );
    }
    let (input, nodes) = runtime_inputs(&[SUPPRESSED], &[None]);
    assert!(
        matches!(render(&input),Err(StyleRenderError::UnsupportedComputedValue{node, property:"visibility",..}) if node==nodes[0])
    );
}

#[test]
fn display_none_on_an_inheriting_child_keeps_the_hidden_parents_slot() {
    let (input, nodes) = runtime_inputs(
        &[
            ROOT,
            "width:40px;height:20px;visibility:hidden",
            "display:none;width:35px;height:20px",
            RESTORED,
            RESTORED,
        ],
        &[None, Some(0), Some(1), Some(2), Some(0)],
    );
    let snapshot = render(&input).unwrap();
    assert_eq!(snapshot.boxes().len(), 2);
    assert_eq!(input.output.layout.frames[&nodes[4]].y, 20.);
    assert_eq!(
        snapshot.hit_test_css_point(5., 5.).unwrap().node_id(),
        nodes[0]
    );
    assert_eq!(
        snapshot.hit_test_css_point(5., 25.).unwrap().node_id(),
        nodes[4]
    );
}

#[test]
fn zero_area_is_not_a_display_gate() {
    let (input, nodes) = runtime_inputs(
        &[ROOT, "width:0;height:0;visibility:hidden", RESTORED],
        &[None, Some(0), Some(1)],
    );
    let snapshot = render(&input).unwrap();
    assert_eq!(
        snapshot.hit_test_css_point(5., 5.).unwrap().node_id(),
        nodes[2]
    );
}

#[test]
fn every_suppressed_frame_must_exist_and_be_zero_even_on_a_visible_descendant() {
    for i in [1, 2, 3] {
        for flow in [false, true] {
            let (mut input, nodes) = runtime_inputs(
                &[ROOT, SUPPRESSED, "width:40px;height:20px", RESTORED],
                &[None, Some(0), Some(1), Some(2)],
            );
            let id = nodes[i];
            for bad in [
                [1., 0., 0., 0.],
                [0., -1., 0., 0.],
                [0., 0., f32::NAN, 0.],
                [0., 0., 0., 1.],
            ] {
                let layout = &mut input.output.layout;
                let frames = if flow {
                    &mut layout.flow_frames
                } else {
                    &mut layout.frames
                };
                let frame = frames.get_mut(&id).unwrap();
                [frame.x, frame.y, frame.width, frame.height] = bad;
                assert!(
                    matches!(render(&input),Err(StyleRenderError::InvalidFrame(n)) if n==id),
                    "{i} {flow}"
                );
            }
            let layout = &mut input.output.layout;
            let frames = if flow {
                &mut layout.flow_frames
            } else {
                &mut layout.frames
            };
            frames.remove(&id);
            assert!(matches!(render(&input),Err(StyleRenderError::MissingLayoutFrame(n)) if n==id));
        }
    }
}
