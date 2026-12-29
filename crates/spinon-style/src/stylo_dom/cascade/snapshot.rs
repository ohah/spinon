use std::collections::BTreeMap;
use std::sync::Arc;

use spinon_core::{
    DocumentGeneration, DocumentRevision, EnvironmentRevision, NodeId, RenderTreeRevision,
    StyleRevision, TextOrientation, WritingMode,
};

use crate::{ComputedBackgroundPaint, ComputedCssColor, CssParseDiagnostic, OpaqueCssSrgb};

use super::CssPageColorSchemes;

/// CSS 계산에 적용할 viewport와 플랫폼 환경 snapshot 출처입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssViewport {
    pub width_css_px: f32,
    pub height_css_px: f32,
    pub device_scale_factor: f32,
    /// 이 viewport 값이 속한 플랫폼 환경 snapshot의 revision입니다.
    pub environment_revision: EnvironmentRevision,
    /// CSS media query 계산에 사용할 색상·포인터 환경입니다.
    pub media_environment: CssMediaEnvironment,
}

impl CssViewport {
    pub const C04_FIXTURE: Self = Self {
        width_css_px: 800.0,
        height_css_px: 600.0,
        device_scale_factor: 1.0,
        environment_revision: EnvironmentRevision::INITIAL,
        media_environment: CssMediaEnvironment::DESKTOP,
    };

    pub(crate) fn is_valid(self) -> bool {
        let device_width = self.width_css_px * self.device_scale_factor;
        let device_height = self.height_css_px * self.device_scale_factor;
        self.width_css_px.is_finite()
            && self.width_css_px > 0.0
            && self.height_css_px.is_finite()
            && self.height_css_px > 0.0
            && self.device_scale_factor.is_finite()
            && self.device_scale_factor > 0.0
            && device_width.is_finite()
            && device_width > 0.0
            && device_height.is_finite()
            && device_height > 0.0
    }

    /// 런타임 환경 입력이 CSS cascade에 전달 가능한지 검증합니다.
    pub fn validate(self) -> Result<(), super::CssCascadeError> {
        if !self.is_valid() {
            return Err(super::CssCascadeError::InvalidViewport);
        }
        if !self.media_environment.is_valid() {
            return Err(super::CssCascadeError::InvalidMediaEnvironment);
        }
        Ok(())
    }
}

/// CSS `prefers-color-scheme` media feature 입력입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssColorScheme {
    Light,
    Dark,
}

/// CSS `pointer` media feature의 primary input 종류입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssPrimaryPointer {
    None,
    Coarse,
    Fine,
}

/// CSS `any-pointer`·`any-hover`에 전달할 전체 포인터 장치 기능입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CssPointerCapabilities {
    pub coarse: bool,
    pub fine: bool,
    pub hover: bool,
}

/// 한 cascade 요청에서 고정해 사용할 CSS media 환경 snapshot입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CssMediaEnvironment {
    pub color_scheme: CssColorScheme,
    pub page_color_schemes: CssPageColorSchemes,
    pub primary_pointer: CssPrimaryPointer,
    pub primary_hover: bool,
    pub all_pointers: CssPointerCapabilities,
    /// 기기에서 움직임을 줄이도록 설정했는지 여부입니다. CSS의 `prefers-reduced-motion`입니다.
    pub reduced_motion: bool,
    /// 이 환경에서 선언이 없는 문서에 적용할 표준 글꼴 이름이다. 미지정 시 Stylo 초기값을 쓴다.
    pub standard_font: Option<crate::CssStandardFont>,
}

impl CssMediaEnvironment {
    /// 데스크톱 Chromium fixture의 기본 입력입니다.
    pub const DESKTOP: Self = Self {
        color_scheme: CssColorScheme::Light,
        page_color_schemes: CssPageColorSchemes::Light,
        primary_pointer: CssPrimaryPointer::Fine,
        primary_hover: true,
        all_pointers: CssPointerCapabilities {
            coarse: false,
            fine: true,
            hover: true,
        },
        reduced_motion: false,
        standard_font: None,
    };

    /// 터치 중심 모바일 Chromium fixture의 기본 입력입니다.
    pub const MOBILE: Self = Self {
        color_scheme: CssColorScheme::Light,
        page_color_schemes: CssPageColorSchemes::Light,
        primary_pointer: CssPrimaryPointer::Coarse,
        primary_hover: false,
        all_pointers: CssPointerCapabilities {
            coarse: true,
            fine: false,
            hover: false,
        },
        reduced_motion: false,
        standard_font: None,
    };

