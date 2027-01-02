use spinon_core::{NodeId, StyleRevision};
use std::{error::Error, fmt};
use style::properties::LonghandId;

#[cfg(test)]
use crate::UA_STYLESHEET;
use crate::{StylesheetRegistryError, StylesheetSource};

use super::StyloDocumentView;
mod color_filters;
mod cssom;
mod device;
mod incremental;
mod initial_only;
mod margin;
mod page_background;
mod runtime_block_display;
mod runtime_grid;
mod runtime_layout;
mod runtime_overflow;
mod runtime_paint;
mod runtime_scroll_gesture;
mod runtime_stacking;
mod s04;
mod snapshot;
mod transitions;
mod ua_baseline;

pub(super) const MAX_COMPUTED_GRID_TRACKS: usize = 10_000;

pub(crate) use initial_only::DrawnDeclarations;

pub(crate) use device::{
    acquire_cssom_preferences, acquire_standard_stylo_preferences, enable_root_html_preferences,
    initialize_stylo_preferences, media_applies,
};

pub use incremental::{
    RuntimeCascadeReuseStats, compute_runtime_incremental_cascade_with_stylesheets,
};
pub use runtime_block_display::{
    first_unsupported_runtime_block_display_inline_value,
    first_unsupported_runtime_block_display_stylesheet_value,
};
pub use runtime_grid::{
    compute_runtime_block_flex_grid_auto_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_dense_auto_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_template_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_grid_auto_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_dense_auto_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_inline_property,
    first_unsupported_runtime_block_flex_grid_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_template_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_inline_property,
};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use runtime_grid::{
    compute_runtime_block_flex_grid_track_sizing_overflow_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_zoom_fixture_test_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_grid_track_sizing_overflow_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_zoom_fixture_test_inline_property,
};
pub use runtime_layout::{
    compute_runtime_flex_custom_properties_cascade,
    compute_runtime_flex_custom_properties_cascade_with_stylesheets,
    compute_runtime_flex_custom_properties_media_environment_cascade_with_stylesheets,
    compute_runtime_flex_layout_cascade,
    compute_runtime_flex_registered_properties_cascade_with_stylesheets,
    first_unsupported_runtime_custom_properties_inline_property,
    first_unsupported_runtime_custom_properties_paint_inline_property,
    first_unsupported_runtime_layout_inline_property,
    first_unsupported_runtime_root_html_inline_property,
};
pub use runtime_overflow::{
    compute_c19_box_paint_opacity_cascade_with_stylesheets,
    compute_runtime_block_flex_overflow_clip_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_overflow_clip_inline_property,
};
pub use runtime_paint::{
    compute_c19_computed_color_cascade_with_stylesheets,
    compute_runtime_block_formatting_cascade_with_stylesheets,
    compute_runtime_block_image_cascade_with_stylesheets, compute_runtime_block_paint_cascade,
    compute_runtime_block_paint_cascade_with_stylesheets,
    compute_runtime_block_positioning_cascade_with_stylesheets,
    compute_runtime_flex_custom_properties_paint_cascade,
    compute_runtime_flex_custom_properties_paint_cascade_with_stylesheets,
    compute_runtime_flex_paint_cascade,
    compute_runtime_flex_registered_properties_paint_cascade_with_stylesheets,
    compute_runtime_root_html_block_paint_cascade_with_stylesheets,
    compute_runtime_root_html_text_paint_cascade_with_stylesheets,
    compute_runtime_root_html_text_paint_cascade_with_transitions,
    first_unsupported_runtime_block_formatting_inline_property,
    first_unsupported_runtime_block_image_inline_property,
    first_unsupported_runtime_block_paint_inline_property,
    first_unsupported_runtime_block_positioning_inline_property,
    first_unsupported_runtime_flex_paint_inline_property,
    first_unsupported_runtime_root_html_block_paint_inline_property,
};
pub use runtime_scroll_gesture::{
    compute_runtime_block_flex_scroll_gesture_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_scroll_gesture_inline_property,
};
pub use runtime_stacking::{
    compute_runtime_block_flex_stacking_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_stacking_inline_property,
};
pub use transitions::{StyleTransitions, TransitionEvent, TransitionEventKind};

