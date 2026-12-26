use crate::css_math::{LayoutCalcId, LayoutCssMathProperty};

/// 루트 기준으로 계산할 고정 화면 크기입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: f32,
    pub height: f32,
}

/// 축에 지정할 크기입니다. 길이는 CSS px이며 백분율은 부모 content size의 비율입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutDimension {
    Auto,
    Fixed(f32),
    Percent(f32),
    /// C14.3의 제한된 min-content parent에서만 쓰는 cyclic image percentage입니다.
    CyclicMinContentPercent(f32),
    MinContent,
    MaxContent,
    FitContent,
    Calc(LayoutCalcId),
}

/// 상자 간격과 가장자리에 쓰는 CSS 길이 또는 비율입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutLengthPercentage {
    /// 해당 속성의 자동 사용값 계산을 Taffy에 맡깁니다. margin과 위치 inset에서 사용합니다.
    Auto,
    LengthPx(f32),
    Percentage(f32),
    Calc(LayoutCalcId),
}

impl LayoutLengthPercentage {
    pub const ZERO: Self = Self::LengthPx(0.0);

    pub const fn length(value: f32) -> Self {
        Self::LengthPx(value)
    }

    pub const fn percent(fraction: f32) -> Self {
        Self::Percentage(fraction)
    }

    pub(crate) fn value(self) -> f32 {
        match self {
            Self::LengthPx(value) | Self::Percentage(value) => value,
            Self::Auto | Self::Calc(_) => f32::NAN,
        }
    }

    pub(crate) fn is_calc(self) -> bool {
        matches!(self, Self::Calc(_))
    }
}

/// Flex 자식 배치의 주축입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FlexDirection {
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Flex 컨테이너의 항목을 주축의 다음 줄로 보낼지 정합니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
    WrapReverse,
}

/// Taffy가 계산하는 제한 CSS display 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutDisplay {
    /// C15 HostDocument 어댑터에서만 허용하는 text-only inline source입니다.
    /// 독립 Taffy 상자가 아니므로 `LayoutInput.nodes`에서는 거부합니다.
    Inline,
    Flex,
    Block,
    /// Block-level CSS Grid container입니다.
    Grid,
    /// Block layout을 사용하면서 자식에 독립적인 Block formatting context를 만듭니다.
    FlowRoot,
    None,
}

/// 블록을 부모와 이웃에 잇는 방법입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutBlockKind {
    /// 위아래 여백을 자식이나 이웃과 합치는 보통 블록
    #[default]
    Flow,
    /// 여백을 합치지 않는 `display:flow-root`
    FlowRoot,
    /// 글만 담은 `display:-webkit-box`. `FlowRoot`와 같지만 마지막 줄 대신 첫 줄을 기준선으로 쓴다.
    WebkitBox,
}

/// 제한 runtime profile에서 보존하는 CSS overflow 축 값입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutOverflow {
    #[default]
    Visible,
    Clip,
    /// 사용자가 직접 이동하지 않더라도 programmatic scroll state를 가질 수 있습니다.
    Hidden,
    /// scrollbar gutter는 현재 profile에서 예약하지 않지만 scroll container 의미를 보존합니다.
    Scroll,
    /// 현재 range가 0이어도 scroll container 의미를 보존합니다.
    Auto,
}

/// CSS 상자의 너비·높이를 해석하는 기준입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutBoxSizing {
    BorderBox,
    ContentBox,
}

/// 가로 방향의 순서와 시작점을 정합니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextDirection {
    Ltr,
    Rtl,
}

/// CSS overflow alignment modifier입니다. 생략된 modifier와 명시적 `unsafe`를 구분합니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AlignmentSafety {
    Safe,
    Unsafe,
}

/// `align-items`·`align-self`에서 사용하는 비-baseline positional 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemAlignmentPosition {
    Start,
    End,
    FlexStart,
    FlexEnd,
    SelfStart,
    SelfEnd,
    Center,
}

/// `align-content`에서 사용하는 비-baseline positional 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContentAlignmentPosition {
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
}

/// `justify-content`에서 사용하는 positional 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JustifyContentPosition {
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    Left,
    Right,
}

/// item 정렬입니다. `Normal`은 computed keyword를 유지합니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutAlignItems {
    #[default]
    Normal,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    FirstBaseline,
    LastBaseline,
    Position {
        position: ItemAlignmentPosition,
        safety: Option<AlignmentSafety>,
    },
}

