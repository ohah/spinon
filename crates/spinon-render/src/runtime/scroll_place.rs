//! 스크롤한 문서에서 상자와 글이 놓이는 자리입니다.

use std::{borrow::Cow, collections::BTreeSet};

use spinon_core::NodeId;

use super::{
    CssClip, RuntimeMover, RuntimeOutline, RuntimePixelMap, RuntimeRenderBox,
    RuntimeRenderSnapshot, RuntimeRenderText, RuntimeRoundedMask, RuntimeScreenMask,
    RuntimeScrollBoxes, RuntimeStickyBox,
    rounded::Rounded,
    snap_edges,
    sticky_box::SUBPIXELS,
    transformed_box::{shared, whole_edges},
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
    /// 픽셀에 맞추기 전에 오른쪽과 아래로 더할 1픽셀 미만의 거리(CSS px)
    rest_css: [f32; 2],
    /// 픽셀에 맞춘 다음에 적용할 변환. 정수 픽셀만큼 옮기는 것뿐이면 `scroll_px`에 넣고 비워 둔다.
    map: Option<RuntimePixelMap>,
    /// 붙은 상자가 옮긴 거리의 1픽셀 미만인 부분. 이 거리마다 글을 따로 그려 둔다.
    stuck: RuntimeSubpixel,
}

impl Moved {
    fn map(&self) -> RuntimePixelMap {
        let shift = self.scroll_px.map(|px| -f64::from(px));
        self.map.unwrap_or(RuntimePixelMap::moved(shift))
    }
}

impl<'a> RuntimeScrollPlace<'a> {
    /// 왼쪽과 위로 옮긴 거리(기기의 픽셀)입니다. 변환한 자리에서는 0이고, 거리는 `map`에 들어 있습니다.
    pub fn scroll_px(self) -> [i32; 2] {
        self.moved(self.inside).scroll_px
    }

    /// 미리 그려 둔 글을 왼쪽과 위로 옮길 거리(기기의 픽셀)입니다.
    pub fn text_scroll_px(self) -> [i32; 2] {
        let moved = self.moved(self.inside);
        match moved.map {
            Some(map) => {
                let scale = self.scene.physical_scale();
                map.shift_from(self.still_moved(moved.stuck, scale).map())
            }
            None => moved.scroll_px,
        }
    }