#[cfg(test)]
#[path = "cascade/ua_baseline_tests.rs"]
mod ua_baseline_tests;

#[cfg(test)]
#[path = "cascade/ua_incremental_profile_tests.rs"]
mod ua_incremental_profile_tests;

#[cfg(test)]
#[path = "cascade/runtime_stacking_tests.rs"]
mod runtime_stacking_tests;

#[cfg(test)]
#[path = "cascade/runtime_overflow_tests.rs"]
mod runtime_overflow_tests;

#[cfg(test)]
#[path = "cascade/runtime_scroll_gesture_tests.rs"]
mod runtime_scroll_gesture_tests;

#[cfg(test)]
#[path = "cascade/runtime_grid_tests.rs"]
mod runtime_grid_tests;

#[cfg(test)]
#[path = "cascade/font_relative_units_tests.rs"]
mod font_relative_units_tests;

#[cfg(test)]
#[path = "cascade/container_relative_units_tests.rs"]
mod container_relative_units_tests;

#[cfg(test)]
#[path = "cascade/typed_css_math_tests.rs"]
mod typed_css_math_tests;

pub use margin::compute_flex_margin_cascade;
pub use margin::compute_flex_media_environment_cascade;
pub use page_background::{CssPageBackground, CssPageBackgroundError, CssPageColorSchemes};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use snapshot::ComputedCssZoom;
pub use snapshot::{
    CascadeDiagnostic, ComputedAspectRatioSizingBox, ComputedBlockKind, ComputedBorderPaint,
    ComputedBorderStyle, ComputedCssDimension, ComputedCssEdges, ComputedCssGridArea,
    ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRepeat,
    ComputedCssGridAutoRepeatMode, ComputedCssGridAutoRows, ComputedCssGridItemPlacement,
    ComputedCssGridLayout, ComputedCssGridPlacement, ComputedCssGridTemplateAreas,
    ComputedCssGridTrackBreadth, ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize,
    ComputedCssMath, ComputedCssMaxSize, ComputedCssOpacity, ComputedCssOverflow,
    ComputedCssOverflowClipMargin, ComputedCssOverflowVisualBox, ComputedCssOverscrollBehavior,
    ComputedCssPosition, ComputedCssSpacingValue, ComputedCssTouchAction, ComputedCssVerticalAlign,
    ComputedCssVisibility, ComputedCssZIndex, ComputedElementStyle, ComputedGeneratedBox,
    ComputedLayoutAspectRatio, ComputedLayoutBorder, ComputedLayoutDimensions,
    ComputedLayoutInsets, ComputedLayoutSpacing, ComputedNativeButton, ComputedStyleProfile,
    ComputedStyleSnapshot, CssColorScheme, CssMediaEnvironment, CssPointerCapabilities,
    CssPrimaryPointer, CssViewport, FixedContainingBlockEffect,
};
pub use ua_baseline::compute_supported_elements_ua_cascade;

const UA_STYLESHEET_ID: &str = "spinon-ua-supported-elements-v0";
const UA_STYLESHEET_URL: &str = "https://spinon.invalid/ua/supported-elements-v0.css";
// C04.1 전용 계산 profile은 fixture가 소비하며 제품 runtime 연결은 아직 없습니다.
#[allow(dead_code)]
const BASIC_CASCADE_PROPERTIES: &[(&str, LonghandId)] = &[
    ("display", LonghandId::Display),
    ("color", LonghandId::Color),
    ("font-size", LonghandId::FontSize),
    ("font-weight", LonghandId::FontWeight),
    ("margin-top", LonghandId::MarginTop),
];

const FLEX_LAYOUT_PROPERTIES: &[(&str, LonghandId)] = &[
    ("display", LonghandId::Display),
    ("box-sizing", LonghandId::BoxSizing),
    ("width", LonghandId::Width),
    ("height", LonghandId::Height),
    ("flex-direction", LonghandId::FlexDirection),
    ("flex-grow", LonghandId::FlexGrow),
    ("flex-shrink", LonghandId::FlexShrink),
    ("flex-basis", LonghandId::FlexBasis),
    ("direction", LonghandId::Direction),
    ("row-gap", LonghandId::RowGap),
    ("column-gap", LonghandId::ColumnGap),
];