impl LayoutAlignItems {
    pub(crate) const fn uses_stretch_behavior(self) -> bool {
        matches!(self, Self::Normal | Self::Stretch)
    }
}

/// 개별 Flex item의 교차축 정렬입니다. `Auto`는 부모 `align-items`를 사용합니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutAlignSelf {
    Auto,
    Normal,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    FirstBaseline,
    LastBaseline,
    Position {
        position: ItemAlignmentPosition,
        safety: Option<AlignmentSafety>,
    },
}

/// Flex line 묶음의 교차축 정렬입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutAlignContent {
    Normal,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
    FirstBaseline,
    Position {
        position: ContentAlignmentPosition,
        safety: Option<AlignmentSafety>,
    },
}

/// Flex item 묶음의 주축 정렬입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutJustifyContent {
    Normal,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
    Position {
        position: JustifyContentPosition,
        safety: Option<AlignmentSafety>,
    },
}

/// 위·오른쪽·아래·왼쪽 상자 가장자리 값입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutEdges {
    pub top: LayoutLengthPercentage,
    pub right: LayoutLengthPercentage,
    pub bottom: LayoutLengthPercentage,
    pub left: LayoutLengthPercentage,
}

/// 화면 픽셀의 1/64보다 작은 부분을 버립니다. 소수 오차 때문에 한 단위가 모자라지는 않습니다.
fn layout_units(px: f32, scale: f32) -> f32 {
    let units = 64.0 * f64::from(scale);
    let count = f64::from(px) * units;
    let nearest = count.round();
    let is_whole = (count - nearest).abs() < 1.0 / 128.0;
    ((if is_whole { nearest } else { count.trunc() }) / units) as f32
}

impl LayoutEdges {
    fn in_layout_units(self, scale: f32) -> Self {
        let truncated = |edge| match edge {
            LayoutLengthPercentage::LengthPx(px) => {
                LayoutLengthPercentage::LengthPx(layout_units(px, scale))
            }
            edge => edge,
        };
        Self {
            top: truncated(self.top),
            right: truncated(self.right),
            bottom: truncated(self.bottom),
            left: truncated(self.left),
        }
    }

    pub const fn auto() -> Self {
        Self {
            top: LayoutLengthPercentage::Auto,
            right: LayoutLengthPercentage::Auto,
            bottom: LayoutLengthPercentage::Auto,
            left: LayoutLengthPercentage::Auto,
        }
    }
}

/// 현재 제한 CSS profile에서 사용할 수 있는 계산 위치 값입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LayoutPosition {
    #[default]
    Static,
    Relative,
    Absolute,
    /// CSS fixed 의미를 유지하고 Taffy 경계에서만 absolute로 투영합니다.
    Fixed,
}

/// `LayoutStyle`의 기존 크기·Flex 입력과 분리한 CSS positioning 입력입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutPositioning {
    pub position: LayoutPosition,
    pub inset: LayoutEdges,
}

impl LayoutPositioning {
    /// px로 쓴 거리에서 화면 픽셀의 1/64보다 작은 부분을 버립니다.
    pub fn in_layout_units(self, scale: f32) -> Self {
        Self {
            inset: self.inset.in_layout_units(scale),
            ..self
        }
    }

    pub(crate) fn calc_values(self) -> impl Iterator<Item = (LayoutCssMathProperty, LayoutCalcId)> {
        let values = if self.position == LayoutPosition::Static {
            Vec::new()
        } else {
            [
                (
                    LayoutCssMathProperty::Top,
                    calc_length_percentage(self.inset.top),
                ),
                (
                    LayoutCssMathProperty::Right,
                    calc_length_percentage(self.inset.right),
                ),
                (
                    LayoutCssMathProperty::Bottom,
                    calc_length_percentage(self.inset.bottom),
                ),
                (
                    LayoutCssMathProperty::Left,
                    calc_length_percentage(self.inset.left),
                ),
            ]
            .into_iter()
            .filter_map(|(property, id)| id.map(|id| (property, id)))
            .collect()
        };
        values.into_iter()
    }
}

impl Default for LayoutPositioning {
    fn default() -> Self {
        Self {
            position: LayoutPosition::Static,
            inset: LayoutEdges {
                top: LayoutLengthPercentage::Auto,
                right: LayoutLengthPercentage::Auto,
                bottom: LayoutLengthPercentage::Auto,
                left: LayoutLengthPercentage::Auto,
            },
        }
    }
}

