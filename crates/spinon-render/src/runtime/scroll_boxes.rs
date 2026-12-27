//! 문서 안에서 내용을 움직이는 상자입니다. 내용을 스크롤하는 상자와, 스크롤해도 창의 가장자리에 붙어 있는 상자가 있습니다.
//!
//! 상자를 스크롤해도 다시 배치하지 않습니다. 상자 안의 그림을 기기의 정수 픽셀만큼 옮겨 그리고, 상자의 창 밖으로 나간
//! 부분을 자릅니다.

use std::{collections::BTreeMap, sync::Arc};

use spinon_core::NodeId;

use super::{
    CssClip, CssRect, RuntimePixelMap, RuntimeRenderError, RuntimeRenderSnapshot, RuntimeStickyBox,
    RuntimeTransformedBox, snap_to_pixel,
};

/// 내용을 스크롤하는 상자 하나입니다. 좌표는 모두 스크롤하지 않았을 때 문서의 CSS px입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeScrollBox {
    node: NodeId,
    parent: Option<u32>,
    clip: CssClip,
    port: CssRect,
    reach: [f32; 4],
    is_scrollable: [bool; 2],
    is_contained: [bool; 2],
    is_round: bool,
}

impl RuntimeScrollBox {
    /// `port`는 테두리의 안쪽이고, `reach`는 스크롤해서 볼 수 있는 왼쪽, 위, 오른쪽, 아래 끝입니다. `clip`은 상자를
    /// 담은 좌표에서 내용을 자르는 범위입니다. `parent`는 이 상자를 함께 움직이는 바깥 스크롤 상자의 번호이고,
    /// `is_scrollable`은 손가락으로 움직일 수 있는 축입니다.
    pub fn new(
        node: NodeId,
        parent: Option<u32>,
        clip: CssClip,
        port: CssRect,
        reach: [f32; 4],
        is_scrollable: [bool; 2],
    ) -> Result<Self, RuntimeRenderError> {
        if !reach.iter().all(|edge| edge.is_finite()) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            node,
            parent,
            clip,
            port,
            reach,
            is_scrollable,
            is_contained: [false; 2],
            is_round: false,
        })
    }

    /// 끝까지 움직였을 때 바깥 상자를 움직이지 않는 축을 정합니다. CSS의 `overscroll-behavior`입니다.
    pub const fn with_containment(mut self, is_contained: [bool; 2]) -> Self {
        self.is_contained = is_contained;
        self
    }

    /// 창의 모서리가 둥근지 여부를 정합니다.
    pub const fn with_round_window(mut self, is_round: bool) -> Self {
        self.is_round = is_round;
        self
    }

    pub(super) const fn is_round(&self) -> bool {
        self.is_round
    }

    pub const fn node_id(&self) -> NodeId {
        self.node
    }

    /// 테두리의 안쪽입니다.
    pub const fn port_css_px(&self) -> CssRect {
        self.port
    }

    /// 스크롤해서 볼 수 있는 왼쪽, 위, 오른쪽, 아래 끝(CSS px)입니다.
    pub const fn reach_css_px(&self) -> [f32; 4] {
        self.reach
    }

    pub const fn is_scrollable(&self) -> [bool; 2] {
        self.is_scrollable
    }

    /// 손가락으로 움직일 내용이 있으면, 픽셀에 맞춘 창의 왼쪽 위 귀퉁이(기기의 픽셀)입니다.
    pub(super) fn moving_origin_px(&self, scale: f64) -> Option<[f64; 2]> {
        let ends = self.ends_px(scale);
        let is_moving = (0..2).any(|axis| self.is_scrollable[axis] && ends[axis] != [0; 2]);
        let origin = [self.port.x(), self.port.y()];
        is_moving.then(|| origin.map(|css| f64::from(snap_to_pixel(f64::from(css) * scale))))
    }

    /// 처음 자리에서 왼쪽과 위로, 오른쪽과 아래로 움직일 수 있는 거리(기기의 픽셀)입니다.
    ///
    /// Chrome처럼 내용과 창의 크기를 따로 반올림합니다. 상자가 놓인 자리와는 관계없습니다. 내용이 왼쪽이나 위로 넘치면
    /// 그쪽 끝은 내림으로 정하므로, 소수 픽셀이 남으면 반대쪽으로 1픽셀 더 움직일 수 있습니다.
    fn ends_px(&self, scale: f64) -> [[i32; 2]; 2] {
        // Blink는 크기를 1/64픽셀 단위로 다룬다.
        let units = |css: f64| (css * scale * 64.0).round() / 64.0;
        let start = [self.port.x(), self.port.y()].map(f64::from);
        let size = [self.port.width(), self.port.height()].map(f64::from);
        [0, 1].map(|axis| {
            let [from, to] = [self.reach[axis], self.reach[axis + 2]].map(f64::from);
            let hidden = snap_to_pixel(units(to - from)) - snap_to_pixel(units(size[axis]));
            let before = units(start[axis] - from).floor().max(0.0) as i32;
            [-before, (hidden - before).max(0)]
        })
    }
}