const FLEX_LAYOUT_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "box-sizing",
    "width",
    "height",
    "flex-direction",
    "flex-grow",
    "flex-shrink",
    "flex-basis",
    "direction",
    "row-gap",
    "column-gap",
];

const FLEX_ALIGNMENT_PROPERTIES: &[(&str, LonghandId)] = &[
    ("display", LonghandId::Display),
    ("box-sizing", LonghandId::BoxSizing),
    ("width", LonghandId::Width),
    ("height", LonghandId::Height),
    ("flex-direction", LonghandId::FlexDirection),
    ("flex-grow", LonghandId::FlexGrow),
    ("flex-shrink", LonghandId::FlexShrink),
    ("flex-basis", LonghandId::FlexBasis),
    ("direction", LonghandId::Direction),
    ("row-gap", LonghandId::RowGap),
    ("column-gap", LonghandId::ColumnGap),
    ("align-items", LonghandId::AlignItems),
    ("justify-content", LonghandId::JustifyContent),
];

const FLEX_ALIGNMENT_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "box-sizing",
    "width",
    "height",
    "flex-direction",
    "flex-grow",
    "flex-shrink",
    "flex-basis",
    "direction",
    "row-gap",
    "column-gap",
    "align-items",
    "justify-content",
];

#[derive(Debug)]
pub enum CssCascadeError {
    InvalidViewport,
    InvalidMediaEnvironment,
    /// computed font-size를 유한한 음이 아닌 CSS px로 바꿀 수 없습니다.
    InvalidComputedFontSize {
        node: Option<NodeId>,
    },
    /// 값이 실제 플랫폼 font metrics에 의존하지만 현재 metric provider가 고정 placeholder입니다.
    UnsupportedFontMetricUnit {
        source_id: String,
        node: Option<NodeId>,
        unit: String,
    },
    /// 크기 기준 상자를 지원하지 않는 프로필의 컨테이너 상대 길이입니다.
    UnsupportedContainerRelativeUnit {
        source_id: String,
        node: Option<NodeId>,
        unit: String,
    },
    /// 합성 cascade 전용 html/body 상자의 미지원 레이아웃 변경을 조용히 버리지 않습니다.
    UnsupportedSyntheticDocumentStyle {
        element: &'static str,
        property: &'static str,
        value: String,
    },
    /// font metric 검사기가 CSS token stream을 안전하게 끝까지 읽지 못했습니다.
    InvalidFontMetricInput {
        source_id: String,
        node: Option<NodeId>,
    },
    /// container-relative unit 검사기가 CSS token stream을 안전하게 끝까지 읽지 못했습니다.
    InvalidContainerRelativeUnitInput {
        source_id: String,
        node: Option<NodeId>,
    },
    InvalidStylesheetOrigin {
        id: String,
    },
    StyloViewRebuild(crate::stylo_dom::StyloDomError),
    /// C11.4 writing-mode preference 아래의 Stylo view 재구성에 실패했습니다.
    OrthogonalWritingModeViewRebuild(crate::stylo_dom::StyloDomError),
    /// C11.4 inline preflight에서 track-sizing profile 밖 속성을 찾았습니다.
    UnsupportedInlineAuthorProperty {
        node: NodeId,
        property: String,
    },
    /// C11.4 inline declaration preflight에서 CSS 입력 전체를 검사하지 못했습니다.
    InlineAuthorPropertyPreflightFailed {
        node: NodeId,
    },
    UnsupportedAuthorCss {
        stylesheet_id: String,
        feature: String,
    },
    UnsupportedTouchActionValue {
        source_id: String,
        node: Option<NodeId>,
        value: String,
    },
    IncrementalReuseUnavailable,
    AuthorStylesheetDiagnostic {
        stylesheet_id: String,
        line: u32,
        column: u32,
        message: String,
    },
    UnsupportedComputedBackgroundColor {
        node: NodeId,
        reason: String,
    },
    UnsupportedComputedCssColor {
        node: NodeId,
        property: &'static str,
        reason: String,
    },
    UnsupportedComputedBorderColor {
        node: NodeId,
        property: &'static str,
        reason: String,
    },
    UnsupportedComputedBorderStyle {
        node: NodeId,
        property: &'static str,
        value: String,
    },
    UnsupportedComputedOpacity {
        node: NodeId,
        value: f32,
    },
    /// 현재 layout bridge가 의미를 보존할 수 없는 computed `aspect-ratio`입니다.
    UnsupportedComputedAspectRatio {
        node: NodeId,
        reason: String,
    },
    /// C11.1 Grid 입력이 명시 track 제한으로 안전하게 표현되지 않습니다.
    UnsupportedComputedGridValue {
        node: NodeId,
        property: &'static str,
        value: String,
    },
    /// 지원하지 않는 속성의 계산한 값이 초기값과 다릅니다.
    UnsupportedComputedProperty {
        node: NodeId,
        property: &'static str,
        value: String,
    },
    /// C11.4에서 제한된 typed snapshot으로 변환할 수 없는 computed `writing-mode`입니다.
    UnsupportedComputedWritingMode {
        node: NodeId,
        value: String,
    },
    /// C11.4에서 제한된 typed snapshot으로 변환할 수 없는 computed `text-orientation`입니다.
    UnsupportedComputedTextOrientation {
        node: NodeId,
        value: String,
    },
    /// computed Grid track·line-name·area 목록의 저장 공간을 예약하지 못했습니다.
    GridAllocationFailure {
        node: NodeId,
        property: &'static str,
    },
    StylesheetRegistry(StylesheetRegistryError),
}