/// Taffy에 전달하는 면별 CSS border used width입니다. 모든 값은 CSS px입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutBorder {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// Flex 행·열 사이의 간격입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutGap {
    pub row: LayoutLengthPercentage,
    pub column: LayoutLengthPercentage,
}

/// CSS `aspect-ratio`로 지정한 선호 비율입니다. 두 값은 유한한 양수여야 합니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutPreferredRatio {
    pub width: f32,
    pub height: f32,
    /// `auto <ratio>`는 `box-sizing`과 상관없이 내용 상자의 비율을 정합니다.
    pub is_content_box: bool,
}

/// 이 초기 내부 계약이 표현하는 제한된 Flex 스타일입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutStyle {
    pub display: LayoutDisplay,
    /// 기본 HTML에서 `display`가 `Block`일 때 어떤 블록인지 나타냅니다.
    pub block_kind: LayoutBlockKind,
    /// 기본 HTML에서 `transform`을 쓴 상자입니다. 안에 있는 `absolute`와 `fixed` 상자의 기준이 됩니다.
    pub holds_fixed: bool,
    pub overflow_x: LayoutOverflow,
    pub overflow_y: LayoutOverflow,
    pub box_sizing: LayoutBoxSizing,
    pub width: LayoutDimension,
    pub height: LayoutDimension,
    /// `auto`는 최소 자동 크기 계산을 사용합니다.
    pub min_width: LayoutDimension,
    /// `auto`는 CSS `none`처럼 제한이 없음을 뜻합니다.
    pub max_width: LayoutDimension,
    /// `auto`는 최소 자동 크기 계산을 사용합니다.
    pub min_height: LayoutDimension,
    /// `auto`는 CSS `none`처럼 제한이 없음을 뜻합니다.
    pub max_height: LayoutDimension,
    /// 대체 요소의 선호 비율 `width / height`; 값은 유한한 양수여야 합니다.
    pub aspect_ratio: Option<f32>,
    /// 대체 요소가 아닌 상자의 선호 비율입니다. `aspect_ratio`와 함께 지정하지 않습니다.
    pub preferred_ratio: Option<LayoutPreferredRatio>,
    /// Flex/Grid item의 order-modified document order 값입니다. CSS 기본값은 0입니다.
    pub order: i32,
    pub flex_basis: LayoutDimension,
    pub flex_direction: FlexDirection,
    pub flex_wrap: FlexWrap,
    pub direction: TextDirection,
    pub align_items: LayoutAlignItems,
    pub align_self: LayoutAlignSelf,
    /// Grid item의 inline 축 self-alignment입니다. `Auto`는 부모 `justify-items`를 사용합니다.
    pub justify_self: LayoutAlignSelf,
    /// `None`은 프로파일이 `align-content`를 지원하지 않음을 뜻합니다.
    pub align_content: Option<LayoutAlignContent>,
    pub justify_content: LayoutJustifyContent,
    /// 음수 값도 허용하는 외부 여백입니다.
    pub margin: LayoutEdges,
    /// 음수 값을 허용하지 않는 내부 여백입니다.
    pub padding: LayoutEdges,
    /// 면별 CSS border used width입니다. paint 속성은 포함하지 않습니다.
    pub border: LayoutBorder,
    pub gap: LayoutGap,
    pub flex_grow: f32,
    pub flex_shrink: f32,
}

impl LayoutStyle {
    /// px로 쓴 길이에서 Chrome의 배치 단위인 화면 픽셀의 1/64보다 작은 부분을 버립니다. `scale`은 CSS 1px이 차지하는
    /// 픽셀 수입니다.
    pub fn in_layout_units(mut self, scale: f32) -> Self {
        let dimensions = [
            &mut self.width,
            &mut self.height,
            &mut self.min_width,
            &mut self.max_width,
            &mut self.min_height,
            &mut self.max_height,
            &mut self.flex_basis,
        ];
        for dimension in dimensions {
            if let LayoutDimension::Fixed(px) = dimension {
                *px = layout_units(*px, scale);
            }
        }
        for edges in [&mut self.margin, &mut self.padding] {
            *edges = edges.in_layout_units(scale);
        }
        self
    }

