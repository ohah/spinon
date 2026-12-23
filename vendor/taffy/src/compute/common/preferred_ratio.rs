//! 교체 요소가 아닌 상자의 `aspect-ratio`
//!
//! 너비와 높이 가운데 하나가 정해지면 나머지를 비율로 구한다. 높이를 비율로 구할 때는 내용이 넘치지
//! 않도록 내용의 높이까지 늘린다.
//! <https://drafts.csswg.org/css-sizing-4/#aspect-ratio>
use crate::geometry::Size;
#[cfg(feature = "grid")]
use crate::style::{AlignItemsKeyword, Dimension};
use crate::style::{AvailableSpace, BoxSizing, CoreStyle, PreferredRatio};
use crate::tree::{
    LayoutInput, LayoutOutput, LayoutPartialTree, LayoutPartialTreeExt, NodeId, RequestedAxis,
    RunMode, SizingMode,
};
use crate::util::{MaybeMath, MaybeResolve, ResolveOrZero};

/// 비율을 적용할 상자의 안쪽 여백과 테두리까지 반영한 값이다. 모든 크기는 테두리 상자 기준이다.
#[derive(Copy, Clone, Debug)]
pub(crate) struct RatioBox {
    /// 너비 쪽 비율
    width: f64,
    /// 높이 쪽 비율
    height: f64,
    /// 비율을 적용하기 전에 뺄 안쪽 여백과 테두리
    inset: Size<f32>,
    /// 안쪽 여백과 테두리의 합
    edges: Size<f32>,
}

impl RatioBox {
    /// 스타일에 선호 비율이 있으면 계산에 쓸 값을 만든다.
    pub(crate) fn new(style: &impl CoreStyle, edges: Size<f32>) -> Option<Self> {
        let ratio = style.preferred_ratio()?;
        Some(Self::from_ratio(ratio, style.box_sizing(), edges))
    }

    /// 비율과 `box-sizing`으로 계산에 쓸 값을 만든다.
    pub(crate) fn from_ratio(
        ratio: PreferredRatio,
        box_sizing: BoxSizing,
        edges: Size<f32>,
    ) -> Self {
        let is_content_box = ratio.is_content_box || box_sizing == BoxSizing::ContentBox;
        Self {
            width: ratio.width.into(),
            height: ratio.height.into(),
            inset: if is_content_box { edges } else { Size::ZERO },
            edges,
        }
    }

    /// 높이에서 너비를 구한다. 높이는 안쪽 여백과 테두리보다 작지 않은 것으로 본다.
    pub(crate) fn width_from(&self, height: f32) -> f32 {
        self.width_from_unfloored(height.max(self.edges.height))
    }

    /// 안쪽 여백과 테두리에 맞춰 높이를 키우지 않고 너비를 구한다.
    fn width_from_unfloored(&self, height: f32) -> f32 {
        let content = transfer(height - self.inset.height, self.width, self.height);
        (content + self.inset.width).max(self.edges.width)
    }

    /// 너비에서 높이를 구한다. 너비는 안쪽 여백과 테두리보다 작지 않은 것으로 본다.
    pub(crate) fn height_from(&self, width: f32) -> f32 {
        let width = width.max(self.edges.width);
        let content = transfer(width - self.inset.width, self.height, self.width);
        (content + self.inset.height).max(self.edges.height)
    }

    /// 높이의 최소·최대를 너비로 옮겨 원래 너비 제한과 합친다. 원래 제한이 우선한다.
    /// <https://drafts.csswg.org/css-sizing-4/#aspect-ratio-size-transfers>
    pub(crate) fn width_limits(
        &self,
        min: Size<Option<f32>>,
        max: Size<Option<f32>>,
    ) -> (Option<f32>, Option<f32>) {
        let minimum = self.width_from(min.height.unwrap_or(0.0));
        let minimum = Some(minimum).maybe_min(max.width);
        let maximum = max.height.map(|height| self.width_from(height));
        (larger(min.width, minimum), smaller(max.width, maximum))
    }
}

/// Chrome이 다루는 가장 긴 길이
const MAX_LENGTH: f64 = 33_554_431.0;

/// Flex 항목의 크기를 정하는 데 필요한 비율과 제한
#[cfg(feature = "flexbox")]
impl RatioBox {
    /// 교차축의 최소·최대를 비율로 옮긴 주축의 최소·최대다. 내용에서 얻은 주축 크기를 제한한다.
    /// <https://drafts.csswg.org/css-flexbox-1/#content-size-suggestion>
    pub(crate) fn main_limits(
        &self,
        is_row: bool,
        min: Size<Option<f32>>,
        max: Size<Option<f32>>,
    ) -> (Option<f32>, Option<f32>) {
        if is_row {
            let maximum = max.height.map(|height| self.width_from(height));
            let minimum = self.width_from(min.height.unwrap_or(0.0));
            (Some(minimum), maximum)
        } else {
            let height = |width| self.height_from(width);
            (min.width.map(height), max.width.map(height))
        }
    }
}

