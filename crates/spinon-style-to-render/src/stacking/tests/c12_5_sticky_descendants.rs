use super::{NodeId, RuntimeInputs, overflow_runtime_inputs_with_tags};
use crate::StyleRenderError;
use serde_json::Value;

const ORACLE: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json");
const NAMES: [&str; 16] = [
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
];

fn input(extra: &[(usize, &str)]) -> (RuntimeInputs, Vec<NodeId>) {
    let styles = [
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
    ];
    let mut styles = styles.map(|s| format!("display:block;box-sizing:border-box;{s};"));
    for &(index, suffix) in extra {
        styles[index].push_str(suffix);
    }
    let mut tags = ["div"; 16];
    tags[0] = "html";
    tags[1] = "body";
    let parents = [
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
    ];
    overflow_runtime_inputs_with_tags(
        &styles.each_ref().map(String::as_str),
        &tags,
        &parents,
        360.,
        260.,
    )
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
    let (tree, nodes) = input(&[]);
    let original = render(&tree).unwrap();
    let mut scene = original.clone();
    let reference: Value = serde_json::from_str(ORACLE).unwrap();
    let states = reference["states"].as_array().unwrap();
    let points = reference["points"].as_array().unwrap();
    assert_eq!((states.len(), points.len()), (14, 9));
    for (index, state) in states.iter().enumerate() {
        scene = scene
            .with_scroll_offsets(
                scene.key().scroll_state_revision(),
                &[
                    (nodes[2], 0., px(&state["outer"])),
                    (nodes[5], 0., px(&state["inner"])),
                ],
            )
            .unwrap();
        let frames = state["frames"].as_object().unwrap();
        assert_eq!(frames.len(), 7);
        for (name, expected) in frames {
            let id = nodes[NAMES.iter().position(|n| n == name).unwrap()];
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
        if index == 12 {
            assert_eq!(scene.boxes(), original.boxes());
        }
    }
    let grandchild = scene
        .boxes()
        .iter()
        .find(|b| b.node_id() == nodes[11])
        .unwrap();
    assert!(grandchild.clip_css_px().contains(52., 109.));
    assert!(!grandchild.clip_css_px().contains(52., 110.));
}

#[test]
fn rejects_separate_coordinates_and_missing_sticky_boxes() {
    for (index, suffix) in [
        (9, "display:flex"),
        (10, "display:flex"),
        (11, "position:absolute"),
        (11, "position:fixed"),
        (12, "position:sticky;top:4px"),
        (9, "overflow:auto"),
        (10, "overflow:hidden"),
        (11, "overflow:scroll"),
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
