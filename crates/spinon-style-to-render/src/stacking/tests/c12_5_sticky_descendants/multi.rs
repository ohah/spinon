use super::*;

const MULTI: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-multi.json");
const EDGES: &str = "top:8px;bottom:12px;left:8px;right:8px;margin-left:auto;margin-right:auto";

fn multi_input(insets: &str, extra: &[(usize, &str)]) -> (RuntimeInputs, Vec<NodeId>) {
    let mut rules = styles()[..16].to_vec();
    rules[0] = "width:360px;height:260px;margin:0;overflow:hidden;background-color:#000";
    rules[3] = "position:relative;width:540px;height:560px";
    rules[5] =
        "width:260px;height:148px;overflow:auto;border:2px solid #333;padding:6px 9px 6px 3px";
    rules[6] = "position:relative;width:600px;height:428px";
    rules[8] = "position:relative;width:380px;height:244px;margin-left:88px;padding:4px 12px 12px 10px;border:2px solid #333;background-color:#f5f5f5";
    rules[9] = "position:sticky;width:100px;height:28px;background-color:#db3344";
    rules[10] = "width:72px;height:20px;overflow:clip;background-color:#249b75";
    rules[11] =
        "position:relative;left:42px;top:4px;width:50px;height:22px;background-color:#3355dd";
    rules[12] = "width:88px;height:8px;background-color:#ffb833";
    rules.insert(9, "height:100px;background-color:#cbb");
    let mut rules: Vec<_> = rules
        .into_iter()
        .map(|s| format!("display:block;box-sizing:border-box;{s};"))
        .collect();
    rules[10].push_str(insets);
    for (i, css) in extra {
        rules[*i].push(';');
        rules[*i].push_str(css);
    }
    let mut tags = ["div"; 17];
    tags[0] = "html";
    tags[1] = "body";
    let mut lineage = parents()[..16].to_vec();
    for id in lineage.iter_mut().flatten() {
        if *id >= 9 {
            *id += 1;
        }
    }
    lineage.insert(9, Some(8));
    overflow_runtime_inputs_with_tags(
        &rules.iter().map(String::as_str).collect::<Vec<_>>(),
        &tags,
        &lineage,
        360.,
        260.,
    )
}

#[test]
fn four_edges_follow_scroll_and_clip_both_axes() {
    let (tree, nodes) = multi_input(EDGES, &[]);
    let mut names = NAMES[..16].to_vec();
    names.insert(9, "spacer");
    let original = render(&tree).unwrap();
    let mut scene = original.clone();
    let oracle: Value = serde_json::from_str(MULTI).unwrap();
    let states = oracle["states"].as_array().unwrap();
    let points = oracle["points"].as_array().unwrap();
    assert_eq!((states.len(), points.len()), (27, 32));
    for (i, state) in states.iter().enumerate() {
        let o = &state["offsets"];
        let request = [
            (nodes[2], px(&o[0]), px(&o[1])),
            (nodes[5], px(&o[2]), px(&o[3])),
        ];
        scene = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &request)
            .unwrap();
        for (owner, x, y) in request {
            let c = scene
                .scroll_containers()
                .iter()
                .find(|c| c.owner() == owner)
                .unwrap();
            assert_eq!((c.offset_x_css_px(), c.offset_y_css_px()), (x, y));
        }
        let frames = state["frames"].as_object().unwrap();
        assert_eq!(frames.len(), 8);
        for (name, value) in frames {
            let id = nodes[names.iter().position(|n| n == name).unwrap()];
            let f = scene
                .boxes()
                .iter()
                .find(|b| b.node_id() == id)
                .unwrap()
                .frame_css_px();
            for (k, v) in [f.x(), f.y(), f.width(), f.height()]
                .into_iter()
                .enumerate()
            {
                assert!(
                    (v - px(&value[k])).abs() <= 0.5,
                    "상태 {i} {name} 예상 {value}, 실제 {f:?}"
                );
            }
        }
        assert_eq!(state["hits"].as_array().unwrap().len(), points.len());
        for (j, p) in points.iter().enumerate() {
            let id = scene
                .hit_test_css_point(px(&p[0]), px(&p[1]))
                .unwrap()
                .node_id();
            assert_eq!(
                names[nodes.iter().position(|n| *n == id).unwrap()],
                state["hits"][j],
                "상태 {i}, 지점 {p}"
            );
        }
        if i == 25 {
            assert_eq!(scene.boxes(), original.boxes());
        }
    }
}

#[test]
fn edge_combinations_and_overconstrained_axes_match_chrome() {
    let oracle: Value = serde_json::from_str(MULTI).unwrap();
    for (key, offsets) in [
        (
            "combinations",
            &[(0., 0.), (0., 163.), (241., 0.), (241., 163.)][..],
        ),
        (
            "collisions",
            &[
                (0., 0.),
                (56., 29.),
                (160., 110.),
                (241., 163.),
                (356., 300.),
            ][..],
        ),
    ] {
        let cases = oracle[key].as_array().unwrap();
        assert_eq!(cases.len(), if key == "combinations" { 15 } else { 5 });
        for case in cases {
            let mut style = String::new();
            for (n, prop) in ["top", "bottom", "left", "right"].iter().enumerate() {
                if let Some(v) = case["insets"][n].as_u64() {
                    style.push_str(&format!("{prop}:{v}px;"));
                }
            }
            if key == "collisions" && !case["insets"][3].is_null() {
                style.push_str("margin-left:auto;");
                if !case["insets"][2].is_null() {
                    style.push_str("margin-right:auto;");
                }
            }
            let (tree, nodes) = multi_input(&style, &[]);
            let mut scene = render(&tree).unwrap();
            for (i, &(x, y)) in offsets.iter().enumerate() {
                scene = scene
                    .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], x, y)])
                    .unwrap();
                let f = scene
                    .boxes()
                    .iter()
                    .find(|b| b.node_id() == nodes[10])
                    .unwrap()
                    .frame_css_px();
                let xy = &case["results"][i];
                assert_eq!(
                    (f.x(), f.y()),
                    (px(&xy[0]), px(&xy[1])),
                    "{style} ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn invalid_axis_rejects_the_entire_snapshot() {
    for (index, extra, expected) in [
        (5, "height:700px", "nearest scroll owner range"),
        (5, "width:720px", "nearest scroll owner range"),
        (5, "overflow-y:hidden", "nearest scroll ancestor overflow-y"),
        (5, "overflow-x:hidden", "nearest scroll ancestor overflow-x"),
        (8, "height:42px", "sticky box size"),
        (8, "width:122px", "sticky box size"),
        (10, "margin-left:12px", "margin/padding/border"),
        (10, "margin-top:auto", "margin/padding/border"),
    ] {
        let (tree, nodes) = multi_input(EDGES, &[(index, extra)]);
        let err = render(&tree).unwrap_err();
        assert!(
            matches!(err,StyleRenderError::UnsupportedComputedValue{node,property,..} if node==nodes[10] && property==expected),
            "{extra} {err:?}"
        );
    }
}