/// Grid 항목을 한 축에서 영역에 맞춰 늘이는 방식
#[cfg(feature = "grid")]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum StretchKind {
    /// 늘이지 않는다.
    None,
    /// `normal` 정렬이다. 반대 축이 정해지면 비율이 우선한다.
    Normal,
    /// `stretch` 정렬이다. 비율보다 우선한다.
    Explicit,
}

#[cfg(feature = "grid")]
impl StretchKind {
    /// 정렬 값과 크기, 자동 여백으로 늘이는 방식을 정한다. 크기가 `min-content` 같은 키워드면 늘이지
    /// 않는다.
    pub(crate) fn new(
        alignment: AlignItemsKeyword,
        size: Dimension,
        has_auto_margin: bool,
    ) -> Self {
        match alignment {
            _ if size.is_stretch() => Self::Explicit,
            _ if size.is_sizing_keyword() => Self::None,
            _ if has_auto_margin => Self::None,
            AlignItemsKeyword::Normal => Self::Normal,
            AlignItemsKeyword::Stretch => Self::Explicit,
            _ => Self::None,
        }
    }
}

/// 비율이 있는 Grid 항목의 크기를 정하는 데 필요한 값이다. 모든 크기는 테두리 상자 기준이다.
#[cfg(feature = "grid")]
#[derive(Copy, Clone, Debug)]
pub(crate) struct RatioGridItem {
    /// 항목의 비율
    pub(crate) ratio: RatioBox,
    /// 지정한 크기
    pub(crate) size: Size<Option<f32>>,
    /// 최소 크기
    pub(crate) min: Size<Option<f32>>,
    /// 최대 크기
    pub(crate) max: Size<Option<f32>>,
    /// 여백을 뺀 영역의 크기
    pub(crate) area: Size<Option<f32>>,
    /// 가로와 세로로 늘이는 방식
    pub(crate) stretch: Size<StretchKind>,
}

#[cfg(feature = "grid")]
impl RatioGridItem {
    /// 내용을 재지 않고 알 수 있는 크기를 구한다. 너비를 모르고 높이만 알면 항목이 스스로 비율과
    /// 내용으로 너비를 정한다. `is_contribution`은 트랙 크기에 쓸 기여를 재는 중인지 나타낸다.
    pub(crate) fn known_dimensions(&self, is_contribution: bool) -> Size<Option<f32>> {
        let edges = self.ratio.edges;
        let height = self
            .size
            .height
            .or(self
                .area
                .height
                .filter(|_| self.stretch.height == StretchKind::Explicit))
            .maybe_clamp(self.min.height, self.max.height)
            .maybe_max(edges.height);
        let from_width = self
            .area
            .width
            .filter(|_| self.stretch.width == StretchKind::Normal);
        let height = height.or_else(|| {
            self.area
                .height
                .filter(|_| is_contribution && from_width.is_none())
                .filter(|_| self.stretch.height == StretchKind::Normal)
                .filter(|_| self.size.width.is_none())
                .maybe_clamp(self.min.height, self.max.height)
                .maybe_max(edges.height)
        });
        let explicit_width = self.size.width.or(self
            .area
            .width
            .filter(|_| self.stretch.width == StretchKind::Explicit));
        let width = if explicit_width.is_some() {
            explicit_width.maybe_clamp(self.min.width, self.max.width)
        } else if height.is_some() {
            None
        } else {
            let from_height = self
                .area
                .height
                .filter(|_| self.stretch.height == StretchKind::Normal)
                .maybe_clamp(self.min.height, self.max.height)
                .map(|height| self.ratio.width_from(height));
            // 안쪽 여백과 테두리의 높이도 최소 높이처럼 너비로 옮긴다. 트랙에 줄 기여에는 넣지 않는다.
            let transferred_min = if is_contribution {
                let height = self.min.height;
                height.map(|height| self.ratio.width_from_unfloored(height))
            } else {
                Some(self.ratio.width_from(self.min.height.unwrap_or(0.0)))
            };
            let min = larger(self.min.width, transferred_min.maybe_min(self.max.width));
            let transferred_max = self.max.height.map(|height| self.ratio.width_from(height));
            let max = smaller(self.max.width, transferred_max);
            from_width.or(from_height).maybe_clamp(min, max)
        };
        Size {
            width: width.maybe_max(edges.width),
            height,
        }
    }
}

