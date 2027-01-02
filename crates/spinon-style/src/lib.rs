//! 앱 바이너리에 포함하는 Spinon 기본 스타일 자원입니다.

use std::ffi::CStr;

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use stylo_dom::{
    compute_runtime_block_flex_grid_track_sizing_overflow_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_zoom_fixture_test_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_grid_track_sizing_overflow_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_zoom_fixture_test_inline_property,
};

mod c10_flex_baseline_css;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
mod c11_4_hyphens_css;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
mod c11_4_word_break_css;
mod computed_background;
mod computed_box_shadow;
mod computed_clip_path;
mod computed_corner_radii;
mod computed_css_color;
mod computed_list_item;
mod computed_object_position;
mod computed_outline;
mod computed_transform;
mod container_relative_units;
mod control_parts_css;
mod css_declarations;
mod font_relative_units;
mod inline_style;
mod media_css;
mod opaque_css_srgb;
mod prefixed_css;
mod s04_color_syntax;
mod standard_font;
pub use standard_font::CssStandardFont;
mod stylesheet_registry;
mod stylo_dom;
mod supports_css;
mod unread_css;
mod wcag_contrast;
mod webkit_box_css;

pub use computed_background::{
    ComputedBackgroundBox, ComputedBackgroundImage, ComputedBackgroundLayer,
    ComputedBackgroundLayers, ComputedBackgroundRepeat, ComputedGradient, ComputedGradientShape,
    ComputedGradientStop, ComputedLength, ComputedRadialSize,
};
pub use computed_box_shadow::ComputedBoxShadow;
pub use computed_clip_path::{ComputedClipPath, ResolvedClipPath};
pub use computed_corner_radii::ComputedCornerRadii;
pub use computed_css_color::{ComputedCssColor, ComputedCssColorSpace};
pub use computed_list_item::{ComputedListItem, ComputedListMarker};
pub use computed_object_position::ComputedObjectPosition;
pub use computed_outline::ComputedOutline;
pub use computed_transform::{ComputedTransform, CssPlaneTransform};
pub use inline_style::{InlineDeclaration, InlineOperation, InlineStyleError, inline_declaration};
pub use opaque_css_srgb::{ComputedBackgroundPaint, ComputedSrgbColor, OpaqueCssSrgb};
pub use stylesheet_registry::{
    CssOrigin, CssParseDiagnostic, CssomContext, CssomGroup, CssomInsertError, CssomRow, CssomRule,
    RegisteredStylesheet, StylesheetRegistry, StylesheetRegistryError, StylesheetSource,
    cssom_media_matches, cssom_media_queries, cssom_rule_for_insert, cssom_rule_parts,
    cssom_rule_tree, cssom_rules, cssom_selector, cssom_selector_in, cssom_tree_for_insert,
};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use stylo_dom::ComputedCssZoom;
pub use stylo_dom::{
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
    ComputedStyleSnapshot, CssCascadeError, CssColorScheme, CssMediaEnvironment, CssPageBackground,
    CssPageBackgroundError, CssPageColorSchemes, CssPointerCapabilities, CssPrimaryPointer,
    CssViewport, DomQuery, DomQueryError, FixedContainingBlockEffect, QueryEditor,
    RuntimeCascadeReuseStats, StyleTransitions, StyloDocument, StyloDocumentView, StyloDomError,
    StyloElement, StyloNode, TextValidity, TransitionEvent, TransitionEventKind,
    compute_c19_box_paint_opacity_cascade_with_stylesheets,
    compute_c19_computed_color_cascade_with_stylesheets, compute_flex_alignment_cascade,
    compute_flex_alignment_layers_cascade, compute_flex_layout_cascade,
    compute_flex_margin_cascade, compute_flex_media_environment_cascade,
    compute_runtime_block_flex_grid_auto_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_dense_auto_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_placement_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_template_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_cascade_with_stylesheets,
    compute_runtime_block_flex_overflow_clip_cascade_with_stylesheets,
    compute_runtime_block_flex_scroll_gesture_cascade_with_stylesheets,
    compute_runtime_block_flex_stacking_cascade_with_stylesheets,
    compute_runtime_block_formatting_cascade_with_stylesheets,
    compute_runtime_block_image_cascade_with_stylesheets, compute_runtime_block_paint_cascade,
    compute_runtime_block_paint_cascade_with_stylesheets,
    compute_runtime_block_positioning_cascade_with_stylesheets,
    compute_runtime_flex_custom_properties_cascade,
    compute_runtime_flex_custom_properties_cascade_with_stylesheets,
    compute_runtime_flex_custom_properties_media_environment_cascade_with_stylesheets,
    compute_runtime_flex_custom_properties_paint_cascade,
    compute_runtime_flex_custom_properties_paint_cascade_with_stylesheets,
    compute_runtime_flex_layout_cascade, compute_runtime_flex_paint_cascade,
    compute_runtime_flex_registered_properties_cascade_with_stylesheets,
    compute_runtime_flex_registered_properties_paint_cascade_with_stylesheets,
    compute_runtime_incremental_cascade_with_stylesheets,
    compute_runtime_root_html_block_paint_cascade_with_stylesheets,
    compute_runtime_root_html_text_paint_cascade_with_stylesheets,
    compute_runtime_root_html_text_paint_cascade_with_transitions, compute_s04_flex_paint_cascade,
    compute_supported_elements_ua_cascade, first_unsupported_runtime_block_display_inline_value,
    first_unsupported_runtime_block_display_stylesheet_value,
    first_unsupported_runtime_block_flex_grid_auto_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_dense_auto_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_inline_property,
    first_unsupported_runtime_block_flex_grid_placement_inline_property,
    first_unsupported_runtime_block_flex_grid_template_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_inline_property,
    first_unsupported_runtime_block_flex_overflow_clip_inline_property,
    first_unsupported_runtime_block_flex_scroll_gesture_inline_property,
    first_unsupported_runtime_block_flex_stacking_inline_property,
    first_unsupported_runtime_block_formatting_inline_property,
    first_unsupported_runtime_block_image_inline_property,
    first_unsupported_runtime_block_paint_inline_property,
    first_unsupported_runtime_block_positioning_inline_property,
    first_unsupported_runtime_custom_properties_inline_property,
    first_unsupported_runtime_custom_properties_paint_inline_property,
    first_unsupported_runtime_flex_paint_inline_property,
    first_unsupported_runtime_layout_inline_property,
    first_unsupported_runtime_root_html_block_paint_inline_property,
    first_unsupported_runtime_root_html_inline_property, query_dom, query_dom_with_editor,
    query_text_validity,
};
pub use wcag_contrast::{FinalOpaqueSrgb, FinalOpaqueSrgbError, wcag_22_contrast_ratio};

/// 지원 HTML 요소 기본 스타일 프로필의 초안 식별자입니다.
pub const UA_STYLESHEET_PROFILE_ID: &CStr = c"spinon-html-ua/0.1.0-draft";

/// 컴파일 시 앱 바이너리에 포함하는 기본 스타일 규칙입니다.
pub const UA_STYLESHEET: &str = include_str!("../resources/ua/supported-elements-v0.css");
