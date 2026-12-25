//! 스크롤한 문서에서 상자와 글이 놓이는 자리입니다.

use std::{borrow::Cow, collections::BTreeSet};

use spinon_core::NodeId;

use super::{
    CssClip, RuntimeMover, RuntimeOutline, RuntimeRenderBox, RuntimeRenderSnapshot,
    RuntimeRenderText, RuntimeRoundedMask, RuntimeScrollBoxes, RuntimeStickyBox,
    sticky_box::SUBPIXELS,
};

/// 요소의 상자나 글이 스크롤에 따라 놓이는 자리입니다.
///
/// 스크롤은 기기의 정수 픽셀만큼 움직이지만, 창의 가장자리에 붙은 상자는 소수의 자리에 놓일 수 있습니다. Chrome은 그
/// 자리를 픽셀에 맞춰 그리므로, 정수는 그린 그림을 옮기는 거리에 넣고 소수는 상자의 자리에 더합니다.
#[derive(Clone, Copy)]
pub struct RuntimeScrollPlace<'a> {
    scene: &'a RuntimeRenderSnapshot,
    is_fixed: bool,
    inside: Option<u32>,
}

/// 오른쪽과 아래로 옮길 1픽셀 미만의 거리입니다. 단위는 기기의 1/64픽셀입니다.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct RuntimeSubpixel([u8; 2]);

impl RuntimeSubpixel {
    fn new(units: [i64; 2]) -> Self {
        Self(units.map(|units| units.rem_euclid(SUBPIXELS as i64) as u8))
    }

    pub fn is_zero(self) -> bool {
        self == Self::default()
    }

    /// `scale`은 CSS 1px이 차지하는 픽셀 수입니다.
    pub fn css_px(self, scale: f64) -> [f64; 2] {
        self.0.map(|units| f64::from(units) / SUBPIXELS / scale)
    }
}

/// 왼쪽과 위로 옮긴 정수 거리(기기의 픽셀)와, 오른쪽과 아래로 더 옮길 거리입니다.
#[derive(Clone, Copy)]
struct Moved {
    scroll_px: [i32; 2],
    rest: RuntimeSubpixel,
    rest_css: [f32; 2],
}

impl<'a> RuntimeScrollPlace<'a> {
    /// 왼쪽과 위로 옮긴 거리(기기의 픽셀)입니다.
    pub fn scroll_px(self) -> [i32; 2] {
        self.moved(self.inside).scroll_px
    }

    fn moved(self, inside: Option<u32>) -> Moved {
        let scene = self.scene;
        let mut sum = Moved {
            scroll_px: self.page_px(),
            rest: RuntimeSubpixel::default(),
            rest_css: [0.0; 2],
        };
        let Some(boxes) = scene.scroll_boxes() else {
            return sum;
        };
        let mut shift = [0.0; 2];
        for index in boxes.chain(inside) {
            match &boxes.movers[index] {
                RuntimeMover::Scroll(_) => {
                    let own = scene.scroll.of(index);
                    sum.scroll_px = [0, 1].map(|axis| sum.scroll_px[axis] + own[axis]);
                }
                RuntimeMover::Sticky(item) => {
                    let own = self.sticky_shift_px(boxes, item);
                    shift = [0, 1].map(|axis| shift[axis] + own[axis]);
                }
            }
        }
        let units = shift.map(|shift| (shift * SUBPIXELS).round() as i64);
        for axis in 0..2 {
            sum.scroll_px[axis] -= units[axis].div_euclid(SUBPIXELS as i64) as i32;
        }
        sum.rest = RuntimeSubpixel::new(units);
        let rest = sum.rest.css_px(scene.physical_scale());
        sum.rest_css = rest.map(|edge| edge as f32);
        sum
    }

    /// 문서를 스크롤한 거리입니다. 화면에 고정한 요소는 움직이지 않습니다.
    fn page_px(self) -> [i32; 2] {
        match self.is_fixed {
            true => [0; 2],
            false => self.scene.scroll.page,
        }
    }

    /// 붙은 상자를 원래 자리에서 오른쪽과 아래로 옮길 거리(기기의 픽셀)입니다.
    fn sticky_shift_px(self, boxes: &RuntimeScrollBoxes, sticky: &RuntimeStickyBox) -> [f64; 2] {
        // 가장 가까운 스크롤 상자까지, 바깥에 있는 붙은 상자는 이 상자를 함께 옮긴다.
        let mut carried = [0.0; 2];
        let mut scroll = self.page_px();
        for index in boxes.chain(sticky.parent) {
            match &boxes.movers[index] {
                RuntimeMover::Scroll(_) => {
                    scroll = self.scene.scroll.of(index);
                    break;
                }
                RuntimeMover::Sticky(outer) => {
                    let shift = self.sticky_shift_px(boxes, outer);
                    carried = [0, 1].map(|axis| carried[axis] + shift[axis]);
                }
            }
        }
        let moved = [0, 1].map(|axis| f64::from(scroll[axis]) - carried[axis]);
        sticky.shift_px(moved, self.scene.physical_scale())
    }