    fn moved(self, inside: Option<u32>) -> Moved {
        let scene = self.scene;
        let mut sum = Moved {
            scroll_px: self.page_px(),
            rest_css: [0.0; 2],
            map: None,
            stuck: RuntimeSubpixel::default(),
        };
        let Some(boxes) = scene.scroll_boxes() else {
            return sum;
        };
        let is_transform = |index| matches!(boxes.movers[index], RuntimeMover::Transform(_));
        if boxes.chain(inside).any(is_transform) {
            return self.transformed(boxes, inside, None, scene.physical_scale());
        }
        let mut shift = [0.0; 2];
        for index in boxes.chain(inside) {
            match &boxes.movers[index] {
                RuntimeMover::Transform(_) => {}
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
        sum.stuck = RuntimeSubpixel::new(units);
        let rest = sum.stuck.css_px(scene.physical_scale());
        sum.rest_css = rest.map(|edge| edge as f32);
        sum
    }

    /// 변환한 상자가 든 사슬을 바깥에서 안으로 걸으며 자리를 구합니다. `still`이 있으면 스크롤하지 않은 문서에서 붙은 상자만
    /// 그만큼 옮긴 자리입니다.
    fn transformed(
        self,
        boxes: &RuntimeScrollBoxes,
        inside: Option<u32>,
        still: Option<RuntimeSubpixel>,
        scale: f64,
    ) -> Moved {
        let back = |by: [i32; 2]| {
            let by = if still.is_some() { [0; 2] } else { by };
            RuntimePixelMap::moved(by.map(|px| -f64::from(px)))
        };
        let mut map = back(self.page_px());
        // 붙은 상자가 옮긴 거리
        let mut stuck = [0.0; 2];
        // 바깥의 변환이 모두 정수 픽셀만큼 옮기는지 여부
        let mut is_whole = true;
        // 픽셀에 맞추기 전에 더할 거리
        let mut rest = [0.0; 2];
        let mut chain: Vec<_> = boxes.chain(inside).collect();
        chain.reverse();
        for index in chain {
            match &boxes.movers[index] {
                RuntimeMover::Scroll(item) => {
                    map = map.after(back(self.scene.scroll.of(index)));
                    // Chrome은 스크롤하는 내용을 층 하나에 그려서 가장 가까운 픽셀에 맞춰 놓는다.
                    if let Some(origin) = item.moving_origin_px(scale) {
                        map = map.snapped_at(origin);
                    }
                }
                RuntimeMover::Sticky(item) => {
                    let own = match still {
                        // 어느 상자가 옮겼는지는 결과에 영향을 주지 않으므로 처음 만난 상자에 모두 준다.
                        Some(still) if stuck == [0.0; 2] => still.css_px(1.0),
                        Some(_) => [0.0; 2],
                        None => self.sticky_shift_px(boxes, item),
                    };
                    stuck = [0, 1].map(|axis| stuck[axis] + own[axis]);
                    rest = [0, 1].map(|axis| rest[axis] + own[axis]);
                }
                RuntimeMover::Transform(item) => {
                    let (own, left) = item.pixel_map(rest, scale);
                    map = map.after(own);
                    is_whole &= map.whole_shift().is_some();
                    rest = left;
                }
            }
        }
        // 소수 오차로 정수 바로 아래에 놓인 거리는 다음 정수로 본다.
        let whole = rest.map(|rest| (rest + 1.0 / 1024.0).floor());
        map = map.after(RuntimePixelMap::moved(whole));
        let rest = [0, 1].map(|axis| (rest[axis] - whole[axis]).max(0.0) / scale);
        let shift = map.whole_shift().filter(|_| is_whole);
        Moved {
            scroll_px: shift.unwrap_or_default().map(|px| -px),
            rest_css: rest.map(|edge| edge as f32),
            map: shift.is_none().then_some(map),
            stuck: RuntimeSubpixel::new(stuck.map(|px| (px * SUBPIXELS).round() as i64)),
        }
    }

    /// 스크롤하지 않은 문서에서 붙은 상자가 `stuck`만큼 옮겼을 때, 픽셀에 맞추기 전에 더할 거리(CSS px)와 맞춘 다음에 적용할
    /// 변환입니다. 글은 이 자리에 맞춰 미리 그려 둡니다. `scale`은 CSS 1px이 차지하는 픽셀 수입니다.
    pub fn still(self, stuck: RuntimeSubpixel, scale: f64) -> ([f32; 2], Option<RuntimePixelMap>) {
        let moved = self.still_moved(stuck, scale);
        (moved.rest_css, moved.map)
    }

    fn still_moved(self, stuck: RuntimeSubpixel, scale: f64) -> Moved {
        let boxes = self.scene.scroll_boxes();
        let transformed = boxes.filter(|boxes| {
            let mut chain = boxes.chain(self.inside);
            chain.any(|index| matches!(boxes.movers[index], RuntimeMover::Transform(_)))
        });
        match transformed {
            Some(boxes) => self.transformed(boxes, self.inside, Some(stuck), scale),
            None => Moved {
                scroll_px: [0; 2],
                rest_css: stuck.css_px(scale).map(|px| px as f32),
                map: None,
                stuck,
            },
        }
    }

    /// 픽셀에 맞춘 다음에 적용할 변환입니다. 화면의 픽셀로 옮기며 스크롤한 거리까지 들어 있습니다. 정수 픽셀만큼 옮기는
    /// 것뿐이면 `scroll_px`에 들어 있고 여기에는 없습니다.
    pub fn map(self) -> Option<RuntimePixelMap> {
        self.moved(self.inside).map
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
                RuntimeMover::Transform(_) => {}
            }
        }
        let moved = [0, 1].map(|axis| f64::from(scroll[axis]) - carried[axis]);
        sticky.shift_px(moved, self.scene.physical_scale())
    }

    /// 이 자리를 담은 상자가 내용을 자르는 범위와, 그 범위를 왼쪽과 위로 옮긴 거리(기기의 픽셀)입니다. 안쪽 상자부터
    /// 놓입니다.
    pub fn ports(self) -> impl Iterator<Item = (CssClip, [i32; 2])> + 'a {
        // 변환한 자리에서는 `screen_mask`가 창까지 담는다.
        let boxes = self.scene.scroll_boxes().filter(|_| self.map().is_none());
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