/// 자신에게 담긴 내용을 움직이는 상자입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeMover {
    Scroll(RuntimeScrollBox),
    Sticky(RuntimeStickyBox),
    Transform(RuntimeTransformedBox),
}

impl RuntimeMover {
    pub(super) fn parent(&self) -> Option<u32> {
        match self {
            Self::Scroll(item) => item.parent,
            Self::Sticky(item) => item.parent,
            Self::Transform(item) => item.parent,
        }
    }

    pub(super) fn clip(&self) -> CssClip {
        match self {
            Self::Scroll(item) => item.clip,
            Self::Sticky(item) => item.clip,
            Self::Transform(item) => item.clip,
        }
    }

    fn scroll_box(&self) -> Option<&RuntimeScrollBox> {
        match self {
            Self::Scroll(item) => Some(item),
            Self::Sticky(_) | Self::Transform(_) => None,
        }
    }
}

/// 문서에서 내용을 움직이는 상자와, 상자마다 함께 움직이는 요소입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuntimeScrollBoxes {
    /// 바깥 상자가 안쪽 상자보다 앞에 있다.
    pub(super) movers: Vec<RuntimeMover>,
    /// 요소의 상자를 움직이는 가장 안쪽 상자의 번호
    pub(super) frames: BTreeMap<NodeId, u32>,
    /// 요소에 직접 놓인 글을 움직이는 가장 안쪽 상자의 번호
    pub(super) contents: BTreeMap<NodeId, u32>,
}

impl RuntimeScrollBoxes {
    pub fn new(
        movers: Vec<RuntimeMover>,
        frames: BTreeMap<NodeId, u32>,
        contents: BTreeMap<NodeId, u32>,
    ) -> Result<Self, RuntimeRenderError> {
        let is_known = |index: &u32, end: usize| (*index as usize) < end;
        let mut parents = movers.iter().map(RuntimeMover::parent).enumerate();
        let is_ordered =
            parents.all(|(index, parent)| parent.is_none_or(|parent| is_known(&parent, index)));
        let mut inside = frames.values().chain(contents.values());
        if !is_ordered || !inside.all(|index| is_known(index, movers.len())) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            movers,
            frames,
            contents,
        })
    }

    /// 사용자가 움직일 수 있는 스크롤 상자입니다.
    pub fn boxes(&self) -> impl Iterator<Item = &RuntimeScrollBox> {
        let boxes = self.movers.iter().filter_map(RuntimeMover::scroll_box);
        boxes.filter(|item| item.is_scrollable != [false; 2])
    }

    fn find(&self, node: NodeId) -> Option<(usize, &RuntimeScrollBox)> {
        let movers = self.movers.iter().enumerate();
        let mut boxes = movers.filter_map(|(index, item)| Some((index, item.scroll_box()?)));
        boxes.find(|(_, item)| item.node == node)
    }

    /// 내용이 층 하나에 담겨 스크롤하고 창의 모서리가 각진 상자의 번호와, 픽셀에 맞춘 창과 내용의 끝입니다.
    pub(super) fn layer_of(&self, node: NodeId, scale: f64) -> Option<(u32, [[f64; 4]; 2])> {
        let (index, item) = self.find(node)?;
        item.moving_origin_px(scale).filter(|_| !item.is_round())?;
        let port = item.port;
        let end = [port.x() + port.width(), port.y() + port.height()];
        let window = [port.x(), port.y(), end[0], end[1]];
        let edges = [window, item.reach]
            .map(|edges| edges.map(|css| f64::from(snap_to_pixel(f64::from(css) * scale))));
        Some((u32::try_from(index).ok()?, edges))
    }

    /// 번호가 `inside`인 상자부터 바깥으로 이어지는 상자의 번호입니다.
    pub(super) fn chain(&self, inside: Option<u32>) -> impl Iterator<Item = usize> + '_ {
        let next = |index: &usize| self.movers[*index].parent().map(|parent| parent as usize);
        std::iter::successors(inside.map(|index| index as usize), next)
    }
}

