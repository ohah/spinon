use super::*;
use spinon_style_to_layout::{StickyDistance, StickyInset, sticky_insets};

const LEFT: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-left.json");

const RIGHT: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-right.json");

fn right_input(extra: &[(usize, &str)]) -> (RuntimeInputs, Vec<NodeId>) {
    let mut rules = vec![
        (0, "background-color:#000;"),
        (5, "padding:6px 9px 6px 3px;"),
        (8, "margin-left:200px;"),
        (9, "left:auto;right:8px;margin-left:auto;"),
    ];
    rules.extend_from_slice(extra);
    horizontal_input(&rules)
}

fn horizontal_input(extra: &[(usize, &str)]) -> (RuntimeInputs, Vec<NodeId>) {
    let mut styles = styles();
    styles[3] = "position:relative;width:540px;height:560px";
    styles[6] = "position:relative;width:600px;height:360px";
    styles[8] = "position:relative;width:300px;height:176px;margin-left:48px;padding-left:10px;border-left:2px solid #333;padding-right:12px;border-right:2px solid #333;background-color:#f5f5f5";
    styles[9] = "position:sticky;left:8px;width:100px;height:28px;background-color:#db3344";
    styles[10] = "width:72px;height:20px;overflow:clip;background-color:#249b75";
    styles[11] =
        "position:relative;left:42px;top:4px;width:50px;height:22px;background-color:#3355dd";
    styles[12] = "width:88px;height:8px;background-color:#ffb833";
    let mut styles = styles.map(|s| format!("display:block;box-sizing:border-box;{s};"));
    for &(index, suffix) in extra {
        styles[index].push_str(suffix);
    }
    let mut tags = ["div"; 16];
    tags[0] = "html";
    tags[1] = "body";
    overflow_runtime_inputs_with_tags(
        &styles.each_ref().map(String::as_str)[..16],
        &tags,
        &parents()[..16],
        360.,
        260.,
    )
}

#[test]
fn left_sticky_tracks_both_scroll_axes_and_clipped_descendants() {
    check_scene(
        horizontal_input(&[]),
        LEFT,
        StickyInset::Left(StickyDistance::LengthPx(8.)),
        114.,
    );
}

#[test]
fn right_sticky_tracks_both_scroll_axes_and_clipped_descendants() {
    check_scene(
        right_input(&[]),
        RIGHT,
        StickyInset::Right(StickyDistance::LengthPx(8.)),
        239.,
    );
}

fn check_scene(
    (tree, nodes): (RuntimeInputs, Vec<NodeId>),
    reference: &str,
    expected: StickyInset,
    clip: f32,
) {
    let original = render(&tree).unwrap();
    let mut scene = original.clone();
    let inner = scene
        .scroll_containers()
        .iter()
        .find(|c| c.owner() == nodes[5])
        .unwrap();
    assert_eq!(
        (inner.max_offset_x_css_px(), inner.max_offset_y_css_px()),
        (356., 354.)
    );
    let style = tree
        .output
        .computed_styles
        .elements
        .iter()
        .find(|s| s.node_id == nodes[9])
        .unwrap();
    assert_eq!(
        style.layout_position,
        spinon_style::ComputedCssPosition::Sticky
    );
    assert!(
        sticky_insets(style)
            .unwrap()
            .into_iter()
            .flatten()
            .eq([expected])
    );
    let reference: Value = serde_json::from_str(reference).unwrap();
    let states = reference["states"].as_array().unwrap();
    let points = reference["points"].as_array().unwrap();
    assert_eq!((states.len(), points.len()), (16, 15));
    for (index, state) in states.iter().enumerate() {
        let offsets = &state["offsets"];
        let request = [
            (nodes[2], px(&offsets[0]), px(&offsets[1])),
            (nodes[5], px(&offsets[2]), px(&offsets[3])),
        ];
        scene = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &request)
            .unwrap();
        for (id, x, y) in request {
            let owner = scene
                .scroll_containers()
                .iter()
                .find(|c| c.owner() == id)
                .unwrap();
            assert_eq!(
                (owner.offset_x_css_px(), owner.offset_y_css_px()),
                (x, y),
                "상태 {index}"
            );
        }
        let frames = state["frames"].as_object().unwrap();
        assert_eq!(frames.len(), 7);
        for (name, expected) in frames {
            let id = nodes[NAMES.iter().position(|n| n == name).unwrap()];
            let frame = scene
                .boxes()
                .iter()
                .find(|b| b.node_id() == id)
                .unwrap()
                .frame_css_px();
            for (axis, actual) in [frame.x(), frame.y(), frame.width(), frame.height()]
                .into_iter()
                .enumerate()
            {
                assert!(
                    (actual - px(&expected[axis])).abs() <= 0.5,
                    "상태 {index} {name} {frame:?} 예상 {expected}"
                );
            }
        }
        assert_eq!(state["hits"].as_array().unwrap().len(), points.len());
        for (i, point) in points.iter().enumerate() {
            let hit = scene
                .hit_test_css_point(px(&point[0]), px(&point[1]))
                .unwrap()
                .node_id();
            assert_eq!(
                NAMES[nodes.iter().position(|id| *id == hit).unwrap()],
                state["hits"][i],
                "상태 {index} 지점 {point}"
            );
        }
        if index == 14 {
            assert_eq!(scene.boxes(), original.boxes());
        }
    }
    let grandchild = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == nodes[11])
        .unwrap();
    assert!(grandchild.clip_css_px().contains(clip - 1., 137.));
    assert!(!grandchild.clip_css_px().contains(clip, 137.));
}