    /// 변환한 자리에 그리는 것이 보이는 영역입니다. 화면의 픽셀로 나타냅니다. `area`는 `shown_box`처럼 1픽셀 미만으로
    /// 더 옮긴 자리의 직사각형 범위이고 `clip`은 둥근 영역의 번호입니다. 바깥에 있는 스크롤 상자의 창까지 담습니다.
    pub fn screen_mask(
        self,
        area: CssClip,
        clip: Option<u32>,
        scale: [f64; 2],
    ) -> RuntimeScreenMask {
        let mut mask = RuntimeScreenMask::default();
        if !self.moved(self.inside).map().is_upright() {
            // 돌리거나 기울인 모양은 줄마다 세므로 화면 밖은 세지 않는다.
            let viewport = self.scene.viewport_css_px;
            let size = [viewport.width(), viewport.height()].map(f64::from);
            let [right, bottom] = [0, 1].map(|axis| (size[axis] * scale[axis]).ceil());
            mask.keep_rect([0.0, 0.0, right, bottom]);
        }
        let mut keep = |area: CssClip, moved: &Moved, is_layer: bool| {
            if let Some(edges) = area.edges_px(scale) {
                let map = moved.map();
                let edges = snap_edges(edges);
                if !map.is_upright() {
                    mask.keep_shape(Rounded::of(edges, Default::default()), map);
                    return;
                }
                let edges = map.edges(edges.map(f64::from));
                mask.keep_rect(match is_layer && map.only_moves() {
                    true => whole_edges(edges).map(f64::from),
                    false => edges,
                });
            }
        };
        keep(area, &self.moved(self.inside), false);
        let boxes = self.scene.scroll_boxes().into_iter();
        for item in boxes.flat_map(|boxes| {
            let chain = boxes.chain(self.inside);
            chain.map(|index| &boxes.movers[index])
        }) {
            let moved = self.moved(item.parent());
            // 스크롤하는 내용을 담은 층은 옮기기만 했으면 조금이라도 걸친 픽셀까지 그린다.
            let is_layer = matches!(item, RuntimeMover::Scroll(item) if item.moving_origin_px(scale[0]).is_some());
            keep(item.clip().moved_by(moved.rest_css), &moved, is_layer);
        }
        for clip in self.scene.rounded_clips(clip) {
            let moved = self.moved(clip.scroll_box());
            let shape = clip.moved_by(moved.rest_css).shape(scale);
            mask.keep_shape(shape, moved.map());
        }
        mask
    }

    /// `node`가 옮기기만 한 스크롤 상자이면, 스크롤하는 내용을 담은 층이 창 안에서 보이는 자리입니다.
    pub(super) fn layer_window(self, node: NodeId, scale: f64) -> Option<[f64; 4]> {
        let outside = self.map().filter(|map| map.only_moves())?;
        let (index, [window, content]) = self.scene.scroll_boxes()?.layer_of(node, scale)?;
        let window = whole_edges(outside.edges(window)).map(f64::from);
        let content = self.moved(Some(index)).map().edges(content);
        Some(shared(window, content))
    }

    /// 그릴 면적이 없는 상자에도 같은 스크롤 소수 위치를 적용합니다.
    pub fn shown_rect(self, rect: crate::CssRect) -> crate::CssRect {
        super::moved_rect(rect, self.moved(self.inside).rest_css)
    }

    /// 상자를 1픽셀 미만으로 더 옮긴 자리에 놓습니다.
    pub fn shown_box(self, item: &RuntimeRenderBox) -> RuntimeRenderBox {
        item.moved_by(self.moved(self.inside).rest_css)
    }

    /// 글을 1픽셀 미만으로 더 옮긴 자리에 놓습니다. 그 자리에 맞춰 그려 둔 글이 있으면 그 글을 씁니다.
    pub fn shown_text(self, text: &RuntimeRenderText) -> Cow<'_, RuntimeRenderText> {
        let moved = self.moved(self.inside);
        if moved.stuck.is_zero() {
            return Cow::Borrowed(text);
        }
        let drawn = text.drawn_at(moved.stuck).map(Cow::Borrowed);
        drawn.unwrap_or_else(|| Cow::Owned(text.moved_by(moved.rest_css)))
    }

    /// 글을 자르는 직사각형 범위와 둥근 영역입니다. 변환한 자리에서는 둥근 영역에 모두 담습니다.
    pub fn text_clip(
        self,
        text: &RuntimeRenderText,
        scale: [f64; 2],
    ) -> (CssClip, RuntimeRoundedMask) {
        let (area, clip) = (text.clip_css_px(), text.rounded_clip());
        if self.map().is_none() {
            return (area, self.rounded_mask(clip, scale));
        }
        let area = area.moved_by(self.moved(self.inside).rest_css);
        let mask = self.screen_mask(area, clip, scale);
        (CssClip::unconstrained(), mask.moved(self.text_scroll_px()))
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
        match moved.rest_css == [0.0; 2] {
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
        Some(item) => return rests(boxes, item.parent(), axis, scale),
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