    pub(crate) fn is_valid(self) -> bool {
        let primary_kind_is_available = match self.primary_pointer {
            CssPrimaryPointer::None => !self.primary_hover,
            CssPrimaryPointer::Coarse => self.all_pointers.coarse,
            CssPrimaryPointer::Fine => self.all_pointers.fine,
        };
        primary_kind_is_available
            && (!self.primary_hover || self.all_pointers.hover)
            && (!self.all_pointers.hover || self.all_pointers.coarse || self.all_pointers.fine)
    }
}

/// 레이아웃 adapter에 보존하는 Stylo의 typed CSS 크기 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedCssDimension {
    Auto,
    LengthPx(f32),
    Percentage(f32),
    MinContent,
    MaxContent,
    FitContent,
    FitContentFunction,
    Unsupported,
}

/// Stylo에서 추출한 `max-width`·`max-height`의 typed 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedCssMaxSize {
    None,
    LengthPx(f32),
    Percentage(f32),
    Unsupported,
}

/// 하나의 Stylo computed-style revision에서 추출한 CSS 크기 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutDimensions {
    pub width: ComputedCssDimension,
    pub height: ComputedCssDimension,
    pub min_width: ComputedCssDimension,
    pub max_width: ComputedCssMaxSize,
    pub min_height: ComputedCssDimension,
    pub max_height: ComputedCssMaxSize,
    pub flex_basis: ComputedCssDimension,
}

/// Stylo에서 추출한 간격 값이며 레이아웃 어댑터에서 px 문자열로 재해석하지 않습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedCssSpacingValue {
    LengthPx(f32),
    Percentage(f32),
    Auto,
    Normal,
    Unsupported,
}

/// `minmax()`에서 보존하는 computed track breadth입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssGridTrackBreadth {
    LengthPx(f32),
    Percentage(f32),
    Calc(ComputedCssMath),
    Fraction(f32),
    Auto,
    MinContent,
    MaxContent,
}

/// `fit-content()` 인자의 computed `<length-percentage>`입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssGridTrackLengthPercentage {
    LengthPx(f32),
    Percentage(f32),
    Calc(ComputedCssMath),
}

/// 제한 Grid profile이 Stylo computed value에서 복사하는 track 함수입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssGridTrackSize {
    LengthPx(f32),
    Percentage(f32),
    Fraction(f32),
    Calc(ComputedCssMath),
    Auto,
    MinContent,
    MaxContent,
    MinMax {
        min: ComputedCssGridTrackBreadth,
        max: ComputedCssGridTrackBreadth,
    },
    FitContent(ComputedCssGridTrackLengthPercentage),
}

/// Stylo computed `grid-auto-flow` 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssGridAutoFlow {
    Row,
    Column,
    RowDense,
    ColumnDense,
}

/// 제한 Grid profile이 보존하는 CSS auto-repeat 방식입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssGridAutoRepeatMode {
    AutoFill,
    AutoFit,
}

/// Explicit track 목록 안에서 한 번 반복되는 CSS auto-repeat fragment입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedCssGridAutoRepeat {
    pub mode: ComputedCssGridAutoRepeatMode,
    /// `columns` 또는 `rows`에서 반복 fragment가 시작하는 inclusive track index입니다.
    pub start: usize,
    /// `columns` 또는 `rows`에서 반복 fragment가 끝나는 exclusive track index입니다.
    pub end: usize,
    /// 반복 fragment의 각 track 경계에 있는 authored 이름 그룹입니다. 비어 있지 않으면 N+1개입니다.
    pub line_names: Vec<Vec<String>>,
    /// Fixed-repeat pattern에서 유래한 `minmax(px, fr)` track의 explicit-list index입니다.
    /// Auto-repeat pattern 자체나 일반 authored neighbor의 index는 포함하지 않습니다.
    pub fixed_repeat_minmax_track_indices: Vec<usize>,
}

/// Stylo computed `grid-auto-rows` 값 중 제한 profile이 해석할 수 있는 형태입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssGridAutoRows {
    Auto,
    LengthPx(f32),
    TrackList(Vec<ComputedCssGridTrackSize>),
    Unsupported(String),
}

/// Stylo computed `grid-auto-columns` 값 중 제한 profile이 해석할 수 있는 형태입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssGridAutoColumns {
    Auto,
    LengthPx(f32),
    TrackList(Vec<ComputedCssGridTrackSize>),
    Unsupported(String),
}