    pub(crate) fn calc_values(self) -> impl Iterator<Item = (LayoutCssMathProperty, LayoutCalcId)> {
        [
            (LayoutCssMathProperty::Width, calc_dimension(self.width)),
            (LayoutCssMathProperty::Height, calc_dimension(self.height)),
            (
                LayoutCssMathProperty::MinWidth,
                calc_dimension(self.min_width),
            ),
            (
                LayoutCssMathProperty::MaxWidth,
                calc_dimension(self.max_width),
            ),
            (
                LayoutCssMathProperty::MinHeight,
                calc_dimension(self.min_height),
            ),
            (
                LayoutCssMathProperty::MaxHeight,
                calc_dimension(self.max_height),
            ),
            (
                LayoutCssMathProperty::FlexBasis,
                calc_dimension(self.flex_basis),
            ),
            (
                LayoutCssMathProperty::MarginTop,
                calc_length_percentage(self.margin.top),
            ),
            (
                LayoutCssMathProperty::MarginRight,
                calc_length_percentage(self.margin.right),
            ),
            (
                LayoutCssMathProperty::MarginBottom,
                calc_length_percentage(self.margin.bottom),
            ),
            (
                LayoutCssMathProperty::MarginLeft,
                calc_length_percentage(self.margin.left),
            ),
            (
                LayoutCssMathProperty::PaddingTop,
                calc_length_percentage(self.padding.top),
            ),
            (
                LayoutCssMathProperty::PaddingRight,
                calc_length_percentage(self.padding.right),
            ),
            (
                LayoutCssMathProperty::PaddingBottom,
                calc_length_percentage(self.padding.bottom),
            ),
            (
                LayoutCssMathProperty::PaddingLeft,
                calc_length_percentage(self.padding.left),
            ),
            (
                LayoutCssMathProperty::RowGap,
                calc_length_percentage(self.gap.row),
            ),
            (
                LayoutCssMathProperty::ColumnGap,
                calc_length_percentage(self.gap.column),
            ),
        ]
        .into_iter()
        .filter_map(|(property, id)| id.map(|id| (property, id)))
    }
}

fn calc_dimension(value: LayoutDimension) -> Option<LayoutCalcId> {
    match value {
        LayoutDimension::Calc(id) => Some(id),
        LayoutDimension::Auto
        | LayoutDimension::Fixed(_)
        | LayoutDimension::Percent(_)
        | LayoutDimension::CyclicMinContentPercent(_)
        | LayoutDimension::MinContent
        | LayoutDimension::MaxContent
        | LayoutDimension::FitContent => None,
    }
}

fn calc_length_percentage(value: LayoutLengthPercentage) -> Option<LayoutCalcId> {
    match value {
        LayoutLengthPercentage::Calc(id) => Some(id),
        LayoutLengthPercentage::Auto
        | LayoutLengthPercentage::LengthPx(_)
        | LayoutLengthPercentage::Percentage(_) => None,
    }
}

impl Default for LayoutLengthPercentage {
    fn default() -> Self {
        Self::ZERO
    }
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: LayoutDisplay::Flex,
            overflow_x: LayoutOverflow::Visible,
            overflow_y: LayoutOverflow::Visible,
            box_sizing: LayoutBoxSizing::BorderBox,
            width: LayoutDimension::Auto,
            height: LayoutDimension::Auto,
            min_width: LayoutDimension::Auto,
            max_width: LayoutDimension::Auto,
            min_height: LayoutDimension::Auto,
            max_height: LayoutDimension::Auto,
            aspect_ratio: None,
            preferred_ratio: None,
            block_kind: LayoutBlockKind::Flow,
            holds_fixed: false,
            order: 0,
            flex_basis: LayoutDimension::Auto,
            flex_direction: FlexDirection::Column,
            flex_wrap: FlexWrap::NoWrap,
            direction: TextDirection::Ltr,
            align_items: LayoutAlignItems::Normal,
            align_self: LayoutAlignSelf::Auto,
            justify_self: LayoutAlignSelf::Auto,
            align_content: None,
            justify_content: LayoutJustifyContent::Normal,
            margin: LayoutEdges::default(),
            padding: LayoutEdges::default(),
            border: LayoutBorder::default(),
            gap: LayoutGap::default(),
            flex_grow: 0.0,
            flex_shrink: 0.0,
        }
    }
}
