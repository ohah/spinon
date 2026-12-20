use super::*;

const NESTED: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-nested.json");

fn nested_input() -> (RuntimeInputs, Vec<NodeId>) {
    input(&[
        (0, "background-color:#000"),
        (9, "width:130px;height:80px;overflow:clip"),
        (10, "position:sticky;top:28px;width:156px;height:26px"),
        (11, "left:96px;top:6px;width:56px;height:30px"),
        (12, "width:120px;height:14px"),
    ])
}

#[test]
fn nested_sticky_matches_chrome_across_each_start_release_and_reverse_scroll() {
    compare_scene(NESTED, nested_input(), &NAMES, (23, 18, 7), 136.);
}

#[test]
fn each_clip_uses_the_motion_of_its_own_sticky_ancestor() {
    let (tree, nodes) = nested_input();
    let original = render(&tree).unwrap();
    let mut scene = original.clone();
    for (s, p, c) in [
        (9., 109_f32, 110.),
        (96., 90., 110.),
        (143., 57., 110.),
        (160., 40., 94.),
        (0., 118., 118.),
    ] {
        scene = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], 0., s)])
            .unwrap();
        let find = |index: usize| {
            scene
                .boxes()
                .iter()
                .find(|item| item.node_id() == nodes[index])
                .unwrap()
        };
        let child = find(10);
        let grandchild = find(11);
        assert!(child.clip_css_px().contains(100., p.max(76.)));
        assert!(!child.clip_css_px().contains(100., p + 80.));
        assert!(grandchild.clip_css_px().contains(163., c + 25.));
        assert!(!grandchild.clip_css_px().contains(164., c + 25.));
        assert!(!grandchild.clip_css_px().contains(151., c + 26.));
        assert_eq!(find(12).frame_css_px().y(), p + 26.);
    }
    assert_eq!(original.boxes(), scene.boxes());
}

// Chrome 159에서 같은 중첩 예제의 너비와 축을 바꾸어 관찰한 상단·왼쪽 좌표입니다.
#[test]
fn nested_scroll_preserves_cross_axis_motion_and_intermediate_blocks() {
    let cases = [
        (
            "position:sticky;left:24px;width:120px;height:26px",
            "position:relative;top:6px;left:10px;width:56px;height:12px",
            [
                (116., 96., [-32., 90., 58., 90., 68., 96.]),
                (116., 145., [-32., 55., 58., 55., 68., 61.]),
                (220., 96., [-136., 90., 4., 90., 14., 96.]),
            ],
        ),
        (
            "position:relative;width:120px;height:60px;top:6px;left:4px",
            "position:sticky;left:auto;top:35px;width:56px;height:12px",
            [
                (0., 96., [84., 90., 88., 96., 88., 117.]),
                (0., 145., [84., 55., 88., 61., 88., 109.]),
                (0., 160., [84., 40., 88., 46., 88., 94.]),
            ],
        ),
        (
            "position:sticky;top:28px;width:120px;height:60px",
            "position:sticky;left:auto;top:42px;width:56px;height:12px",
            [
                (0., 96., [84., 90., 84., 110., 84., 124.]),
                (0., 145., [84., 55., 84., 75., 84., 123.]),
                (0., 160., [84., 40., 84., 60., 84., 108.]),
            ],
        ),
    ];
    for (child, grandchild, requests) in cases {
        let (tree, nodes) = input(&[
            (6, "width:600px"),
            (8, "width:540px;margin-left:50px"),
            (9, "width:260px;height:80px;overflow:clip"),
            (10, child),
            (11, grandchild),
            (12, "width:120px;height:14px"),
        ]);
        let mut scene = render(&tree).unwrap();
        for (x, y, expected) in requests {
            scene = scene
                .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], x, y)])
                .unwrap();
            for (index, xy) in (9..=11).zip(expected.as_chunks::<2>().0.iter().copied()) {
                let frame = scene
                    .boxes()
                    .iter()
                    .find(|b| b.node_id() == nodes[index])
                    .unwrap()
                    .frame_css_px();
                assert_eq!(
                    [frame.x(), frame.y()],
                    xy,
                    "{child} {grandchild} {x} {y} {index}"
                );
            }
        }
    }
}