/// 문서와 스크롤 상자를 왼쪽과 위로 옮긴 거리(기기의 픽셀)입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ScrollPositions {
    pub(super) page: [i32; 2],
    /// 스크롤 상자마다 옮긴 거리. 비어 있으면 모두 처음 자리에 있다. 붙은 상자의 자리는 쓰지 않는다.
    boxes: Arc<[[i32; 2]]>,
    /// 변환한 상자를 끌고 남은 1픽셀보다 작은 거리
    left: Option<(RuntimeScrollTarget, [f64; 2])>,
}

impl ScrollPositions {
    pub(super) fn of(&self, index: usize) -> [i32; 2] {
        self.boxes.get(index).copied().unwrap_or_default()
    }
}

/// 손가락으로 움직이는 대상입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeScrollTarget {
    Page,
    Box(NodeId),
}

/// 스크롤한 자리와 움직일 수 있는 끝(기기의 픽셀)입니다. 사용자가 움직일 수 없는 축의 끝은 지금 자리입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RuntimeScrollState {
    pub at: [i32; 2],
    pub start: [i32; 2],
    pub end: [i32; 2],
}

/// 화면에서 움직인 거리를 변환한 스크롤 상자의 방향으로 바꾸는 방법입니다.
///
/// 비스듬히 돌린 상자에서는 두 축의 끝을 따로 정할 수 없으므로 가장 가까운 직각의 방향으로 봅니다.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Heading {
    /// 화면에서 가로로 움직이면 상자가 세로로 스크롤하는지 여부
    swaps: bool,
    /// 상자의 축마다, 1픽셀이 화면에서 차지하는 길이. 방향이 반대이면 음수이다.
    steps: [f64; 2],
}

impl Heading {
    /// 넓이가 0이거나 옮기기만 했으면 없습니다.
    fn new(map: RuntimePixelMap) -> Option<Self> {
        if map.only_moves() || map.back().is_none() {
            return None;
        }
        let [a, b, c, d, ..] = map.values();
        let swaps = b.abs() + c.abs() > a.abs() + d.abs();
        let toward = if swaps { [b, c] } else { [a, d] };
        let lengths = [a.hypot(b), c.hypot(d)];
        Some(Self {
            swaps,
            steps: [0, 1].map(|axis| lengths[axis].copysign(toward[axis])),
        })
    }

    fn swapped<T: Copy>(self, [x, y]: [T; 2]) -> [T; 2] {
        if self.swaps { [y, x] } else { [x, y] }
    }

    /// 화면에서 잰 거리를 상자에서 잰 거리로 바꿉니다.
    fn inward(self, delta: [f64; 2]) -> [f64; 2] {
        let delta = self.swapped(delta);
        [0, 1].map(|axis| delta[axis] / self.steps[axis])
    }

    /// 상자에서 스크롤한 자리와 끝을 화면에서 잰 것으로 바꿉니다.
    fn outward(self, state: RuntimeScrollState) -> RuntimeScrollState {
        let on_screen = |at: [i32; 2]| {
            self.swapped([0, 1].map(|axis| (f64::from(at[axis]) * self.steps[axis]).round() as i32))
        };
        let (start, end) = (on_screen(state.start), on_screen(state.end));
        RuntimeScrollState {
            at: on_screen(state.at),
            start: [0, 1].map(|axis| start[axis].min(end[axis])),
            end: [0, 1].map(|axis| start[axis].max(end[axis])),
        }
    }
}

impl RuntimeRenderSnapshot {
    pub fn scroll_boxes(&self) -> Option<&RuntimeScrollBoxes> {
        self.page().map(|page| page.scroll_boxes())
    }