#[test]
fn invalid_insets_fail_layout_and_snapshot_validation_even_with_valid_neighbors() {
    use spinon_style::{
        ComputedCssMath,
        ComputedCssSpacingValue::{Auto, LengthPx, Percentage},
    };
    use spinon_style_to_layout::{StyleLayoutError, compute_runtime_style_layout};
    for (left, top, bottom, right, math, expected) in [
        (Auto, Auto, Auto, Auto, None, "top"),
        (Auto, Auto, Auto, LengthPx(f32::NEG_INFINITY), None, "right"),
        (Auto, Auto, Auto, LengthPx(f32::NAN), None, "right"),
        (Auto, Auto, Auto, LengthPx(f32::INFINITY), None, "right"),
        (
            Auto,
            Auto,
            Auto,
            Percentage(f32::NEG_INFINITY),
            None,
            "right",
        ),
        (Auto, Auto, Auto, Percentage(f32::NAN), None, "right"),
        (
            Auto,
            Percentage(f32::NEG_INFINITY),
            Auto,
            LengthPx(8.),
            None,
            "top",
        ),
        (
            Percentage(0.25),
            Auto,
            Percentage(f32::INFINITY),
            Auto,
            None,
            "bottom",
        ),
        (Auto, Auto, Auto, LengthPx(8.), Some("right"), "right"),
        (
            Auto,
            LengthPx(0.),
            Auto,
            LengthPx(f32::NEG_INFINITY),
            None,
            "right",
        ),
        (
            Auto,
            Auto,
            LengthPx(0.),
            Percentage(0.1),
            Some("right"),
            "right",
        ),
        (
            LengthPx(f32::NEG_INFINITY),
            LengthPx(0.),
            Auto,
            Auto,
            None,
            "left",
        ),
        (
            LengthPx(0.),
            Auto,
            LengthPx(f32::NEG_INFINITY),
            Auto,
            None,
            "bottom",
        ),
        (
            LengthPx(1.),
            Auto,
            Auto,
            LengthPx(1.),
            Some("right"),
            "right",
        ),
        (LengthPx(f32::NEG_INFINITY), Auto, Auto, Auto, None, "left"),
        (LengthPx(f32::NAN), Auto, Auto, Auto, None, "left"),
        (LengthPx(f32::INFINITY), Auto, Auto, Auto, None, "left"),
        (
            Percentage(f32::NEG_INFINITY),
            Auto,
            Auto,
            Auto,
            None,
            "left",
        ),
        (LengthPx(8.), Auto, Auto, Auto, Some("left"), "left"),
        (LengthPx(8.), Auto, Auto, Auto, Some("bottom"), "bottom"),
    ] {
        let (mut tree, nodes) = horizontal_input(&[]);
        let target = nodes[9];
        let style = std::sync::Arc::make_mut(&mut tree.output.computed_styles.elements)
            .iter_mut()
            .find(|s| s.node_id == target)
            .unwrap();
        style.layout_insets.left = left;
        style.layout_insets.top = top;
        style.layout_insets.bottom = bottom;
        style.layout_insets.right = right;
        if let Some(name) = math {
            style
                .layout_math_values
                .insert(name.into(), ComputedCssMath::LengthPx(8.));
        }
        assert!(
            matches!(render(&tree),Err(StyleRenderError::UnsupportedComputedValue{node,property,..}) if node==target && property==expected),
            "{expected}"
        );
        let result = compute_runtime_style_layout(
            &tree.document,
            tree.root,
            tree.output.computed_styles,
            tree.current.viewport,
        );
        assert!(
            matches!(result,Err(StyleLayoutError::UnsupportedComputedValue{node,property,..}) if node==target && property==expected),
            "{expected}"
        );
    }
}