/// 한 축의 길이를 비율로 옮긴다. Chrome처럼 1/64px보다 작은 부분은 버린다.
fn transfer(length: f32, to: f64, from: f64) -> f32 {
    let units = (f64::from(length.max(0.0)) * 64.0 + 1e-3).floor() * to / from;
    ((units + 1e-6).floor() / 64.0).min(MAX_LENGTH) as f32
}

/// 값이 있는 것 가운데 큰 값
fn larger(first: Option<f32>, second: Option<f32>) -> Option<f32> {
    first.map_or(second, |first| {
        Some(second.map_or(first, |second| first.max(second)))
    })
}

/// 값이 있는 것 가운데 작은 값
fn smaller(first: Option<f32>, second: Option<f32>) -> Option<f32> {
    first.map_or(second, |first| {
        Some(second.map_or(first, |second| first.min(second)))
    })
}

/// 선호 비율이 있는 상자의 너비와 높이를 정한 뒤 배치한다. 비율이 없으면 그대로 배치한다.
///
/// `compute`는 상자의 레이아웃 함수다. 마지막 인자는 크기만 재는 호출이면 `false`다. Flex와 Grid는
/// 비율로 정한 높이에서 줄과 행을 나누므로 높이를 직접 정한다. 이때 `resolves_height`가 `true`다.
pub fn compute_with_preferred_ratio<Tree: LayoutPartialTree>(
    tree: &mut Tree,
    node: NodeId,
    inputs: LayoutInput,
    resolves_height: bool,
    mut compute: impl FnMut(&mut Tree, LayoutInput, bool) -> LayoutOutput,
) -> LayoutOutput {
    if tree
        .get_core_container_style(node)
        .preferred_ratio()
        .is_none()
    {
        return compute(tree, inputs, true);
    }
    compute_with_ratio(tree, node, inputs, resolves_height, compute)
}

