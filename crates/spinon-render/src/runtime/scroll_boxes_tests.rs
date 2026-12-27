use super::*;
use crate::{
    CssSize, RuntimePage, RuntimePaint, RuntimePaintCommand, RuntimeRenderBox, RuntimeRenderKey,
};
use spinon_core::{EnvironmentRevision, HostDocument, StyleRevision};

const TARGET: u64 = 7;

/// 너비가 90, 높이가 60이고 내용의 높이가 260인 스크롤 상자를 `matrix`로 변환한 장면입니다. 문서도 세로로 길다.
fn scene(matrix: [f64; 4], shift: [f64; 2]) -> RuntimeRenderSnapshot {
    let node = NodeId::new(TARGET).unwrap();
    let rect = |x, y, width, height| CssRect::new(x, y, width, height).unwrap();
    let (clip, port) = (CssClip::unconstrained(), rect(0.0, 0.0, 90.0, 60.0));
    let turned = RuntimeTransformedBox::new(None, clip, [0.0; 2], matrix, shift);
    let reach = [0.0, 0.0, 90.0, 260.0];
    let item = RuntimeScrollBox::new(node, Some(0), clip, port, reach, [true; 2]);
    let movers = vec![
        RuntimeMover::Transform(turned.unwrap()),
        RuntimeMover::Scroll(item.unwrap()),
    ];
    let boxes = RuntimeScrollBoxes::new(movers, [(node, 0)].into(), [(node, 1)].into());
    let page = RuntimePage::new([300.0, 900.0], [true; 2], [].into()).unwrap();
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = RuntimeRenderBox::new(node, port, RuntimePaint::None, 0);
    RuntimeRenderSnapshot::new(key, CssSize::new(300.0, 300.0).unwrap(), vec![item])
        .unwrap()
        .with_page(page.with_scroll_boxes(boxes.unwrap()))
        .with_texts_and_paint_commands(vec![], vec![RuntimePaintCommand::DrawBox { index: 0 }])
        .unwrap()
        .with_page_scale_transform(1.0, 1.0)
        .unwrap()
}

/// 옆으로 돌린 목록은 손가락을 옆으로 끌어야 움직이고, 뒤집은 목록은 반대로 움직인다. 자리와 끝은 화면의 방향으로 알린다.
#[test]
fn drags_follow_the_finger_in_turned_boxes() {
    let target = RuntimeScrollTarget::Box(NodeId::new(TARGET).unwrap());
    // 변환과, 상자가 움직이는 방향으로 끈 거리, 움직이지 않는 방향, 화면에서 잰 처음과 끝
    let cases = [
        (
            [0.0, 1.0, -1.0, 0.0],
            [60.0, 0.0],
            [-30, 0],
            [0, 9],
            [-200, 0],
            [0, 0],
        ),
        (
            [0.0, -1.0, 1.0, 0.0],
            [0.0, 90.0],
            [30, 0],
            [0, 9],
            [0, 0],
            [200, 0],
        ),
        (
            [1.0, 0.0, 0.0, -1.0],
            [0.0, 60.0],
            [0, -30],
            [9, 0],
            [0, -200],
            [0, 0],
        ),
        (
            [-1.0, 0.0, 0.0, 1.0],
            [90.0, 0.0],
            [0, 30],
            [9, 0],
            [0, 0],
            [0, 200],
        ),
    ];
    for (matrix, shift, delta, across, start, end) in cases {
        let mut scene = scene(matrix, shift);
        let at = |scene: &RuntimeRenderSnapshot, delta| scene.scroll_target_at(30.0, 30.0, delta);
        assert_eq!(at(&scene, delta), target, "{matrix:?}");
        assert_eq!(
            at(&scene, delta.map(|by: i32| -by)),
            RuntimeScrollTarget::Page
        );
        assert_eq!(at(&scene, across), RuntimeScrollTarget::Page);
        let state = scene.drag(target, delta).unwrap();
        assert_eq!(
            state,
            RuntimeScrollState {
                at: delta,
                start,
                end
            },
            "{matrix:?}"
        );
        assert_eq!(scene.scroll_state(target).unwrap().at, [0, 30]);
        // 끝을 넘지 않는다.
        scene.drag(target, delta.map(|by| by * 100));
        assert_eq!(scene.scroll_state(target).unwrap().at, [0, 200]);
    }
}

/// 두 배로 키운 목록은 끈 거리의 절반만 스크롤해야 손가락을 따라온다. 1픽셀보다 작은 나머지는 버리지 않는다.
#[test]
fn drags_are_measured_on_the_screen() {
    let target = RuntimeScrollTarget::Box(NodeId::new(TARGET).unwrap());
    let mut scene = scene([2.0, 0.0, 0.0, 2.0], [0.0; 2]);
    for _ in 0..60 {
        scene.drag(target, [0, 1]).unwrap();
    }
    assert_eq!(scene.scroll_state(target).unwrap().at, [0, 30]);
    let state = scene.scroll_state_on_screen(target).unwrap();
    assert_eq!((state.at, state.end), ([0, 60], [0, 400]));
    // 조금 기울인 목록은 세로로 끌면 그대로 움직인다.
    let (sin, cos) = 10_f64.to_radians().sin_cos();
    let mut leaning = self::scene([cos, sin, -sin, cos], [10.0, 0.0]);
    leaning.drag(target, [0, 40]).unwrap();
    assert_eq!(leaning.scroll_state(target).unwrap().at, [0, 40]);
}

/// 반 픽셀의 나머지는 움직이지 않은 축을 되돌리거나 새 위치에 영향을 주면 안 된다.
#[test]
fn fractional_drag_does_not_move_a_resting_axis() {
    let target = RuntimeScrollTarget::Box(NodeId::new(TARGET).unwrap());
    let mut scene = scene([2., 0., 0., 2.], [0.; 2]);
    let first = scene.drag(target, [0, 1]).unwrap();
    assert_eq!(first.at, [0, 2]);
    assert_eq!(scene.drag(target, [0, 0]), Some(first));
    assert_eq!(scene.drag(target, [4, 0]), Some(first));
    scene.set_scroll_px(target, [0, 40]);
    assert_eq!(scene.drag(target, [0, 1]).unwrap().at, [0, 82]);
}

/// 끝을 넘어 끈 나머지가 돌아올 때 첫 움직임을 가로채지 않는다.
#[test]
fn fractional_drag_stops_at_the_edge() {
    let target = RuntimeScrollTarget::Box(NodeId::new(TARGET).unwrap());
    let mut scene = scene([3., 0., 0., 3.], [0.; 2]);
    for (start, past, back, expected) in [(199, 4, -2, 199), (1, -4, 2, 1)] {
        scene.set_scroll_px(target, [0, start]);
        scene.drag(target, [0, past]).unwrap();
        scene.drag(target, [0, back]).unwrap();
        assert_eq!(scene.scroll_state(target).unwrap().at[1], expected);
    }
}
