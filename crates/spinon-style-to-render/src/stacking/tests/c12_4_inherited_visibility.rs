use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{
    HTML, has_draw_command, runtime_inputs, runtime_inputs_in_viewport, viewport,
};
use crate::StyleRenderError;

const ROOT: &str = "display:block;position:relative;width:120px;height:100px";
const HIDDEN: &str = "width:60px;height:60px;visibility:hidden";
const RESTORED: &str = "width:40px;height:40px;visibility:visible;background-color:#00bbaa";

#[test]
fn explicit_child_can_escape_only_an_auto_positioned_parent() {
    for (level, order, winner) in [("2", [5, 6], 6), ("auto", [6, 5], 5)] {
        let parent = format!(
            "position:absolute;left:20px;top:20px;width:110px;height:60px;z-index:{level};visibility:hidden;background-color:#e5484d"
        );
        let (input, nodes) = runtime_inputs_in_viewport(
            &[
                "display:block;position:relative;width:320px;height:240px;background-color:#112233",
                "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
                "position:absolute;left:20px;top:20px;width:110px;height:60px;z-index:1;background-color:#8040c0",
                &parent,
                "position:absolute;left:0px;top:0px;width:110px;height:60px;z-index:10;background-color:#2866f6",
                "position:absolute;left:0px;top:0px;width:110px;height:60px;z-index:9;visibility:visible;background-color:#00bbaa",
                "position:absolute;left:90px;top:20px;width:40px;height:60px;z-index:3;background-color:#ffcc00",
            ],
            &[None, Some(0), Some(1), Some(1), Some(3), Some(3), Some(1)],
            &["div"; 7],
            &[HTML; 7],
            &[],
            spinon_style::CssViewport {
                width_css_px: 320.,
                height_css_px: 240.,
                ..viewport()
            },
        );
        let snapshot = render(&input).unwrap();
        for (index, id) in nodes.iter().enumerate().skip(2) {
            let f = input.output.layout.frames[id];
            let rect = if index == 6 {
                [100., 30., 40., 60.]
            } else {
                [30., 30., 110., 60.]
            };
            assert_eq!([f.x, f.y, f.width, f.height], rect);
            assert_eq!(has_draw_command(&snapshot, *id), !matches!(index, 3 | 4));
        }
        assert_eq!(
            snapshot
                .boxes()
                .iter()
                .map(|b| b.node_id())
                .collect::<Vec<_>>(),
            [0, 1, 2, order[0], order[1]].map(|i| nodes[i])
        );
        for (x, target) in [(75., 5), (120., winner)] {
            assert_eq!(
                snapshot.hit_test_css_point(x, 45.).unwrap().node_id(),
                nodes[target]
            );
        }
    }
}

#[test]
fn static_descendants_follow_the_auto_parent_but_not_a_negative_context() {
    for (level, winner) in [("auto", 3), ("-1", 1)] {
        let parent = format!("position:absolute;left:0;top:0;{HIDDEN};z-index:{level}");
        let (input, nodes) = runtime_inputs(
            &[
                ROOT,
                "position:absolute;left:0;top:0;width:50px;height:50px;z-index:0;background-color:purple",
                &parent,
                RESTORED,
            ],
            &[None, Some(0), Some(0), Some(2)],
        );
        let snapshot = render(&input).unwrap();
        assert_eq!(
            snapshot.hit_test_css_point(10., 10.).unwrap().node_id(),
            nodes[winner]
        );
    }
}

#[test]
fn descendants_inherit_the_nearest_override_and_keep_their_space() {
    for parent in [
        HIDDEN,
        "display:flex;width:60px;height:60px;visibility:hidden",
    ] {
        let (input, nodes) = runtime_inputs(
            &[
                ROOT,
                parent,
                "width:50px;height:50px",
                RESTORED,
                "width:12px;height:12px;background-color:blue",
            ],
            &[None, Some(0), Some(1), Some(2), Some(3)],
        );
        let snapshot = render(&input).unwrap();
        assert_eq!(
            snapshot
                .boxes()
                .iter()
                .map(|b| b.node_id())
                .collect::<Vec<_>>(),
            [nodes[0], nodes[3], nodes[4]]
        );
        for (x, target) in [(5., 4), (20., 3), (45., 0)] {
            assert_eq!(
                snapshot.hit_test_css_point(x, 5.).unwrap().node_id(),
                nodes[target]
            );
        }
        for i in [1, 2] {
            assert!(input.output.layout.frames[&nodes[i]].width >= 50.);
        }
    }
}

