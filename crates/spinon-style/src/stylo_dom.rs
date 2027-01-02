mod cascade;
mod containers;
mod document;
mod element;
mod form_controls;
mod image_dimensions;
mod node;
mod query;
pub use form_controls::TextValidity;
pub use query::{
    DomQuery, DomQueryError, QueryEditor, query_dom, query_dom_with_editor, query_text_validity,
};
mod selectors;
mod style;

pub(crate) use cascade::{
    DrawnDeclarations, acquire_cssom_preferences, acquire_standard_stylo_preferences,
    enable_root_html_preferences, initialize_stylo_preferences, media_applies,
};

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use cascade::ComputedCssZoom;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use cascade::{
    compute_runtime_block_flex_grid_track_sizing_overflow_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_cascade_with_stylesheets,
    compute_runtime_block_flex_grid_track_sizing_zoom_fixture_test_cascade_with_stylesheets,
    first_unsupported_runtime_block_flex_grid_track_sizing_overflow_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_visibility_collapse_fixture_test_inline_property,
    first_unsupported_runtime_block_flex_grid_track_sizing_zoom_fixture_test_inline_property,
};

#[cfg(test)]
mod tests;

pub use cascade::{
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
    CssViewport, FixedContainingBlockEffect, RuntimeCascadeReuseStats, StyleTransitions,
    TransitionEvent, TransitionEventKind, compute_c19_box_paint_opacity_cascade_with_stylesheets,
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
    first_unsupported_runtime_root_html_inline_property,
};
pub use document::{StyloDocument, StyloDocumentView, StyloDomError};
pub use element::StyloElement;
pub use node::StyloNode;
