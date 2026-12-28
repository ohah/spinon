use super::*;
use crate::runtime::{RuntimeGlyphBitmap, RuntimeRenderKey, RuntimeSrgbColor, RuntimeTextRect};
use crate::{CssClip, CssRect};
use spinon_core::{EnvironmentRevision, HostDocument, StyleRevision};

fn text(glyphs: Vec<RuntimeGlyphBitmap>, rects: Vec<RuntimeTextRect>) -> RuntimeRenderText {
    let document = HostDocument::new().unwrap().snapshot();
    let key = RuntimeRenderKey::new(
        document.generation(),
        document.document_revision(),
        document.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let text = RuntimeRenderText::new(
        NodeId::new(1).unwrap(),
        key,
        10.0,
        20.0,
        2.0,
        RuntimeSrgbColor::new(0.0, 0.0, 0.0, 0.0).unwrap(),
        CssClip::unconstrained(),
        glyphs,
    );
    text.unwrap().with_rects(rects).unwrap()
}

/// 글자는 자기 자리의 픽셀을 덮고, 겹친 글자는 합친 넓이만큼 덮는다. 글자의 색은 보지 않는다.
#[test]
fn glyphs_and_lines_cover_their_pixels() {
    // 배율이 2이므로 원점은 픽셀 (20, 40)에 있다.
    let glyph = |x| RuntimeGlyphBitmap::new(2, 1, x, 6, 1, -3, [255_u8, 128].into()).unwrap();
    let line = CssRect::new(0.0, 5.0, 3.0, 1.0).unwrap();
    let clear = RuntimeSrgbColor::new(0.0, 0.0, 0.0, 0.0).unwrap();
    let text = text(
        vec![glyph(0), glyph(1), glyph(8)],
        vec![RuntimeTextRect::new(line, clear, 0)],
    );
    let ink = RuntimeTextInk {
        owner: NodeId::new(7).unwrap(),
        glyphs: vec![0, 1],
        rects: vec![(0, 128)],
    };
    let mut mask = RuntimeInkMask::new([18, 40, 40, 60]).unwrap();
    mask.add_text(&text, &ink, [0; 2], [2.0; 2]);
    let row = |y: i32| -> Vec<i32> {
        let row = (19..27).map(|x| (mask.at([x, y]) * 255.0).round() as i32);
        row.collect()
    };
    // 첫 글자의 둘째 픽셀에 둘째 글자의 첫 픽셀이 겹친다. 셋째 글자는 넣지 않았다.
    assert_eq!(row(43), [0, 0, 255, 255, 128, 0, 0, 0]);
    assert_eq!(row(50), [0, 128, 128, 128, 128, 128, 128, 0]);
    assert_eq!(row(52), [0; 8]);
    assert_eq!(mask.at([5, 43]), 0.0);
    assert_eq!(mask.at([21, 90]), 0.0);

    // 옮긴 자리에서도 마스크를 벗어난 픽셀은 버린다.
    let mut moved = RuntimeInkMask::new([0, 0, 2, 4]).unwrap();
    moved.add_text(&text, &ink, [-21, -40], [2.0; 2]);
    assert_eq!(moved.coverage, [0, 0, 0, 0, 0, 0, 255, 255]);
    assert_eq!(RuntimeInkMask::new([3, 0, 3, 9]), None);
}

/// 반투명하게 덮은 두 글자는 남은 자리에만 더 덮는다.
#[test]
fn overlapping_coverage_never_exceeds_the_pixel() {
    let mut mask = RuntimeInkMask::new([0, 0, 1, 1]).unwrap();
    for (covered, expected) in [(128, 128), (128, 192), (255, 255), (40, 255)] {
        mask.add([0, 0], covered);
        assert_eq!(mask.coverage, [expected]);
    }
}

#[test]
fn rgba_ink_uses_only_alpha_and_checks_the_four_channel_size() {
    let rgba = |size, pixels| RuntimeGlyphBitmap::rgba(size, [0, 0], [0, 0], pixels);
    assert!(rgba([2, 1], [255; 2].into()).is_err());
    assert!(rgba([u32::MAX, u32::MAX], [255; 4].into()).is_err());
    let glyph = rgba([2, 1], [0, 0, 0, 184, 255, 255, 255, 0].into()).unwrap();
    let ink = RuntimeTextInk {
        owner: NodeId::new(1).unwrap(),
        glyphs: vec![0],
        rects: vec![],
    };
    let mut mask = RuntimeInkMask::new([20, 40, 22, 41]).unwrap();
    mask.add_text(&text(vec![glyph], vec![]), &ink, [0; 2], [2.0; 2]);
    assert_eq!(mask.coverage, [184, 0]);
}
