use super::*;

const INNER: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-inner.json");

fn inner_input(extra: &[(usize, &str)], direct: bool) -> (RuntimeInputs, Vec<NodeId>) {
    let mut styles = styles()[..16].to_vec();
    styles[9] =
        "position:sticky;top:8px;width:130px;height:80px;overflow:clip;background-color:#db3344";
    styles[10] = "width:144px;height:50px;overflow:auto;border:2px solid #773399;padding:4px;background-color:#249b75";
    styles[11] =
        "position:relative;left:18px;top:14px;width:176px;height:86px;background-color:#3355dd";
    styles[12] = "width:120px;height:14px;background-color:#ffb833";
    styles.extend([
        "position:sticky;top:6px;width:128px;height:20px;overflow:clip;background-color:#7024be",
        "position:relative;left:14px;top:8px;width:84px;height:16px;background-color:#12aa88",
        "width:100px;height:54px;background-color:#9c5410",
    ]);
    let mut parents = parents()[..16].to_vec();
    parents.extend([Some(11), Some(16), Some(10)]);
    let mut styles = styles
        .iter()
        .map(|s| format!("display:block;box-sizing:border-box;{s};"))
        .collect::<Vec<_>>();
    for &(i, s) in extra {
        styles[i].push_str(s);
    }
    if direct {
        // 스크롤 영역 바로 아래에서 첫 번째로 배치합니다.
        styles.swap(11, 16);
        parents[16] = Some(10);
        parents[17] = Some(11);
    }
    let mut tags = ["div"; 19];
    tags[0] = "html";
    tags[1] = "body";
    let styles = styles.iter().map(String::as_str).collect::<Vec<_>>();
    overflow_runtime_inputs_with_tags(&styles, &tags, &parents, 360., 260.)
}

#[test]
fn inner_sticky_follows_its_moving_scrollport_and_releases_at_the_content_edge() {
    let mut names = NAMES[..16].to_vec();
    names.extend(["pin", "mark", "tail"]);
    compare_scene(INNER, inner_input(&[], false), &names, (27, 28, 10), 138.);
}

// Chrome 159에서 고정 요소의 부모와 방향, 자손의 고정 여부를 바꾼 장면입니다.
#[test]
fn scrollport_motion_is_shared_without_reapplying_the_pin_delta() {
    for (extra, direct, expected) in [
        (
            vec![],
            true,
            [
                [40., 102., 54., 110.],
                [16., 102., 30., 110.],
                [-18., 102., -4., 110.],
                [10., 68., 24., 76.],
                [-18., 52., -4., 60.],
            ],
        ),
        (
            vec![(17, "position:sticky;left:auto;top:12px;height:8px")],
            false,
            [
                [58., 110., 58., 110.],
                [34., 102., 34., 108.],
                [0., 102., 0., 108.],
                [28., 68., 28., 74.],
                [0., 24., 0., 36.],
            ],
        ),
        (
            vec![(16, "top:auto;left:6px;width:68px")],
            false,
            [
                [58., 110., 72., 118.],
                [46., 86., 60., 94.],
                [46., 52., 60., 60.],
                [46., 46., 60., 54.],
                [46., -42., 60., -34.],
            ],
        ),
        (
            vec![(16, "top:auto;right:6px;width:68px;margin-left:auto")],
            false,
            [
                [98., 110., 112., 118.],
                [98., 86., 112., 94.],
                [98., 52., 112., 60.],
                [98., 46., 112., 54.],
                [98., -42., 112., -34.],
            ],
        ),
        (
            vec![(11, "padding-top:55px"), (16, "top:auto;bottom:6px")],
            false,
            [
                [58., 165., 72., 173.],
                [34., 141., 48., 149.],
                [0., 107., 14., 115.],
                [28., 101., 42., 109.],
                [0., 13., 14., 21.],
            ],
        ),
    ] {
        let (tree, nodes) = inner_input(&extra, direct);
        let mut scene = render(&tree).unwrap();
        for ((s, c), want) in [(96., 0.), (96., 24.), (96., 58.), (144., 30.), (160., 102.)]
            .into_iter()
            .zip(expected)
        {
            scene = scene
                .with_scroll_offsets(
                    scene.key().scroll_state_revision(),
                    &[(nodes[5], 0., s), (nodes[10], c, c)],
                )
                .unwrap();
            let rect = |i: usize| {
                scene
                    .boxes()
                    .iter()
                    .find(|b| b.node_id() == nodes[i])
                    .unwrap()
                    .frame_css_px()
            };
            let pin = rect(if direct { 11 } else { 16 });
            let mark = rect(17);
            assert_eq!(
                [pin.x(), pin.y(), mark.x(), mark.y()],
                want,
                "{extra:?} {direct} {s} {c}"
            );
        }
    }
}