/// 단일 cascade revision에서 추출한 explicit Grid container 입력입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedCssGridLayout {
    pub columns: Vec<ComputedCssGridTrackSize>,
    pub rows: Vec<ComputedCssGridTrackSize>,
    /// 반복이 있을 때 `columns`는 authored 순서로 fragment를 한 번 배치합니다.
    pub columns_auto_repeat: Option<ComputedCssGridAutoRepeat>,
    /// 반복이 있을 때 `rows`는 authored 순서로 fragment를 한 번 배치합니다.
    pub rows_auto_repeat: Option<ComputedCssGridAutoRepeat>,
    /// 일반 축에서는 track 경계, auto-repeat 축에서는 component 경계의 authored 이름 그룹입니다.
    pub columns_line_names: Vec<Vec<String>>,
    /// 일반 축에서는 track 경계, auto-repeat 축에서는 component 경계의 authored 이름 그룹입니다.
    pub rows_line_names: Vec<Vec<String>>,
    /// C11.3.3 named area는 셀 행렬 대신 크기와 직사각형 목록으로 보존합니다.
    pub template_areas: Option<ComputedCssGridTemplateAreas>,
    pub auto_flow: ComputedCssGridAutoFlow,
    pub auto_rows: ComputedCssGridAutoRows,
    pub auto_columns: ComputedCssGridAutoColumns,
}

/// computed `grid-template-areas`의 행·열 크기와 비어 있지 않은 영역만 보존합니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedCssGridTemplateAreas {
    pub rows: usize,
    pub columns: usize,
    pub areas: Vec<ComputedCssGridArea>,
}

/// 0-based, 끝을 포함하지 않는 named area 셀 범위입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedCssGridArea {
    pub name: String,
    pub row_start: usize,
    pub row_end: usize,
    pub column_start: usize,
    pub column_end: usize,
}

/// Stylo가 계산한 하나의 CSS Grid item 배치 끝점입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComputedCssGridPlacement {
    Auto,
    Line(i32),
    /// `None`은 bare `<custom-ident>`, `Some(n)`은 명시 occurrence입니다.
    NamedLine {
        name: String,
        occurrence: Option<i32>,
    },
    Span(i32),
    SpanNamed {
        name: String,
        count: u32,
    },
    Unsupported(String),
}

/// 단일 computed-style revision의 Grid item 네 longhand 값입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedCssGridItemPlacement {
    pub row_start: ComputedCssGridPlacement,
    pub row_end: ComputedCssGridPlacement,
    pub column_start: ComputedCssGridPlacement,
    pub column_end: ComputedCssGridPlacement,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedCssEdges {
    pub top: ComputedCssSpacingValue,
    pub right: ComputedCssSpacingValue,
    pub bottom: ComputedCssSpacingValue,
    pub left: ComputedCssSpacingValue,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutSpacing {
    pub margin: ComputedCssEdges,
    pub padding: ComputedCssEdges,
    pub row_gap: ComputedCssSpacingValue,
    pub column_gap: ComputedCssSpacingValue,
}

/// Stylo에서 추출한 계산 `position` keyword입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssPosition {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

/// Stylo가 계산한 CSS overflow longhand 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssOverflow {
    Visible,
    Clip,
    Hidden,
    Scroll,
    Auto,
}

/// Stylo에서 추출한 C13.3 물리 축 `overscroll-behavior` 값입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssOverscrollBehavior {
    Auto,
    Contain,
    None,
}

/// C13.3 제한 profile에서 direct pan에 사용할 수 있는 `touch-action`입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssTouchAction {
    Auto,
    None,
    PanX,
    PanY,
    /// Stylo가 계산한 유효 값이 C13.3의 제한 지원 집합 밖입니다.
    Unsupported,
}

/// `overflow-clip-margin`의 시각 상자 기준입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssOverflowVisualBox {
    ContentBox,
    PaddingBox,
    BorderBox,
}

/// Stylo computed value에서 복사한 `overflow-clip-margin`입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedCssOverflowClipMargin {
    pub visual_box: ComputedCssOverflowVisualBox,
    pub offset_css_px: f32,
}

/// C12.4 runtime painter가 Stylo computed values에서 복사한 `z-index`입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssZIndex {
    Auto,
    Integer(i32),
}

/// C12.4 runtime painter가 Stylo computed values에서 복사한 `visibility`입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedCssVisibility {
    Visible,
    Hidden,
    Collapse,
}

/// Fixed descendant의 viewport owner를 바꾸는 Chromium 고정 기준 effect입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixedContainingBlockEffect {
    Transform,
    Translate,
    Rotate,
    Scale,
    MotionPath,
    TransformStylePreserve3d,
    Perspective,
    Filter,
    BackdropFilter,
    LayoutContainment,
    PaintContainment,
    ContentVisibility,
    WillChangeTransform,
    WillChangePerspective,
    WillChangeFilter,
    WillChangeBackdropFilter,
    WillChangeContain,
}

