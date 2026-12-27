//! 앱이 읽는 스크롤 상태와 그리기에 쓰는 상자의 자리를 함께 검사합니다.

use super::{PresentationScenes, empty_scene};
use spinon_core::NodeId;
use spinon_render::{
    CssClip, CssRect, CssSize, RuntimeMover, RuntimePage, RuntimePaint, RuntimePaintCommand,
    RuntimeRenderBox, RuntimeRenderSnapshot, RuntimeScrollBox, RuntimeScrollBoxes,
    RuntimeScrollTarget, RuntimeTransformedBox,
};

/// 두 배로 키워 90도 돌린 목록입니다. 화면에서 왼쪽으로 2픽셀은 목록 안에서 아래로 1픽셀입니다.
#[test]
fn turned_scroll_reports_screen_coordinates_and_keeps_local_offsets() {
    let node = NodeId::new(7).unwrap();
    let clip = CssClip::unconstrained();
    let port = CssRect::new(0., 0., 90., 60.).unwrap();
    let map =
        RuntimeTransformedBox::new(None, clip, [0.; 2], [0., 2., -2., 0.], [120., 0.]).unwrap();
    let scroll =
        RuntimeScrollBox::new(node, Some(0), clip, port, [0., 0., 190., 260.], [true; 2]).unwrap();
    let movers = vec![RuntimeMover::Transform(map), RuntimeMover::Scroll(scroll)];
    let boxes = RuntimeScrollBoxes::new(movers, [(node, 0)].into(), [(node, 1)].into()).unwrap();
    let page = RuntimePage::new([300., 900.], [true; 2], [].into()).unwrap();
    let item = RuntimeRenderBox::new(node, port, RuntimePaint::None, 0);
    let scene = RuntimeRenderSnapshot::new(
        empty_scene().key(),
        CssSize::new(300., 300.).unwrap(),
        vec![item],
    )
    .unwrap()
    .with_page(page.with_scroll_boxes(boxes))
    .with_texts_and_paint_commands(vec![], vec![RuntimePaintCommand::DrawBox { index: 0 }])
    .unwrap()
    .with_page_scale_transform(1., 1.)
    .unwrap();
    let presentation = PresentationScenes::new();
    let sequence = presentation.invalidate().unwrap();
    assert!(presentation.publish(sequence, scene));
    let state = presentation.scroll_target_at([30., 30.], [-1, 0]).unwrap();
    assert_eq!(state.target, 7);
    assert_eq!(
        [state.start_x, state.start_y, state.end_x, state.end_y],
        [-400, 0, 0, 200]
    );
    for (by, expected) in [
        ([-1, 0], [-2, 0]),
        ([0, 0], [-2, 0]),
        ([0, 8], [-2, 8]),
        ([-1, 0], [-2, 8]),
        ([-12, 2], [-14, 10]),
    ] {
        let state = presentation.scroll_by(7, by).unwrap();
        assert_eq!([state.x, state.y], expected);
    }
    let (_, scene) = presentation.lock_current();
    let snapshot = &scene.as_ref().unwrap().snapshot;
    assert_eq!(
        snapshot
            .scroll_state(RuntimeScrollTarget::Box(node))
            .unwrap()
            .at,
        [5, 7]
    );
    assert_eq!(snapshot.page_scroll_px(), [0, 0]);
}