    /// 이 자리를 담은 상자가 내용을 자르는 범위와, 그 범위를 왼쪽과 위로 옮긴 거리(기기의 픽셀)입니다. 안쪽 상자부터
    /// 놓입니다.
    pub fn ports(self) -> impl Iterator<Item = (CssClip, [i32; 2])> + 'a {
        let boxes = self.scene.scroll_boxes();
        let chain = boxes.into_iter().flat_map(move |boxes| {
            let chain = boxes.chain(self.inside);
            chain.map(|index| &boxes.movers[index])
        });
        chain.map(move |item| {
            let moved = self.moved(item.parent());
            (item.clip().moved_by(moved.rest_css), moved.scroll_px)
        })
    }

    /// 번호가 `clip`인 둥근 영역과 그 바깥 영역이 겹친 부분입니다. 스크롤하지 않은 문서의 픽셀로 나타냅니다.
    pub fn rounded_mask(self, clip: Option<u32>, scale: [f64; 2]) -> RuntimeRoundedMask {
        let own = self.scroll_px();
        self.scene.rounded_mask_at(clip, scale, |clip| {
            // 스크롤 상자의 둥근 모서리는 내용과 함께 움직이지 않는다.
            let moved = self.moved(clip.scroll_box());
            let shift = [0, 1].map(|axis| own[axis] - moved.scroll_px[axis]);
            (clip.moved_by(moved.rest_css), shift)
        })
    }

    /// 상자를 1픽셀 미만으로 더 옮긴 자리에 놓습니다.
    pub fn shown_box(self, item: &RuntimeRenderBox) -> RuntimeRenderBox {
        item.moved_by(self.moved(self.inside).rest_css)
    }

    /// 글을 1픽셀 미만으로 더 옮긴 자리에 놓습니다. 그 자리에 맞춰 그려 둔 글이 있으면 그 글을 씁니다.
    pub fn shown_text(self, text: &RuntimeRenderText) -> Cow<'_, RuntimeRenderText> {
        let moved = self.moved(self.inside);
        if moved.rest.is_zero() {
            return Cow::Borrowed(text);
        }
        let drawn = text.drawn_at(moved.rest).map(Cow::Borrowed);
        drawn.unwrap_or_else(|| Cow::Owned(text.moved_by(moved.rest_css)))
    }

    /// 이 자리에 놓인 것이 스크롤하면서 1픽셀 미만으로 더 옮겨질 수 있는 거리입니다. `scale`은 CSS 1px이 차지하는
    /// 픽셀 수입니다.
    ///
    /// 글자와 밑줄의 픽셀은 원점의 소수에 따라 달라지므로 이 거리마다 글을 따로 그려 둡니다. 붙은 상자가 여러 겹이면
    /// 앞의 것만 남깁니다.
    pub fn subpixels(self, scale: f64) -> Vec<RuntimeSubpixel> {
        const MOST: usize = 16;
        let Some(boxes) = self.scene.scroll_boxes() else {
            return Vec::new();
        };
        let [across, down] = [0, 1].map(|axis| rests(boxes, self.inside, axis, scale));
        let pairs = across
            .iter()
            .flat_map(|x| down.iter().map(|y| RuntimeSubpixel::new([*x, *y])));
        pairs.filter(|rest| !rest.is_zero()).take(MOST).collect()
    }

    /// 아우트라인을 1픽셀 미만으로 더 옮긴 자리에 놓습니다.
    pub fn shown_outline(self, outline: &RuntimeOutline) -> Cow<'_, RuntimeOutline> {
        let moved = self.moved(self.inside);
        match moved.rest.is_zero() {
            true => Cow::Borrowed(outline),
            false => Cow::Owned(outline.moved_by(moved.rest_css)),
        }
    }
}

/// 번호가 `inside`인 상자 안에서 한 축으로 옮긴 거리(1/64픽셀)의 1픽셀 미만으로 나올 수 있는 값입니다.
fn rests(
    boxes: &RuntimeScrollBoxes,
    inside: Option<u32>,
    axis: usize,
    scale: f64,
) -> BTreeSet<i64> {
    let mover = inside.and_then(|index| boxes.movers.get(index as usize));
    let sticky = match mover {
        Some(RuntimeMover::Sticky(sticky)) => sticky,
        Some(RuntimeMover::Scroll(item)) => return rests(boxes, item.parent(), axis, scale),
        None => return BTreeSet::from([0]),
    };
    let [stuck, pushed] = sticky.places(axis, scale);
    // 창에 붙으면 그 창의 안쪽에 있는 바깥 상자의 거리는 상관없다.
    let mut outside = boxes.chain(sticky.parent);
    let port = outside.find(|index| matches!(boxes.movers[*index], RuntimeMover::Scroll(_)));
    let beyond = port.and_then(|index| boxes.movers[index].parent());
    let sums = |outer: BTreeSet<i64>, own: Vec<i64>| {
        let sums = outer.into_iter().flat_map(move |outer| {
            let own = own.clone().into_iter();
            own.map(move |own| (outer + own).rem_euclid(SUBPIXELS as i64))
        });
        sums.collect::<Vec<_>>()
    };
    let mut found = sums(rests(boxes, sticky.parent, axis, scale), pushed);
    found.extend(sums(rests(boxes, beyond, axis, scale), stuck));
    found.into_iter().collect()
}

impl RuntimeRenderSnapshot {
    /// 이 요소의 상자가 놓이는 자리입니다. 이름 없는 글자 항목은 글자를 가진 요소의 내용과 함께 움직입니다.
    pub fn box_place(&self, node: NodeId) -> RuntimeScrollPlace<'_> {
        self.place(node, |boxes| boxes.frames.get(&node).copied())
    }

    /// 이 요소에 직접 놓인 글의 자리입니다.
    pub fn text_place(&self, owner: NodeId) -> RuntimeScrollPlace<'_> {
        self.place(owner, |boxes| boxes.contents.get(&owner).copied())
    }

    fn place(
        &self,
        node: NodeId,
        inside: impl Fn(&RuntimeScrollBoxes) -> Option<u32>,
    ) -> RuntimeScrollPlace<'_> {
        RuntimeScrollPlace {
            scene: self,
            is_fixed: self.page().is_none_or(|page| page.is_fixed(node)),
            inside: self.scroll_boxes().and_then(inside),
        }
    }
}