impl FixedContainingBlockEffect {
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::Transform => "transform",
            Self::Translate => "translate",
            Self::Rotate => "rotate",
            Self::Scale => "scale",
            Self::MotionPath => "offset-path",
            Self::TransformStylePreserve3d => "transform-style:preserve-3d",
            Self::Perspective => "perspective",
            Self::Filter => "filter",
            Self::BackdropFilter => "backdrop-filter",
            Self::LayoutContainment => "contain:layout",
            Self::PaintContainment => "contain:paint",
            Self::ContentVisibility => "content-visibility",
            Self::WillChangeTransform => "will-change:transform-related",
            Self::WillChangePerspective => "will-change:perspective",
            Self::WillChangeFilter => "will-change:filter",
            Self::WillChangeBackdropFilter => "will-change:backdrop-filter",
            Self::WillChangeContain => "will-change:contain",
        }
    }
}

/// 한 cascade revision에서 추출한 물리 방향 inset 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutInsets {
    pub top: ComputedCssSpacingValue,
    pub right: ComputedCssSpacingValue,
    pub bottom: ComputedCssSpacingValue,
    pub left: ComputedCssSpacingValue,
}

/// Stylo border style gate를 적용한 면별 used width이며 단위는 CSS px입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComputedLayoutBorder {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// 그릴 수 있는 테두리의 모양입니다. 너비가 0인 변은 `Solid`로 둡니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ComputedBorderStyle {
    #[default]
    Solid,
    Double,
    Groove,
    Ridge,
    Inset,
    Outset,
    Dashed,
    Dotted,
}

impl ComputedBorderStyle {
    /// 빛을 받는 쪽과 그늘진 쪽을 다른 색으로 그리는 모양인지 확인합니다.
    pub const fn is_shaded(self) -> bool {
        matches!(
            self,
            Self::Groove | Self::Ridge | Self::Inset | Self::Outset
        )
    }
}

/// 변마다 정한 테두리의 색과 모양입니다. 기본 HTML이 아닌 profile은 `Solid`만 받습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedBorderPaint {
    pub top: ComputedBackgroundPaint,
    pub right: ComputedBackgroundPaint,
    pub bottom: ComputedBackgroundPaint,
    pub left: ComputedBackgroundPaint,
    /// 위, 오른쪽, 아래, 왼쪽의 순서입니다.
    pub styles: [ComputedBorderStyle; 4],
}

/// Stylo Typed OM에서 소유형식으로 복사한 `<length-percentage>` 계산식입니다.
#[derive(Clone, Debug, PartialEq)]
pub enum ComputedCssMath {
    Number(f32),
    LengthPx(f32),
    Percentage(f32),
    Sum(Vec<Self>),
    Product(Vec<Self>),
    Negate(Box<Self>),
    Invert(Box<Self>),
    Min(Vec<Self>),
    Max(Vec<Self>),
    Clamp {
        min: Box<Self>,
        value: Box<Self>,
        max: Box<Self>,
    },
}

/// 줄 안에서 요소나 상자를 위아래로 놓는 자리입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ComputedCssVerticalAlign {
    Baseline,
    Sub,
    Super,
    TextTop,
    TextBottom,
    Middle,
    Top,
    Bottom,
    /// 기준선을 위로 올리는 거리입니다. `percent`는 `line-height`에 대한 비율이며 `1.0`이 100%입니다.
    Length {
        px: f32,
        percent: f32,
    },
}

/// 기본 HTML의 블록을 부모와 이웃에 잇는 방법입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ComputedBlockKind {
    /// 위아래 여백을 자식이나 이웃과 합치는 보통 블록
    #[default]
    Flow,
    /// `display:flow-root`
    FlowRoot,
    /// `container-type:size`인 블록입니다. 자식의 내용이 자동 높이에 기여하지 않습니다.
    SizeContained,
    /// 가로 Flex 항목에서 배치 후의 두 축을 조회하는 블록입니다.
    FlexSize,
    /// 가로 Flex 항목에서 배치 후의 너비를 조회하는 블록입니다.
    FlexInlineSize,
    /// 세로 Flex 항목에서 배분 후의 두 축을 조회하는 블록입니다.
    FlexColumnSize,
    /// 세로 Flex 항목에서 자식의 높이는 유지하고 너비만 격리하는 블록입니다.
    FlexColumnInlineSize,
    /// 고정 트랙에서 배치한 항목입니다. 늘어나지 않는 격리 축은 빈 내용으로 크기를 계산합니다.
    GridContainerItem {
        both_axes: bool,
        empty_width: bool,
        empty_height: bool,
    },
    /// 줄 수를 정하지 않은 `display:-webkit-box`. 글만 담을 수 있으며 `FlowRoot`처럼 배치한다.
    WebkitBox,
}

