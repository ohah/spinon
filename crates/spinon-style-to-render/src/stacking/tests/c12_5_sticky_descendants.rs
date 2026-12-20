use super::{NodeId, RuntimeInputs, overflow_runtime_inputs_with_tags};
use crate::StyleRenderError;
use serde_json::Value;

#[path = "c12_5_sticky_descendants/horizontal.rs"]
mod horizontal;
#[path = "c12_5_sticky_descendants/inner.rs"]
mod inner;
#[path = "c12_5_sticky_descendants/multi.rs"]
mod multi;
#[path = "c12_5_sticky_descendants/nested.rs"]
mod nested;
#[path = "c12_5_sticky_descendants/scroller.rs"]
mod scroller;

const ORACLE: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json");
const SIBLINGS: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-5-sticky-siblings.json");
const NAMES: [&str; 18] = [
    "html",
    "body",
    "outer",
    "outer-content",
    "before-inner",
    "inner",
    "inner-content",
    "before-section",
    "section",
    "sticky",
    "child",
    "grandchild",
    "sibling",
    "section-after",
    "inner-tail",
    "outer-tail",
    "second",
    "second-child",
];

fn input(extra: &[(usize, &str)]) -> (RuntimeInputs, Vec<NodeId>) {
    scene_input(extra, false)
}

fn scene_input(extra: &[(usize, &str)], siblings: bool) -> (RuntimeInputs, Vec<NodeId>) {
    let styles = styles();
    let mut styles = styles.map(|s| format!("display:block;box-sizing:border-box;{s};"));
    for &(index, suffix) in extra {
        styles[index].push_str(suffix);
    }
    let mut tags = ["div"; 18];
    tags[0] = "html";
    tags[1] = "body";
    let parents = parents();
    let len = if siblings { 18 } else { 16 };
    overflow_runtime_inputs_with_tags(
        &styles.each_ref().map(String::as_str)[..len],
        &tags[..len],
        &parents[..len],
        360.,
        260.,
    )
}

fn styles() -> [&'static str; 18] {
    [
        "width:360px;height:260px;margin:0;overflow:hidden",
        "width:360px;height:260px;margin:0;overflow:hidden",
        "position:absolute;left:16px;top:16px;width:328px;height:228px;overflow:auto;border:2px solid #111;padding:8px",
        "position:relative;width:288px;height:560px",
        "height:48px;background-color:#ddd",
        "width:260px;height:148px;overflow:auto;border:2px solid #333;padding:6px",
        "position:relative;width:224px;height:360px",
        "height:36px;background-color:#bbb",
        "position:relative;width:224px;height:176px;padding-bottom:12px;border-bottom:2px solid #333;background-color:#f5f5f5",
        "position:sticky;top:8px;width:180px;height:28px;background-color:#db3344",
        "width:96px;height:20px;overflow:clip;background-color:#249b75",
        "position:relative;left:12px;top:4px;width:56px;height:22px;background-color:#3355dd",
        "width:108px;height:8px;background-color:#ffb833",
        "height:132px;background-color:#cde",
        "height:148px;background-color:#edf",
        "height:240px;background-color:#def",
        "position:sticky;top:16px;width:112px;height:24px;overflow:clip;background-color:#7024be",
        "position:relative;left:12px;top:8px;width:48px;height:18px;background-color:#12aa88",
    ]
}

fn parents() -> [Option<usize>; 18] {
    [
        None,
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(3),
        Some(5),
        Some(6),
        Some(6),
        Some(8),
        Some(9),
        Some(10),
        Some(9),
        Some(6),
        Some(6),
        Some(3),
        Some(8),
        Some(16),
    ]
}

fn render(input: &RuntimeInputs) -> Result<spinon_render::RuntimeRenderSnapshot, StyleRenderError> {
    super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
}

fn px(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}

#[test]
fn matches_chrome_at_both_thresholds_during_nested_and_reverse_scroll() {
    compare_chrome(ORACLE, false, (14, 9, 7));
}

#[test]
fn overlapping_siblings_match_chrome_before_and_after_each_clamp() {
    compare_chrome(SIBLINGS, true, (17, 10, 9));
}

fn compare_chrome(oracle: &str, siblings: bool, counts: (usize, usize, usize)) {
    compare_scene(oracle, scene_input(&[], siblings), &NAMES, counts, 110.);
}