    /// 화면의 점(CSS px)에서 손가락을 움직이기 시작했을 때 스크롤할 대상입니다. `delta`는 내용을 왼쪽과 위로 옮기려는
    /// 거리입니다.
    ///
    /// Chrome처럼 점에 있는 상자부터 바깥으로 가면서, 그 방향으로 더 움직일 수 있는 첫 상자를 고릅니다. 바깥으로 넘기지
    /// 않는 상자를 만나면 끝에 있어도 그 상자에서 멈춥니다. 손가락을 뗄 때까지 대상을 바꾸지 않습니다.
    pub fn scroll_target_at(&self, x: f32, y: f32, delta: [i32; 2]) -> RuntimeScrollTarget {
        let Some(boxes) = self.scroll_boxes().filter(|boxes| !boxes.movers.is_empty()) else {
            return RuntimeScrollTarget::Page;
        };
        let hit = self.hit_test_css_point(x, y).map(|item| item.node_id());
        // 스크롤 상자를 누르면 그 상자부터 본다.
        let inside = hit.and_then(|node| {
            let own = boxes
                .find(node)
                .and_then(|(index, _)| u32::try_from(index).ok());
            own.or_else(|| boxes.frames.get(&node).copied())
        });
        let chain = boxes.chain(inside);
        let mut chain = chain.filter_map(|index| boxes.movers[index].scroll_box());
        let target = chain.find(|item| {
            let state = self.scroll_state(RuntimeScrollTarget::Box(item.node));
            let delta = match self.heading(RuntimeScrollTarget::Box(item.node)) {
                Some(heading) => {
                    let toward = heading.inward(delta.map(f64::from));
                    toward.map(|by| if by == 0.0 { 0 } else { by.signum() as i32 })
                }
                None => delta,
            };
            let stops = (0..2).any(|axis| delta[axis] != 0 && item.is_contained[axis]);
            stops || state.is_some_and(|state| state.can_move(delta))
        });
        target.map_or(RuntimeScrollTarget::Page, |item| {
            RuntimeScrollTarget::Box(item.node)
        })
    }

    /// 대상을 스크롤한 자리입니다. 문서에 없는 상자이면 `None`입니다.
    pub fn scroll_state(&self, target: RuntimeScrollTarget) -> Option<RuntimeScrollState> {
        let (at, ends, is_scrollable) = match target {
            RuntimeScrollTarget::Page => {
                let ends = self.page_scroll_limit_px().map(|end| [0, end]);
                (self.scroll.page, ends, self.page()?.is_scrollable())
            }
            RuntimeScrollTarget::Box(node) => {
                let boxes = self.scroll_boxes()?;
                let (index, item) = boxes.find(node)?;
                let ends = item.ends_px(self.physical_scale());
                (self.scroll.of(index), ends, item.is_scrollable)
            }
        };
        let end_at = |side: usize| {
            [0, 1].map(|axis| match is_scrollable[axis] {
                true => ends[axis][side],
                false => at[axis],
            })
        };
        Some(RuntimeScrollState {
            at,
            start: end_at(0),
            end: end_at(1),
        })
    }

    /// 변환한 상자이면, 화면에서 움직인 거리를 상자의 방향으로 바꾸는 방법입니다.
    fn heading(&self, target: RuntimeScrollTarget) -> Option<Heading> {
        let RuntimeScrollTarget::Box(node) = target else {
            return None;
        };
        self.scroll_boxes()?.find(node)?;
        Heading::new(self.box_place(node).map()?)
    }

    /// 대상을 스크롤한 자리와 끝을 화면의 방향과 크기로 잰 것입니다. 문서에 없는 상자이면 `None`입니다.
    pub fn scroll_state_on_screen(
        &self,
        target: RuntimeScrollTarget,
    ) -> Option<RuntimeScrollState> {
        let state = self.scroll_state(target)?;
        let heading = self.heading(target);
        Some(heading.map_or(state, |heading| heading.outward(state)))
    }