impl ComputedBlockKind {
    /// 현재 배치의 실제 내용 크기가 있어야 자식의 스타일을 확정할 수 있습니다.
    pub fn needs_container_measurement(self) -> bool {
        self.needs_flex_measurement() || matches!(self, Self::GridContainerItem { .. })
    }

    pub fn needs_flex_measurement(self) -> bool {
        matches!(
            self,
            Self::FlexSize
                | Self::FlexInlineSize
                | Self::FlexColumnSize
                | Self::FlexColumnInlineSize
        )
    }
}

/// `::before`나 `::after`가 요소의 내용 앞뒤에 덧붙이는 상자입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedGeneratedBox {
    /// `content`가 정한 글입니다. 비어 있어도 상자는 만듭니다.
    pub text: String,
    /// `node_id`는 [`spinon_core::GeneratedPlace::node_id`]로 만든 번호입니다.
    pub style: ComputedElementStyle,
    /// flex나 grid 상자의 글이 비었거나 공백뿐일 때 글을 감싸는 익명 블록의 스타일입니다. 보통 글이면 빈 글로는
    /// 항목을 만들지 않지만 `content`의 글은 만들고, 이 항목이 상자의 기준선을 정합니다.
    pub item: Option<ComputedElementStyle>,
}

/// 작성자가 배경과 테두리, 둥근 모서리를 정하지 않아 운영체제의 단추처럼 그리는 `button`입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ComputedNativeButton {
    pub is_dark: bool,
    pub is_disabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComputedElementStyle {
    /// 개발용 단일 작성자 시트의 규칙 수, Stylo의 일치 비트와 미디어 조건이 꺼진 비트입니다.
    #[cfg(feature = "cli-document-inspect")]
    pub matched_rules: Option<(u8, u32, Option<u32>)>,
    pub node_id: NodeId,
    pub properties: BTreeMap<String, String>,
    /// Stylo의 블록화가 끝난 뒤 안쪽 배치 방식으로 바꾸기 전의 CSSOM 키워드입니다.
    pub cssom_display: Option<&'static str>,
    /// `properties`와 같은 cascade 결과에서 추출한 typed CSS position입니다.
    pub layout_position: ComputedCssPosition,
    /// 상자를 블록으로 바꾸기 전의 `display`가 인라인이었는지 나타냅니다. 절대 위치 상자가 글 안에서
    /// 원래 있던 자리를 정합니다.
    pub is_inline_level: bool,
    /// 기본 HTML에서 글 사이에 한 글자처럼 놓는 이미지와 `inline-block`, `inline-flex`, `inline-grid`인지
    /// 나타냅니다. 이때 `properties`의 `display`는 `block`, `flex`, `grid` 가운데 하나입니다.
    pub is_atomic_inline: bool,
    /// 기본 HTML에서 `properties`의 `display`가 `block`일 때 어떤 블록인지 나타냅니다.
    pub block_kind: ComputedBlockKind,
    /// 기본 HTML에서 내용의 앞과 뒤에 덧붙이는 상자입니다. 그리지 않는 요소에서는 비워 둡니다.
    pub before: Option<Box<ComputedGeneratedBox>>,
    pub after: Option<Box<ComputedGeneratedBox>>,
    /// 기본 HTML의 `-webkit-line-clamp`로 정한, 높이에 넣는 줄의 수입니다. 이 상자는 `FlowRoot`입니다.
    pub max_lines: Option<std::num::NonZeroU32>,
    /// 기본 HTML에서 밑줄과 윗줄이 이 요소에 있는 글자의 획을 피하지 않는지 여부입니다.
    pub crosses_ink: bool,
    /// 기본 HTML의 글 사이에 놓는 요소와 상자의 `vertical-align`입니다. 다른 요소에서는 효과가 없으므로 비워
    /// 둡니다.
    pub vertical_align: Option<ComputedCssVerticalAlign>,
    /// 기본 HTML의 img에서만 유지하는 맞춤 후 그림 위치입니다.
    pub object_position: Option<crate::ComputedObjectPosition>,
    /// 쌓임 관련 프로필과 기본 HTML에서 보관하는 계산된 `z-index`입니다.
    pub stacking_z_index: Option<ComputedCssZIndex>,
    /// C11.4 fixture profile에서만 보존하는 Stylo specified/effective zoom 값입니다.
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub c11_4_zoom: Option<ComputedCssZoom>,
    /// 쌓임 관련 프로필과 기본 HTML에서 보관하는 계산된 `opacity`입니다.
    pub stacking_opacity: Option<ComputedCssOpacity>,
    /// 기본 HTML에서 이 요소와 자손을 그린 다음에 적용할 색상 필터입니다.
    pub color_filters: Vec<spinon_core::ColorFilter>,
    /// 기본 HTML에서 상자와 자손의 그림과 입력을 자르는 모양입니다.
    pub clip_path: Option<crate::ComputedClipPath>,
    /// 기본 HTML의 상자에 쓴 `transform`과 `translate`, `scale`입니다. `will-change:transform`처럼 자리만 잡아 둔 상자에도
    /// 있습니다. 있으면 쌓임 맥락을 만들고, 안에 있는 `absolute`와 `fixed` 상자의 기준이 됩니다.
    pub transform: Option<crate::ComputedTransform>,
    /// 쌓임 관련 프로필과 기본 HTML에서 보관하는 계산된 `visibility`입니다.
    pub stacking_visibility: Option<ComputedCssVisibility>,
    /// C13.1 profile에서만 설정하는 typed overflow 축 값입니다.
    pub layout_overflow_x: Option<ComputedCssOverflow>,
    pub layout_overflow_y: Option<ComputedCssOverflow>,
    /// C13.1 profile에서만 설정하는 typed `overflow-clip-margin` 값입니다.
    pub overflow_clip_margin: Option<ComputedCssOverflowClipMargin>,
    /// C13.3 style profile과 기본 HTML에서만 설정하는 물리 축 overscroll 정책입니다.
    pub input_overscroll_behavior_x: Option<ComputedCssOverscrollBehavior>,
    pub input_overscroll_behavior_y: Option<ComputedCssOverscrollBehavior>,
    /// C13.3 style profile에서만 설정하는 제한 direct-pan 정책입니다.
    pub input_touch_action: Option<ComputedCssTouchAction>,
    /// 같은 Stylo computed values에서 추출한 fixed-CB effect입니다.
    pub fixed_containing_block_effects: Vec<FixedContainingBlockEffect>,
    /// 같은 cascade 결과의 물리 방향 inset 값입니다.
    pub layout_insets: ComputedLayoutInsets,
    /// 같은 cascade 결과에서 얻은 computed `font-size` CSS px입니다.
    pub font_size_css_px: f32,
    /// `properties`와 같은 계산 결과에서 추출한 typed width·height·flex-basis입니다.
    pub layout_dimensions: ComputedLayoutDimensions,
    /// 현재 runtime layout profile에서 추출한 preferred width/height ratio와 기준 box입니다.
    pub layout_aspect_ratio: Option<ComputedLayoutAspectRatio>,
    /// 같은 Stylo computed-style revision에서 추출한 margin·padding·gap 값입니다.
    pub layout_spacing: ComputedLayoutSpacing,
    /// C11 runtime Grid profile에서만 설정하는 Stylo typed explicit tracks입니다.
    pub grid_layout: Option<ComputedCssGridLayout>,
    /// C11.2.1 profile에서만 설정하는 Stylo typed item placement입니다.
    pub grid_item_placement: Option<ComputedCssGridItemPlacement>,
    /// 같은 cascade 결과에서 `none`·`hidden` gate를 적용한 면별 border 폭입니다.
    pub layout_border: ComputedLayoutBorder,
    /// C13.1 overflow-clip runtime profile의 면별 solid border paint입니다.
    pub layout_border_paint: Option<ComputedBorderPaint>,
    /// 기본 HTML에서 하나라도 둥근 모서리가 있는 요소에만 설정하는 `border-radius` 값입니다.
    pub corner_radii: Option<crate::ComputedCornerRadii>,
    /// 기본 HTML에서 꾸미지 않은 `button`에만 설정합니다. 배치에는 `layout_border`를 쓰고 그릴 때만 모양을 바꿉니다.
    pub native_button: Option<ComputedNativeButton>,
    /// 기본 HTML의 목록 항목에만 설정하는 표시입니다. 이때 `display`의 계산값은 `block`으로 둡니다.
    pub list_item: Option<crate::ComputedListItem>,
    /// 기본 HTML에서만 설정하는 배경의 그러데이션과, 배경색을 칠하는 자리입니다.
    pub backgrounds: crate::ComputedBackgroundLayers,
    /// 기본 HTML에서만 설정하는 `box-shadow` 값입니다. 위에 있는 것부터 놓습니다.
    pub box_shadows: Vec<crate::ComputedBoxShadow>,
    /// 기본 HTML에서만 설정하는 `outline` 값입니다. 보이지 않으면 없습니다.
    pub outline: Option<crate::ComputedOutline>,
    /// Stylo가 reify한 layout 계산식입니다. 문자열이 아니라 Typed OM 트리에서 복사했습니다.
    pub layout_math_values: BTreeMap<String, ComputedCssMath>,
    /// S04 paint profile에서만 설정하는 Stylo 계산 배경색입니다.
    pub background_color: Option<OpaqueCssSrgb>,
    /// S04 또는 런타임 paint profile에서만 설정하는 투명/불투명 paint입니다.
    pub background_paint: Option<ComputedBackgroundPaint>,
    /// C19.1 computed-color profile에서만 설정하는 Stylo `color` 값입니다.
    pub computed_color: Option<ComputedCssColor>,
    /// C19.1 computed-color profile에서만 설정하는 Stylo `background-color` 값입니다.
    pub computed_background_color: Option<ComputedCssColor>,
    /// 기본 HTML의 글자를 그리는 profile에서만 설정하는 `text-decoration-color` 값입니다.
    pub text_decoration_color: Option<ComputedCssColor>,
    /// 기본 HTML의 `-webkit-text-fill-color`입니다. `currentcolor`이면 없습니다.
    pub text_fill_color: Option<ComputedCssColor>,
}