fn compare_scene(
    oracle: &str,
    (tree, nodes): (RuntimeInputs, Vec<NodeId>),
    names: &[&str],
    counts: (usize, usize, usize),
    clip_bottom: f32,
) {
    let original = render(&tree).unwrap();
    let mut scene = original.clone();
    let reference: Value = serde_json::from_str(oracle).unwrap();
    let states = reference["states"].as_array().unwrap();
    let points = reference["points"].as_array().unwrap();
    assert_eq!((states.len(), points.len()), (counts.0, counts.1));
    for (index, state) in states.iter().enumerate() {
        let mut requests = vec![
            (nodes[2], 0., px(&state["outer"])),
            (nodes[5], 0., px(&state["inner"])),
        ];
        if let Some(child) = state.get("child") {
            requests.push((nodes[10], px(&child[0]), px(&child[1])));
        }
        scene = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &requests)
            .unwrap();
        for (node, x, y) in requests {
            let owner = scene
                .scroll_containers()
                .iter()
                .find(|c| c.owner() == node)
                .unwrap();
            assert_eq!((owner.offset_x_css_px(), owner.offset_y_css_px()), (x, y));
        }
        let frames = state["frames"].as_object().unwrap();
        assert_eq!(frames.len(), counts.2);
        for (name, expected) in frames {
            let id = nodes[names.iter().position(|n| n == name).unwrap()];
            let rect = scene
                .boxes()
                .iter()
                .find(|b| b.node_id() == id)
                .unwrap()
                .frame_css_px();
            for (axis, actual) in [rect.x(), rect.y(), rect.width(), rect.height()]
                .into_iter()
                .enumerate()
            {
                assert!(
                    (actual - px(&expected[axis])).abs() <= 0.5,
                    "상태 {index} {name} {rect:?} 예상 {expected}"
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
                names[nodes.iter().position(|id| *id == hit).unwrap()],
                state["hits"][i],
                "상태 {index} 지점 {point}"
            );
        }
        if index == counts.0 - 2 {
            assert_eq!(scene.boxes(), original.boxes());
        }
    }
    let grandchild = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == nodes[names.iter().position(|n| *n == "grandchild").unwrap()])
        .unwrap();
    assert!(grandchild.clip_css_px().contains(52., clip_bottom - 1.));
    assert!(!grandchild.clip_css_px().contains(52., clip_bottom));
}

#[test]
fn rejects_separate_coordinates_and_missing_sticky_boxes() {
    for (index, suffix) in [
        (9, "display:flex"),
        (10, "display:flex"),
        (11, "position:absolute"),
        (11, "position:fixed"),
        (12, "position:sticky;top:4px;overflow:scroll"),
        (9, "overflow:auto"),
        (10, "overflow:hidden"),
        (11, "overflow:hidden"),
        (9, "height:0"),
        (9, "width:0"),
    ] {
        let (tree, nodes) = input(&[(index, suffix)]);
        let error = render(&tree).unwrap_err();
        assert!(
            matches!(error, StyleRenderError::UnsupportedComputedValue{node,..} | StyleRenderError::InvalidFrame(node) if node == nodes[index]),
            "{suffix} {error:?}"
        );
    }
}

#[test]
fn suppressed_descendants_do_not_contribute_and_root_clip_moves() {
    let (tree, nodes) = input(&[
        (9, "overflow:clip;height:16px"),
        (10, "display:none"),
        (11, "position:fixed"),
        (12, "height:30px"),
    ]);
    let scene = render(&tree).unwrap();
    let pinned = scene
        .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], 0., 96.)])
        .unwrap();
    assert!(
        !pinned
            .boxes()
            .iter()
            .any(|b| [nodes[10], nodes[11]].contains(&b.node_id()))
    );
    assert_eq!(
        pinned.hit_test_css_point(52., 105.).unwrap().node_id(),
        nodes[12]
    );
    assert_eq!(
        pinned.hit_test_css_point(52., 106.).unwrap().node_id(),
        nodes[8]
    );
}

#[test]
fn each_sibling_has_independent_stacking_and_validation() {
    for (extra, target) in [
        (vec![(9, "z-index:2")], 11),
        (vec![(16, "display:none"), (17, "position:fixed")], 11),
        (vec![(9, "display:none")], 17),
    ] {
        let (tree, nodes) = scene_input(&extra, true);
        let scene = render(&tree).unwrap();
        let pinned = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], 0., 96.)])
            .unwrap();
        assert_eq!(
            pinned.hit_test_css_point(52., 109.).unwrap().node_id(),
            nodes[target]
        );
    }
    for (index, suffix) in [
        (16, "overflow:scroll"),
        (16, "width:0"),
        (17, "position:fixed"),
        (11, "position:sticky;top:0;left:auto"),
    ] {
        let (tree, nodes) = scene_input(&[(index, suffix)], true);
        let error = render(&tree).unwrap_err();
        assert!(
            matches!(error, StyleRenderError::UnsupportedComputedValue{node,..} | StyleRenderError::InvalidFrame(node) if node == nodes[index]),
            "{suffix} {error:?}"
        );
    }
}