#[test]
fn restored_flex_item_cannot_cover_its_own_in_flow_descendant() {
    for display in ["block", "flex"] {
        let parent = format!("display:{display};{HIDDEN}");
        let (input, nodes) = runtime_inputs(
            &[
                ROOT,
                &parent,
                RESTORED,
                "width:12px;height:12px;background-color:blue",
            ],
            &[None, Some(0), Some(1), Some(2)],
        );
        let snapshot = render(&input).unwrap();
        for (x, winner) in [(5., 3), (20., 2), (45., 0)] {
            assert_eq!(
                snapshot.hit_test_css_point(x, 5.).unwrap().node_id(),
                nodes[winner],
                "{display} {x}"
            );
        }
    }
}

#[test]
fn hidden_flow_groups_keep_positioned_descendants_in_the_real_context() {
    for (style, winner) in [
        ("display:block;position:fixed;left:0;top:0", 1),
        ("display:block;position:absolute;left:0;top:0", 3),
        ("display:block;position:static;z-index:2", 1),
        ("display:block;position:static", 3),
    ] {
        let parent = format!("{style};{HIDDEN}");
        let (input, nodes) = runtime_inputs(
            &[
                "display:flex;position:relative;width:120px;height:100px",
                "position:absolute;left:0;top:0;width:50px;height:50px;z-index:3;background-color:purple",
                &parent,
                "position:absolute;left:0;top:0;visibility:visible;width:40px;height:40px;z-index:9;background-color:#00bbaa",
            ],
            &[None, Some(0), Some(0), Some(2)],
        );
        let snapshot = render(&input).unwrap();
        assert_eq!(
            snapshot.hit_test_css_point(5., 5.).unwrap().node_id(),
            nodes[winner],
            "{style}"
        );
    }
}

#[test]
fn failed_group_reservations_never_publish_a_partial_paint_order() {
    use super::{FaultInjectingReserve, build_runtime_render_snapshot_with_reserve};
    let (input, _) = runtime_inputs(
        &[
            ROOT,
            "display:flex;position:relative;visibility:hidden;width:60px;height:60px",
            RESTORED,
            "width:12px;height:12px;background-color:blue",
        ],
        &[None, Some(0), Some(1), Some(2)],
    );
    let build = |reserve: &mut FaultInjectingReserve| {
        build_runtime_render_snapshot_with_reserve(
            &input.document,
            input.root,
            &input.output,
            input.current,
            reserve,
        )
    };
    let mut recording = FaultInjectingReserve::recording();
    build(&mut recording).unwrap();
    assert!(recording.stages().contains(&"flex item boxes"));
    for (index, expected) in recording.stages().iter().enumerate() {
        let mut reserve = FaultInjectingReserve::failing_at(index + 1);
        assert!(
            matches!(build(&mut reserve),Err(StyleRenderError::AllocationFailed {stage}) if stage == *expected)
        );
        assert_eq!(reserve.attempts(), index + 1);
    }
}

#[test]
fn missing_frames_on_parent_or_inheriting_child_are_rejected() {
    for i in [1, 2] {
        let (mut input, nodes) = runtime_inputs(
            &[ROOT, HIDDEN, "width:10px;height:10px"],
            &[None, Some(0), Some(1)],
        );
        input.output.layout.frames.remove(&nodes[i]);
        assert!(
            matches!(render(&input),Err(StyleRenderError::MissingLayoutFrame(id)) if id==nodes[i])
        );
    }
}