/// 비율이 있는 상자의 크기를 정하고 배치한다. 비율이 없는 상자의 스택을 늘리지 않도록 따로 둔다.
#[inline(never)]
fn compute_with_ratio<Tree: LayoutPartialTree>(
    tree: &mut Tree,
    node: NodeId,
    mut inputs: LayoutInput,
    resolves_height: bool,
    mut compute: impl FnMut(&mut Tree, LayoutInput, bool) -> LayoutOutput,
) -> LayoutOutput {
    let style = tree.get_core_container_style(node);
    let parent_size = inputs.parent_size;
    let calc = |val, basis| tree.calc(val, basis);
    let padding = style.padding().resolve_or_zero(parent_size.width, calc);
    let border = style.border().resolve_or_zero(parent_size.width, calc);
    let edges = (padding + border).sum_axes();
    let Some(ratio) = RatioBox::new(&style, edges) else {
        drop(style);
        return compute(tree, inputs, true);
    };
    let box_sizing_adjustment = if style.box_sizing() == BoxSizing::ContentBox {
        edges
    } else {
        Size::ZERO
    };
    let is_inherent_size = inputs.sizing_mode == SizingMode::InherentSize;
    let own = |size: Size<Option<f32>>| {
        size.maybe_add(box_sizing_adjustment)
            .map(|size| size.filter(|_| is_inherent_size))
    };
    let min = own(style.min_size().maybe_resolve(parent_size, calc));
    let max = own(style.max_size().maybe_resolve(parent_size, calc));
    let size = own(style.size().maybe_resolve(parent_size, calc))
        .maybe_clamp(min, max)
        .maybe_max(edges);
    let height_style = style.size().height;
    let has_specified_height = !height_style.is_auto() && !height_style.is_sizing_keyword();
    let resolves_specified_height = height_style
        .maybe_resolve(parent_size.height, calc)
        .is_some();
    // 최소 크기가 `auto`이고 넘친 내용이 보이면 비율로 구한 크기를 내용보다 작게 만들지 않는다.
    let overflow = style.overflow();
    let is_scroll_container = overflow.x.is_scroll_container() || overflow.y.is_scroll_container();
    let keeps_content = style
        .min_size()
        .map(|size| size.is_auto() && !is_scroll_container);
    drop(style);

    let known = inputs.known_dimensions;
    if known.width.or(size.width).is_none() {
        let mut measure = |known_height, width| {
            let inputs = LayoutInput {
                run_mode: RunMode::ComputeSize,
                axis: RequestedAxis::Horizontal,
                known_dimensions: Size {
                    width: None,
                    height: known_height,
                },
                available_space: Size {
                    width,
                    ..inputs.available_space
                },
                ..inputs
            };
            compute(tree, inputs, false).size.width
        };
        let height = known.height.or(size.height);
        let width = if let Some(height) = height {
            let width = ratio.width_from(height);
            // 내용의 기여를 재거나 높이를 직접 지정했으면 내용보다 좁히지 않는다. 그 밖에 부모가 높이를
            // 정했으면 비율대로 두고 옮긴 높이 제한을 지킨다.
            let is_contribution =
                !matches!(inputs.available_space.width, AvailableSpace::Definite(_));
            if has_specified_height || is_contribution {
                let content = if keeps_content.width {
                    measure(Some(height), AvailableSpace::MinContent)
                } else {
                    0.0
                };
                width.max(content).maybe_clamp(min.width, max.width)
            } else {
                let (min, max) = ratio.width_limits(min, max);
                width.maybe_clamp(min, max)
            }
        } else {
            let (min, max) = ratio.width_limits(min, max);
            measure(None, inputs.available_space.width).maybe_clamp(min, max)
        }
        .max(edges.width);
        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
        inputs.known_dimensions.width = Some(width);
    }

    let known_width = inputs.known_dimensions.width.or(size.width);
    let width = known_width.maybe_max(edges.width);
    if let (Some(width), None) = (width, known.height.or(size.height)) {
        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
        inputs.known_dimensions.width = Some(width);
        // Flex와 Grid는 스스로 비율 높이를 구한다. 비율을 기준으로 쓰지 않는 측정이면 내용만 잰다.
        if resolves_height && inputs.sizing_mode != SizingMode::ContentSizeWithoutRatioBasis {
            return compute(tree, inputs, true);
        }
        let style = tree.get_core_container_style(node);
        let preferred = RatioHeight::new(
            &style,
            edges,
            Some(width),
            min.height,
            max.height,
            SizingMode::ContentSize,
        );
        drop(style);
        if let Some(preferred) = preferred {
            // 세로 Flex가 내용 높이를 재는 동안에는 지정한 높이가 없는 것으로 본다.
            let measures_content = resolves_specified_height
                && inputs.sizing_mode == SizingMode::ContentSizeWithoutRatioBasis;
            let height = if preferred.grows || measures_content && keeps_content.height {
                let inputs = LayoutInput {
                    run_mode: RunMode::ComputeSize,
                    axis: RequestedAxis::Vertical,
                    ..inputs
                };
                let content = compute(tree, inputs, false).size.height;
                preferred.height.max(content.maybe_min(max.height))
            } else {
                preferred.height
            };
            inputs.known_dimensions.height = Some(height);
            // 내용 때문에 늘어난 높이는 자식 백분율의 기준이 아니다. 그때도 비율로 구한 높이를 쓴다.
            inputs.known_dimensions_are_definite.height = height <= preferred.height;
        }
    }

    compute(tree, inputs, true)
}

/// 높이가 자동인 상자를 비율로 정한 높이
#[derive(Copy, Clone, Debug)]
pub(crate) struct RatioHeight {
    /// 너비를 비율로 옮긴 높이다. 자식 백분율 높이의 기준이다.
    pub(crate) height: f32,
    /// 내용이 더 높으면 그만큼 늘어나는지 여부
    pub(crate) grows: bool,
    /// 내용 때문에 늘어날 때도 넘지 않는 최대 높이
    max: Option<f32>,
}

impl RatioHeight {
    /// 스타일에 선호 비율이 있고 너비를 알면 높이를 구한다. 비율을 기준으로 쓰지 않는 측정에서는
    /// `None`이다.
    pub(crate) fn new(
        style: &impl CoreStyle,
        edges: Size<f32>,
        width: Option<f32>,
        min: Option<f32>,
        max: Option<f32>,
        sizing_mode: SizingMode,
    ) -> Option<Self> {
        let ratio = RatioBox::new(style, edges)
            .filter(|_| sizing_mode != SizingMode::ContentSizeWithoutRatioBasis)?;
        let overflow = style.overflow();
        Some(Self {
            height: ratio
                .height_from(width?)
                .maybe_clamp(min, max)
                .max(edges.height),
            // 기준을 모르는 백분율 높이는 `auto`처럼 비율로 구하지만 내용에 맞춰 늘어나지는 않는다.
            grows: (style.size().height.is_auto() || style.size().height.is_sizing_keyword())
                && style.min_size().height.is_auto()
                && !overflow.x.is_scroll_container()
                && !overflow.y.is_scroll_container(),
            max,
        })
    }

    /// 내용의 높이까지 반영한 최종 높이
    pub(crate) fn with_content(&self, content: f32) -> f32 {
        if self.grows {
            self.height.max(content.maybe_min(self.max))
        } else {
            self.height
        }
    }
}