#[test]
fn second_constraint_rechecks_disallowed_insets_after_layout() {
    let (mut tree, nodes) = scene_input(&[], true);
    let styles = std::sync::Arc::make_mut(&mut tree.output.computed_styles.elements);
    let style = styles.iter_mut().find(|s| s.node_id == nodes[16]).unwrap();
    style.layout_insets.bottom = spinon_style::ComputedCssSpacingValue::LengthPx(f32::NEG_INFINITY);
    assert!(
        matches!(render(&tree),Err(StyleRenderError::UnsupportedComputedValue{node,property:"bottom",..}) if node==nodes[16])
    );
}

#[test]
fn bottom_sticky_matches_chrome_at_the_content_start_and_release_edges() {
    const BOTTOM: &str =
        include_str!("../../../../../tests/fixtures/css/references/c12-5-sticky-bottom.json");
    let (tree, nodes, names) = bottom_input(false);
    compare_scene(BOTTOM, (tree, nodes), &names, (14, 9, 8), 198.);
}

fn bottom_input(asymmetric: bool) -> (RuntimeInputs, Vec<NodeId>, Vec<&'static str>) {
    let mut styles = styles()[..16].to_vec();
    if asymmetric {
        styles[5] =
            "width:260px;height:148px;overflow:auto;border:2px solid #333;padding:3px 6px 13px";
    }
    styles[6] = "position:relative;width:224px;height:448px";
    styles[7] = "height:124px;background-color:#bbb";
    styles[8] = "position:relative;width:224px;height:176px;padding-top:10px;border-top:2px solid #333;padding-bottom:12px;border-bottom:2px solid #333;background-color:#f5f5f5";
    styles[9] =
        "position:sticky;top:auto;bottom:8px;width:180px;height:28px;background-color:#db3344";
    styles.insert(9, "height:100px;background-color:#cbb");
    let styles = styles
        .iter()
        .map(|s| format!("display:block;box-sizing:border-box;{s};"))
        .collect::<Vec<_>>();
    let mut names = NAMES[..16].to_vec();
    names.insert(9, "spacer");
    let mut parents = parents()[..16].to_vec();
    for parent in parents.iter_mut().flatten() {
        if *parent >= 9 {
            *parent += 1;
        }
    }
    parents.insert(9, Some(8));
    let (tree, nodes) = overflow_runtime_inputs_with_tags(
        &styles.iter().map(String::as_str).collect::<Vec<_>>(),
        &names
            .iter()
            .map(|n| match *n {
                "html" | "body" => *n,
                _ => "div",
            })
            .collect::<Vec<_>>(),
        &parents,
        360.,
        260.,
    );
    (tree, nodes, names)
}

#[test]
fn bottom_uses_the_end_padding_when_the_two_edges_differ() {
    let (tree, nodes, names) = bottom_input(true);
    let scene = render(&tree).unwrap();
    let scene = scene
        .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], 0., 96.)])
        .unwrap();
    // Chrome 159에서 위 3px, 아래 13px로 바꾸면 하단 고정선은 220 - 13 - 8 - 28입니다.
    for (name, y) in [("sticky", 171.), ("grandchild", 175.)] {
        let node = nodes[names.iter().position(|n| *n == name).unwrap()];
        let frame = scene
            .boxes()
            .iter()
            .find(|b| b.node_id() == node)
            .unwrap()
            .frame_css_px();
        assert_eq!(frame.y(), y);
    }
}

#[test]
fn bottom_zero_is_distinct_from_auto_and_invalid_values_fail() {
    use spinon_style::ComputedCssSpacingValue::{Auto, LengthPx};
    let (mut tree, nodes) = input(&[(9, "top:auto;bottom:0")]);
    let scene = render(&tree).unwrap();
    assert!(scene.boxes().iter().any(|b| b.node_id() == nodes[9]));
    let style = std::sync::Arc::make_mut(&mut tree.output.computed_styles.elements)
        .iter_mut()
        .find(|s| s.node_id == nodes[9])
        .unwrap();
    for value in [
        Auto,
        LengthPx(f32::NEG_INFINITY),
        LengthPx(f32::NAN),
        LengthPx(f32::INFINITY),
    ] {
        style.layout_insets.bottom = value;
        assert!(spinon_style_to_layout::sticky_insets(style).is_err());
    }
    style.layout_insets.bottom = LengthPx(8.);
    style.layout_insets.left = LengthPx(0.);
    use spinon_style_to_layout::{
        StickyDistance as Distance,
        StickyInset::{Bottom, Left},
    };
    assert_eq!(
        spinon_style_to_layout::sticky_insets(style),
        Ok([
            None,
            Some(Bottom(Distance::LengthPx(8.))),
            Some(Left(Distance::LengthPx(0.))),
            None
        ])
    );
}