    /// 사용자가 화면에서 끈 만큼 대상을 옮기고, 옮긴 뒤의 자리와 끝을 화면의 방향으로 돌려줍니다. 돌리거나 키운 상자에서는
    /// 끈 방향과 거리를 상자의 것으로 바꾸고, 1픽셀보다 작은 나머지는 다음에 끌 때 더합니다.
    pub fn drag(
        &mut self,
        target: RuntimeScrollTarget,
        delta: [i32; 2],
    ) -> Option<RuntimeScrollState> {
        let Some(heading) = self.heading(target) else {
            return self.scroll_by(target, delta);
        };
        let left = self.scroll.left.filter(|(of, _)| *of == target);
        let left = left.map_or([0.0; 2], |(_, left)| left);
        let state = self.scroll_state(target)?;
        let toward = heading.inward(delta.map(f64::from));
        // 이동량을 반올림하면 반 픽셀의 나머지가 다음 입력에서 움직이지 않은 축을 되돌릴 수 있다.
        // 끝을 넘긴 거리도 다음 입력에 남지 않도록 먼저 위치를 제한한다.
        let exact = [0, 1].map(|axis| {
            let position = f64::from(state.at[axis]) + left[axis] + toward[axis];
            position.clamp(f64::from(state.start[axis]), f64::from(state.end[axis]))
        });
        let at = exact.map(|px| px.round() as i32);
        if at != state.at {
            self.set_scroll_px(target, at);
        }
        let rest = [0, 1].map(|axis| exact[axis] - f64::from(at[axis]));
        self.scroll.left = Some((target, rest));
        Some(heading.outward(RuntimeScrollState { at, ..state }))
    }

    /// 사용자가 끈 만큼 대상을 옮깁니다. 끝을 넘지 않습니다.
    pub fn scroll_by(
        &mut self,
        target: RuntimeScrollTarget,
        delta: [i32; 2],
    ) -> Option<RuntimeScrollState> {
        let state = self.scroll_state(target)?;
        let at = state.moved(delta);
        if at != state.at {
            self.set_scroll_px(target, at);
        }
        Some(RuntimeScrollState { at, ..state })
    }

    /// 대상을 이 자리로 옮깁니다. 움직일 수 있는 범위를 넘으면 끝에 맞춥니다.
    pub fn set_scroll_px(&mut self, target: RuntimeScrollTarget, at: [i32; 2]) {
        let RuntimeScrollTarget::Box(node) = target else {
            self.set_page_scroll_px(at);
            return;
        };
        let scale = self.physical_scale();
        let Some(boxes) = self.scroll_boxes() else {
            return;
        };
        let Some((index, item)) = boxes.find(node) else {
            return;
        };
        let ends = item.ends_px(scale);
        let mut positions = self.scroll.boxes.to_vec();
        positions.resize(boxes.movers.len(), [0; 2]);
        positions[index] = [0, 1].map(|axis| at[axis].clamp(ends[axis][0], ends[axis][1]));
        self.scroll.left = None;
        self.scroll.boxes = positions.into();
    }

    /// 앞의 장면에서 스크롤한 자리를 이어받습니다. 상자는 요소로 찾습니다.
    pub fn keep_scroll_from(&mut self, previous: &Self) {
        self.set_page_scroll_px(previous.scroll.page);
        let boxes = previous.scroll_boxes().into_iter();
        for item in boxes.flat_map(RuntimeScrollBoxes::boxes) {
            let target = RuntimeScrollTarget::Box(item.node);
            let at = previous.scroll_state(target).map(|state| state.at);
            if let Some(at) = at.filter(|at| *at != [0; 2]) {
                self.set_scroll_px(target, at);
            }
        }
    }
}

impl RuntimeScrollState {
    /// 이만큼 옮긴 자리입니다. 끝을 넘지 않습니다.
    pub fn moved(&self, delta: [i32; 2]) -> [i32; 2] {
        [0, 1].map(|axis| {
            let moved = self.at[axis].saturating_add(delta[axis]);
            moved.min(self.end[axis]).max(self.start[axis])
        })
    }

    /// 이 방향으로 더 움직일 수 있는지 여부입니다.
    fn can_move(&self, delta: [i32; 2]) -> bool {
        (0..2).any(|axis| match delta[axis] {
            0 => false,
            delta if delta < 0 => self.at[axis] > self.start[axis],
            _ => self.at[axis] < self.end[axis],
        })
    }
}

#[cfg(test)]
#[path = "scroll_boxes_tests.rs"]
mod tests;