impl fmt::Display for CssCascadeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidViewport => {
                formatter.write_str("CSS viewport 크기와 배율은 유한한 양수여야 합니다")
            }
            Self::InvalidMediaEnvironment => {
                formatter.write_str("CSS media 환경의 primary·전체 포인터 기능이 모순됩니다")
            }
            Self::InvalidComputedFontSize { node } => {
                write!(
                    formatter,
                    "computed font-size가 유한한 CSS px가 아닙니다: {node:?}"
                )
            }
            Self::UnsupportedFontMetricUnit {
                source_id,
                node,
                unit,
            } => write!(
                formatter,
                "{source_id}의 font metric 단위 {unit}은 현재 지원하지 않습니다: {node:?}"
            ),
            Self::UnsupportedContainerRelativeUnit {
                source_id,
                node,
                unit,
            } => write!(
                formatter,
                "{source_id}의 container 상대 단위 {unit}은 현재 프로필에서 사용할 수 없습니다: {node:?}"
            ),
            Self::UnsupportedSyntheticDocumentStyle {
                element,
                property,
                value,
            } => write!(
                formatter,
                "합성 {element}은 cascade 전용이라 {property}: {value} 레이아웃을 지원하지 않습니다"
            ),
            Self::InvalidFontMetricInput { source_id, node } => write!(
                formatter,
                "{source_id}의 CSS 단위 입력을 안전하게 검사할 수 없습니다: {node:?}"
            ),
            Self::InvalidContainerRelativeUnitInput { source_id, node } => write!(
                formatter,
                "{source_id}의 container 단위 입력을 안전하게 검사할 수 없습니다: {node:?}"
            ),
            Self::InvalidStylesheetOrigin { id } => {
                write!(
                    formatter,
                    "author stylesheet의 origin이 잘못되었습니다: {id}"
                )
            }
            Self::StyloViewRebuild(error) => {
                write!(
                    formatter,
                    "C13.3 profile용 Stylo view를 다시 만들 수 없습니다: {error}"
                )
            }
            Self::OrthogonalWritingModeViewRebuild(error) => write!(
                formatter,
                "C11.4 profile용 Stylo view를 다시 만들 수 없습니다: {error}"
            ),
            Self::UnsupportedInlineAuthorProperty { node, property } => write!(
                formatter,
                "노드 {node}의 inline {property} 속성은 C11.4 track-sizing profile에서 지원하지 않습니다"
            ),
            Self::InlineAuthorPropertyPreflightFailed { node } => write!(
                formatter,
                "노드 {node}의 inline CSS를 C11.4 author-property preflight에서 완전히 검사하지 못했습니다"
            ),
            Self::UnsupportedAuthorCss {
                stylesheet_id,
                feature,
            } => write!(
                formatter,
                "stylesheet {stylesheet_id}가 지원 CSS 입력 profile 밖 기능을 사용합니다: {feature}"
            ),
            Self::UnsupportedTouchActionValue {
                source_id,
                node,
                value,
            } => write!(
                formatter,
                "{source_id}의 touch-action 값 {value}은 현재 Stylo profile에서 안전하게 보존할 수 없습니다: {node:?}"
            ),
            Self::IncrementalReuseUnavailable => {
                formatter.write_str("증분 cascade 재사용 조건이 맞지 않습니다")
            }
            Self::AuthorStylesheetDiagnostic {
                stylesheet_id,
                line,
                column,
                message,
            } => write!(
                formatter,
                "stylesheet {stylesheet_id}:{line}:{column} 파싱 진단: {message}"
            ),
            Self::UnsupportedComputedBackgroundColor { node, reason } => write!(
                formatter,
                "노드 {node}의 계산 background-color를 S04 불투명 sRGB로 변환할 수 없습니다: {reason}"
            ),
            Self::UnsupportedComputedCssColor {
                node,
                property,
                reason,
            } => write!(
                formatter,
                "노드 {node}의 계산 {property}를 C19.1 CSS Color carrier로 표현할 수 없습니다: {reason}"
            ),
            Self::UnsupportedComputedBorderColor {
                node,
                property,
                reason,
            } => write!(
                formatter,
                "노드 {node}의 계산 {property}를 solid runtime border paint로 변환할 수 없습니다: {reason}"
            ),
            Self::UnsupportedComputedBorderStyle {
                node,
                property,
                value,
            } => write!(
                formatter,
                "노드 {node}의 border 속성 {property} 값 {value:?}는 현재 solid runtime paint에서 지원하지 않습니다"
            ),
            Self::UnsupportedComputedOpacity { node, value } => write!(
                formatter,
                "노드 {node}의 computed opacity가 유효한 0..1 값이 아닙니다: {value}"
            ),
            Self::UnsupportedComputedAspectRatio { node, reason } => write!(
                formatter,
                "노드 {node}의 computed aspect-ratio를 현재 layout 계약으로 표현할 수 없습니다: {reason}"
            ),
            Self::UnsupportedComputedGridValue {
                node,
                property,
                value,
            } => write!(
                formatter,
                "노드 {node}의 Grid 속성 {property} 값 {value:?}를 현재 explicit-track profile로 표현할 수 없습니다"
            ),
            Self::UnsupportedComputedProperty {
                node,
                property,
                value,
            } => write!(
                formatter,
                "노드 {node}의 {property} 값 {value:?}를 지원하지 않습니다"
            ),
            Self::UnsupportedComputedWritingMode { node, value } => write!(
                formatter,
                "노드 {node}의 computed writing-mode 값 {value:?}는 C11.4 track-sizing profile에서 지원하지 않습니다"
            ),
            Self::UnsupportedComputedTextOrientation { node, value } => write!(
                formatter,
                "노드 {node}의 computed text-orientation 값 {value:?}는 C11.4 track-sizing profile에서 지원하지 않습니다"
            ),
            Self::GridAllocationFailure { node, property } => write!(
                formatter,
                "노드 {node}의 Grid 속성 {property} 저장 공간을 예약하지 못했습니다"
            ),
            Self::StylesheetRegistry(error) => error.fmt(formatter),
        }
    }
}