/// Computed preferred aspect ratio와 이를 적용할 box-sizing 기준입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedLayoutAspectRatio {
    pub ratio: f32,
    /// 비율을 이루는 두 수입니다. 나눗셈의 반올림이 크기에 섞이지 않게 따로 남깁니다.
    pub numerator: f32,
    pub denominator: f32,
    pub sizing_box: ComputedAspectRatioSizingBox,
}

/// CSS `aspect-ratio`가 sizing에 사용하는 기준 box입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedAspectRatioSizingBox {
    /// 일반 `<ratio>`가 사용하는 `box-sizing` 선택 box입니다.
    BoxSizing,
    /// `auto <ratio>`가 사용하는 content box입니다.
    ContentBox,
}

/// 유한한 범위 `[0, 1]`에 있는 CSS computed opacity입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedCssOpacity(f32);

/// C11.4의 제한 runtime fixture에서 같은 Stylo 결과의 specified/effective zoom입니다.
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedCssZoom {
    pub specified: f32,
    pub effective: f32,
}

impl ComputedCssOpacity {
    pub(crate) fn new(value: f32) -> Option<Self> {
        (value.is_finite() && (0.0..=1.0).contains(&value)).then_some(Self(value))
    }

    pub const fn value(self) -> f32 {
        self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CascadeDiagnostic {
    pub source_id: String,
    pub node_id: Option<NodeId>,
    pub diagnostic: CssParseDiagnostic,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComputedStyleSnapshot {
    pub profile: ComputedStyleProfile,
    pub viewport: CssViewport,
    pub style_revision: StyleRevision,
    pub generation: DocumentGeneration,
    pub document_revision: DocumentRevision,
    pub render_tree_revision: RenderTreeRevision,
    /// Stylo document root의 computed font-size CSS px입니다. synthetic HTML root도 포함합니다.
    pub document_root_font_size_css_px: f32,
    pub elements: Arc<[ComputedElementStyle]>,
    /// C11.4 track-sizing profile에서 source node와 함께 보존한 typed writing 값입니다.
    /// 다른 profile에서는 비어 있습니다.
    pub writing_styles: Arc<[(NodeId, WritingMode, TextOrientation)]>,
    pub diagnostics: Vec<CascadeDiagnostic>,
}

impl ComputedStyleSnapshot {
    /// 지정한 node의 C11.4 typed writing 값을 반환합니다.
    pub fn writing_style_for(&self, node_id: NodeId) -> Option<(WritingMode, TextOrientation)> {
        self.writing_styles
            .iter()
            .find_map(|(source_node, mode, orientation)| {
                (*source_node == node_id).then_some((*mode, *orientation))
            })
    }
}

/// computed-style snapshot을 만든 whitelist profile입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedStyleProfile {
    /// 컴파일 시 포함한 지원 HTML 요소 UA 규칙의 기본 computed-style snapshot입니다.
    SupportedElementsUaV1,
    /// C04.1의 5개 cascade 비교 속성입니다.
    BasicCascadeV1,
    /// C04.2의 제한 Taffy Flex 입력 속성입니다.
    FlexLayoutV1,
    /// C04.6의 Flex 입력과 네 방향 CSS margin입니다.
    FlexMarginV1,
    /// C04.7의 Flex margin 입력과 제한 scheme/pointer media query입니다.
    FlexMediaEnvironmentV1,
    /// C04.3의 Flex 입력과 제한 정렬 속성입니다.
    FlexAlignmentV1,
    /// C04.4의 Flex 정렬 입력과 제한 Cascade Layers입니다.
    FlexAlignmentCascadeLayersV1,
    /// S04의 Flex layout 속성과 불투명 `#RRGGBB` 배경 페인트입니다.
    S04FlexPaintV1,
    /// C04 runtime UA snapshot과 제한 CSS layout 입력을 한 cascade에서 계산합니다.
    RuntimeFlexLayoutV1,
    /// C04.10 runtime layout 입력과 완전 투명 또는 불투명 단색 배경 paint입니다.
    RuntimeFlexPaintV1,
    /// C05.1 사용자 지정 속성을 계산한 제한 runtime layout profile입니다.
    RuntimeFlexCustomPropertiesV1,
    /// 루트 HTML 세션에서 제한된 사용자 지정 속성과 viewport·OS scheme media를 계산합니다.
    RuntimeFlexCustomPropertiesMediaEnvironmentV1,
    /// C05.1 사용자 지정 속성과 단색 배경 paint를 계산한 제한 runtime profile입니다.
    RuntimeFlexCustomPropertiesPaintV1,
    /// C05.2 등록 사용자 지정 속성을 계산한 제한 runtime layout profile입니다.
    RuntimeFlexRegisteredPropertiesV1,
    /// C05.2 등록 사용자 지정 속성과 단색 배경 paint를 계산한 제한 runtime profile입니다.
    RuntimeFlexRegisteredPropertiesPaintV1,
    /// C08의 Block layout·배경 paint와 foreground/font computed 값을 위한 제한 runtime profile입니다.
    RuntimeBlockPaintV1,
    /// C04.12의 parsed root HTML에 한정한 Block layout·background paint profile입니다.
    RuntimeRootHtmlBlockPaintV1,
    /// C04.12의 parsed root HTML Block와 고정 Ahem direct-text paint profile입니다.
    RuntimeRootHtmlTextPaintV1,
    /// C19.1의 `<color>` computed values를 CSS Color 4 typed carrier로 보존하는 profile입니다.
    C19ComputedColorV1,
    /// C18.3의 image object sizing 입력을 C08 Block paint 입력과 분리해 계산합니다.
    RuntimeBlockImageV1,
    /// C09.1 일반 Block 흐름·containing block과 단색 배경 paint를 계산하는 제한 runtime profile입니다.
    RuntimeBlockFormattingV1,
    /// C12.2 Block absolute positioning과 기존 Block formatting 입력을 계산하는 runtime profile입니다.
    RuntimeBlockPositioningV1,
    /// C12.4의 혼합 Block/Flex positioning·stacking·단색 paint runtime profile입니다.
    RuntimeBlockFlexStackingV1,
    /// C13.1의 overflow 축과 clip margin을 포함하는 혼합 Block/Flex runtime profile입니다.
    RuntimeBlockFlexOverflowClipV1,
    /// C19.2의 부분 alpha와 그룹 투명도를 포함하는 C13.1 기반 runtime profile입니다.
    C19BoxPaintOpacityV1,
    /// C13.3의 overflow·overscroll·touch-action 입력을 포함하는 혼합 Block/Flex profile입니다.
    RuntimeBlockFlexScrollGestureV1,
    /// C11.1의 혼합 Block/Flex/Grid explicit-track runtime profile입니다.
    RuntimeBlockFlexGridV1,
    /// C11.2.1의 혼합 Block/Flex/Grid explicit-line runtime profile입니다.
    RuntimeBlockFlexGridPlacementV1,
    /// C11.2.2의 mixed placement와 sparse row implicit track runtime profile입니다.
    RuntimeBlockFlexGridAutoPlacementV1,
    /// C11.2.3의 dense/column placement와 positive implicit track runtime profile입니다.
    RuntimeBlockFlexGridAutoPlacementDenseV1,
    /// C11.3.1의 정수 repeat 확장과 line-name metadata를 포함하는 누적 Grid profile입니다.
    RuntimeBlockFlexGridTemplateV1,
    /// C11.4의 intrinsic track-sizing 입력을 포함하는 누적 Grid profile입니다.
    RuntimeBlockFlexGridTrackSizingV1,
}

impl ComputedElementStyle {
    /// 변환과 색상 필터가 고정 위치 자손의 기준을 만듭니다. 문서 루트의 필터는 예외입니다.
    pub fn holds_fixed(&self, root: NodeId) -> bool {
        self.transform.is_some() || (self.node_id != root && !self.color_filters.is_empty())
    }
}