#[test]
fn horizontal_constraints_use_only_the_horizontal_scroll_range_and_content_edges() {
    for (extra, property) in [
        (
            vec![(5, "overflow-x:hidden")],
            "nearest scroll ancestor overflow-x",
        ),
        (
            vec![(6, "width:240px"), (8, "margin-left:0;width:200px")],
            "nearest scroll owner range",
        ),
        (vec![(8, "width:125px")], "sticky box size"),
        (vec![(9, "width:257px")], "sticky box size"),
        (vec![(8, "width:26px")], "containing block content width"),
    ] {
        let (tree, nodes) = horizontal_input(&extra);
        let error = render(&tree).unwrap_err();
        assert!(
            matches!(error,StyleRenderError::UnsupportedComputedValue{node,property:name,..} if node==nodes[9] && property==name),
            "{extra:?} {error:?}"
        );
    }
    let (tree, nodes) = horizontal_input(&[
        (5, "height:700px;padding-left:11px;padding-right:1px"),
        (9, "left:0"),
    ]);
    let original = render(&tree).unwrap();
    let scene = original
        .with_scroll_offsets(
            original.key().scroll_state_revision(),
            &[(nodes[5], 112., 30.)],
        )
        .unwrap();
    let inner = scene
        .scroll_containers()
        .iter()
        .find(|c| c.owner() == nodes[5])
        .unwrap();
    assert_eq!(inner.max_offset_y_css_px(), 0.);
    let frame = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == nodes[9])
        .unwrap()
        .frame_css_px();
    assert_eq!((frame.x(), frame.y()), (39., 118.));
}

#[test]
fn right_sticky_limits_auto_margin_to_the_start_edge_and_requires_horizontal_range() {
    for (extra, property) in [
        (vec![(9, "margin-left:160px")], "margin"),
        (vec![(9, "margin-right:auto")], "margin"),
        (vec![(9, "right:auto;left:8px")], "margin"),
        (
            vec![(5, "overflow-x:hidden")],
            "nearest scroll ancestor overflow-x",
        ),
        (
            vec![(6, "width:240px"), (8, "margin-left:0;width:200px")],
            "nearest scroll owner range",
        ),
        (vec![(8, "width:125px")], "sticky box size"),
        (vec![(9, "width:257px")], "sticky box size"),
    ] {
        let (tree, nodes) = right_input(&extra);
        let error = render(&tree).unwrap_err();
        assert!(
            matches!(error,StyleRenderError::UnsupportedComputedValue{node,property:name,..} if node==nodes[9] && property==name),
            "{extra:?} {error:?}"
        );
    }
}

#[test]
fn right_sticky_keeps_the_border_box_with_one_decorated_side() {
    for rule in ["border-left:2px solid", "padding-right:1px"] {
        let (tree, nodes) = right_input(&[(9, rule)]);
        let mut scene = render(&tree).unwrap();
        let reference: Value = serde_json::from_str(RIGHT).unwrap();
        for state in reference["states"].as_array().unwrap() {
            let offsets = &state["offsets"];
            scene = scene
                .with_scroll_offsets(
                    scene.key().scroll_state_revision(),
                    &[
                        (nodes[2], px(&offsets[0]), px(&offsets[1])),
                        (nodes[5], px(&offsets[2]), px(&offsets[3])),
                    ],
                )
                .unwrap();
            let frame = scene
                .boxes()
                .iter()
                .find(|b| b.node_id() == nodes[9])
                .unwrap()
                .frame_css_px();
            let expected = &state["frames"]["sticky"];
            assert_eq!(
                [frame.x(), frame.y(), frame.width(), frame.height()],
                [0, 1, 2, 3].map(|i: usize| px(&expected[i])),
                "{rule} {offsets}"
            );
        }
    }
}

#[test]
fn right_zero_inset_uses_the_end_padding_with_or_without_an_auto_margin() {
    for (margin, expected_x) in [("auto", 175.), ("0", 103.)] {
        let (tree, nodes) = right_input(&[
            (5, "height:700px"),
            (9, &format!("right:0;margin-left:{margin}")),
        ]);
        let original = render(&tree).unwrap();
        let scene = original
            .with_scroll_offsets(
                original.key().scroll_state_revision(),
                &[(nodes[5], 140., 30.)],
            )
            .unwrap();
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == nodes[9])
            .unwrap()
            .frame_css_px();
        assert_eq!((frame.x(), frame.y()), (expected_x, 118.));
    }
}