impl Error for CssCascadeError {}

impl From<StylesheetRegistryError> for CssCascadeError {
    fn from(error: StylesheetRegistryError) -> Self {
        Self::StylesheetRegistry(error)
    }
}

/// 고정 viewport에서 한 문서 snapshot 전체의 제한된 computed style을 계산합니다.
// C04.1 전용 계산 entrypoint는 fixture 검증에서 호출합니다.
#[allow(dead_code)]
pub(crate) fn compute_basic_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        StyleRevision::default(),
        BASIC_CASCADE_PROPERTIES,
        ComputedStyleProfile::BasicCascadeV1,
    )
}

/// C04.2 Flex adapter가 사용하는 제한 computed-style snapshot을 계산합니다.
pub fn compute_flex_layout_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        FLEX_LAYOUT_PROPERTIES,
        ComputedStyleProfile::FlexLayoutV1,
    )
}

/// C04.3 Flex alignment adapter가 사용하는 제한 computed-style snapshot을 계산합니다.
pub fn compute_flex_alignment_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        FLEX_ALIGNMENT_PROPERTIES,
        ComputedStyleProfile::FlexAlignmentV1,
    )
}

/// C04.4의 Cascade Layers를 허용하는 제한 Flex alignment snapshot을 계산합니다.
pub fn compute_flex_alignment_layers_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        FLEX_ALIGNMENT_PROPERTIES,
        ComputedStyleProfile::FlexAlignmentCascadeLayersV1,
    )
}

/// S04 고정 fixture용 Flex layout 및 불투명 배경색 계산 style을 계산합니다.
pub fn compute_s04_flex_paint_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        s04::S04_FLEX_PAINT_PROPERTIES,
        ComputedStyleProfile::S04FlexPaintV1,
    )
}

fn compute_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    properties: &[(&str, LonghandId)],
    profile: ComputedStyleProfile,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade_with_additional_user_agent_stylesheets(
        view,
        &[],
        author_stylesheets,
        viewport,
        style_revision,
        properties,
        profile,
    )
}

fn compute_cascade_with_author_properties_override(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    properties: &[(&str, LonghandId)],
    profile: ComputedStyleProfile,
    options: CascadeOptions<'_>,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade_with_options(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        properties,
        profile,
        options,
    )
}

struct CascadeOptions<'a> {
    additional_user_agent_stylesheets: &'a [StylesheetSource],
    author_properties_override: Option<&'a [&'a str]>,
    allow_visibility_collapse: bool,
    transitions: Option<transitions::TransitionUpdate<'a>>,
}

fn compute_cascade_with_additional_user_agent_stylesheets(
    view: &StyloDocumentView,
    additional_user_agent_stylesheets: &[StylesheetSource],
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    properties: &[(&str, LonghandId)],
    profile: ComputedStyleProfile,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    compute_cascade_with_options(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        properties,
        profile,
        CascadeOptions {
            additional_user_agent_stylesheets,
            author_properties_override: None,
            allow_visibility_collapse: false,
            transitions: None,
        },
    )
}

fn compute_cascade_with_options(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    properties: &[(&str, LonghandId)],
    profile: ComputedStyleProfile,
    options: CascadeOptions<'_>,
) -> Result<ComputedStyleSnapshot, CssCascadeError> {
    incremental::compute_cascade_with_reuse(incremental::CascadeComputeRequest {
        view,
        additional_user_agent_stylesheets: options.additional_user_agent_stylesheets,
        author_stylesheets,
        viewport,
        style_revision,
        properties,
        profile,
        author_properties_override: options.author_properties_override,
        allow_visibility_collapse: options.allow_visibility_collapse,
        reuse: None,
        transitions: options.transitions,
    })
    .and_then(|result| match result {
        Some((snapshot, _)) => Ok(snapshot),
        None => Err(CssCascadeError::IncrementalReuseUnavailable),
    })
}

#[cfg(test)]
#[path = "cascade/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cascade/media_environment_tests.rs"]
mod media_environment_tests;

#[cfg(test)]
#[path = "cascade/runtime_layout_tests.rs"]
mod runtime_layout_tests;

#[cfg(test)]
#[path = "cascade/c10_flex_distribution_tests.rs"]
mod c10_flex_distribution_tests;

#[cfg(test)]
#[path = "cascade/custom_properties_tests.rs"]
mod custom_properties_tests;

#[cfg(test)]
#[path = "cascade/incremental_tests.rs"]
mod incremental_tests;

#[cfg(test)]
#[path = "cascade/registered_properties_tests.rs"]
mod registered_properties_tests;
