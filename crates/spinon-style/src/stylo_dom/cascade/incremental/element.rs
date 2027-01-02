use selectors::matching::{
    MatchingContext, MatchingForInvalidation, MatchingMode, NeedsSelectorFlags, SelectorCaches,
};
use std::collections::{BTreeMap, HashMap};

use spinon_core::NodeId;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use style::{Atom, custom_properties::Name};
use style::{
    applicable_declarations::ApplicableDeclarationList,
    context::{CascadeInputs, TreeCountingCaches},
    dom::TElement,
    properties::{
        ComputedValues, FirstLineReparenting, LonghandId, PropertyDeclarationBlock,
        PropertyDeclarationId,
    },
    rule_cache::RuleCacheConditions,
    rule_tree::{RuleCascadeFlags, StrongRuleNode},
    selector_parser::{PseudoElement, SelectorImpl},
    shared_lock::StylesheetGuards,
    stylist::{RuleInclusion, Stylist},
    values::specified::font::KeywordInfo,
};

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use super::super::ComputedCssZoom;
use super::super::{
    ComputedBlockKind, ComputedCssMath, ComputedCssOpacity, ComputedCssOverflow,
    ComputedCssOverflowClipMargin, ComputedCssOverflowVisualBox, ComputedCssOverscrollBehavior,
    ComputedCssPosition, ComputedCssTouchAction, ComputedCssVisibility, ComputedCssZIndex,
    ComputedElementStyle, ComputedStyleProfile, CssCascadeError, CssViewport,
    FixedContainingBlockEffect, runtime_paint,
};
use super::dimensions::{computed_layout_dimensions, computed_layout_math_values};
use super::native_button::control_display;
use super::source_border::{
    CssLengthContext, computed_border_width_values, winning_border_width_sources,
};
use super::source_font_size::{
    inheriting_font_size, unrounded_font_size, with_font_size, with_transition_rule,
};
use super::source_math::winning_layout_math_values;
use super::source_word_break::{WordBreakSource, winning_word_break_source};
use super::spacing::{computed_layout_insets, computed_layout_spacing};
use super::vertical_align::computed_vertical_align;
use super::webkit_box::{WebkitBox, crosses_ink, text_fill, webkit_box};
use super::{
    computed_aspect_ratio_serialization, computed_layout_aspect_ratio, computed_layout_border,
};
use crate::StyloElement;

pub(super) fn computed_element_output(
    properties: &[(&str, LonghandId)],
    profile: ComputedStyleProfile,
    computed: &ComputedValues,
    node_id: NodeId,
    ancestor_hidden: bool,
    source_overrides: ComputedElementSourceOverrides,
) -> Result<ComputedElementStyle, CssCascadeError> {
    let ComputedElementSourceOverrides {
        is_html_image,
        math_values: source_math,
        border_widths: source_border_widths,
        device_pixel_css_px,
        word_break_is_break_word,
        has_control_look,
    } = source_overrides;
    let background = runtime_paint::computed_background_for_profile(profile, computed, node_id)?;
    let (computed_color, computed_background_color) =
        runtime_paint::computed_color_for_profile(profile, computed, node_id)?;
    let text_fill_color = (profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1)
        .then(|| runtime_paint::computed_text_fill_color(text_fill(computed), node_id))
        .transpose()?
        .flatten();
    let text_decoration_color =
        runtime_paint::computed_text_decoration_color(profile, computed, node_id, text_fill_color)?;
    let font_size_css_px = computed.get_font().clone_font_size().computed_size().px();
    let layout_border =
        computed_layout_border(computed, &source_border_widths, device_pixel_css_px);
    let has_overflow = matches!(
        profile,
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    );
    let layout_border_paint = has_overflow
        .then(|| {
            let border_paint = match profile {
                ComputedStyleProfile::C19BoxPaintOpacityV1 => {
                    runtime_paint::computed_c19_runtime_border_paint
                }
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                    runtime_paint::computed_root_html_border_paint
                }
                _ => runtime_paint::computed_runtime_border_paint,
            };
            border_paint(computed, node_id, layout_border)
        })
        .transpose()?;
    let layout_position = match computed.clone_position() {
        style::values::computed::PositionProperty::Static => ComputedCssPosition::Static,
        style::values::computed::PositionProperty::Relative => ComputedCssPosition::Relative,
        style::values::computed::PositionProperty::Absolute => ComputedCssPosition::Absolute,
        style::values::computed::PositionProperty::Fixed => ComputedCssPosition::Fixed,
        style::values::computed::PositionProperty::Sticky => ComputedCssPosition::Sticky,
    };
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let c11_4_zoom =
        (profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1).then(|| {
            ComputedCssZoom {
                specified: computed.clone_zoom().value(),
                effective: computed.effective_zoom.value(),
            }
        });
    let fixed_containing_block_effects = fixed_containing_block_effects(computed);
    let has_stacking = matches!(
        profile,
        ComputedStyleProfile::RuntimeBlockFlexStackingV1
            | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    );
    let stacking_z_index = has_stacking.then(|| match computed.clone_z_index() {
        style::values::computed::ZIndex::Auto => ComputedCssZIndex::Auto,
        style::values::computed::ZIndex::Integer(value) => ComputedCssZIndex::Integer(value),
    });
    let stacking_opacity = has_stacking
        .then(|| {
            let opacity = computed.clone_opacity();
            ComputedCssOpacity::new(opacity).ok_or(CssCascadeError::UnsupportedComputedOpacity {
                node: node_id,
                value: opacity,
            })
        })
        .transpose()?;
    let stacking_visibility = has_stacking.then(|| match computed.clone_visibility() {
        style::properties::longhands::visibility::computed_value::T::Visible => {
            ComputedCssVisibility::Visible
        }
        style::properties::longhands::visibility::computed_value::T::Hidden => {
            ComputedCssVisibility::Hidden
        }
        style::properties::longhands::visibility::computed_value::T::Collapse => {
            ComputedCssVisibility::Collapse
        }
    });
    let layout_overflow_x = has_overflow.then(|| computed_overflow(computed.clone_overflow_x()));
    let layout_overflow_y = has_overflow.then(|| computed_overflow(computed.clone_overflow_y()));
    let overflow_clip_margin = has_overflow.then(|| {
        let value = computed.clone_overflow_clip_margin();
        ComputedCssOverflowClipMargin {
            visual_box: match value.visual_box {
                style::values::generics::box_::OverflowClipMarginBox::ContentBox => {
                    ComputedCssOverflowVisualBox::ContentBox
                }
                style::values::generics::box_::OverflowClipMarginBox::PaddingBox => {
                    ComputedCssOverflowVisualBox::PaddingBox
                }
                style::values::generics::box_::OverflowClipMarginBox::BorderBox => {
                    ComputedCssOverflowVisualBox::BorderBox
                }
            },
            offset_css_px: value.offset.px(),
        }
    });
    let has_scroll_gesture = profile == ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1;
    let has_overscroll =
        has_scroll_gesture || profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    let input_overscroll_behavior_x = has_overscroll
        .then(|| computed_overscroll_behavior(computed.clone_overscroll_behavior_x()));
    let input_overscroll_behavior_y = has_overscroll
        .then(|| computed_overscroll_behavior(computed.clone_overscroll_behavior_y()));
    let input_touch_action =
        has_scroll_gesture.then(|| computed_touch_action(computed.clone_touch_action()));
    let layout_aspect_ratio = if matches!(
        profile,
        ComputedStyleProfile::RuntimeFlexLayoutV1
            | ComputedStyleProfile::RuntimeFlexPaintV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
            | ComputedStyleProfile::RuntimeBlockPositioningV1
            | ComputedStyleProfile::RuntimeBlockFlexStackingV1
            | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    ) {
        computed_layout_aspect_ratio(computed, node_id, profile, is_html_image)?
    } else {
        None
    };
    let mut computed_properties = properties
        .iter()
        .map(|(name, id)| {
            (
                (*name).to_owned(),
                computed.computed_value_to_string(PropertyDeclarationId::Longhand(*id)),
            )
        })
        .collect::<BTreeMap<_, _>>();
    if word_break_is_break_word && computed_properties.contains_key("word-break") {
        computed_properties.insert("word-break".to_owned(), "break-word".to_owned());
    }
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    if profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        && let Some(value) = computed_hyphens_alias_value(computed)
    {
        computed_properties.insert("hyphens".to_owned(), value);
    }
    if computed_properties.contains_key("aspect-ratio") {
        computed_properties.insert(
            "aspect-ratio".to_owned(),
            computed_aspect_ratio_serialization(computed),
        );
    }
    let is_root_html = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    // Flex·Grid 자식이나 절대 위치 요소는 이미 Stylo가 블록으로 바꿨다.
    // 내부 배치용 display와 분리해야 목록과 글 사이 상자의 계산값을 잃지 않는다.
    let cssom_display = computed_properties
        .get("display")
        .and_then(|value| ComputedElementStyle::display_keyword(value));
    let webkit_box = webkit_box(computed);
    let max_lines = match webkit_box {
        Some(WebkitBox::Clamped(lines)) if is_root_html => Some(lines),
        _ => None,
    };
    let is_text_column = is_root_html && matches!(webkit_box, Some(WebkitBox::Column));
    // 목록 항목은 표시를 빼면 블록과 똑같이 배치한다.
    let list_item = (is_root_html && webkit_box.is_none() && !has_control_look)
        .then(|| runtime_paint::computed_list_item(computed))
        .flatten();
    if max_lines.is_some() || is_text_column {
        computed_properties.insert("display".to_owned(), "flow-root".to_owned());
    } else if webkit_box.is_some() {
        computed_properties.insert("display".to_owned(), "-webkit-box".to_owned());
    } else if list_item.is_some() {
        computed_properties.insert("display".to_owned(), "block".to_owned());
    }
    if has_control_look
        && let Some(display) = computed_properties.get_mut("display")
        && let Some(control) = control_display(display)
    {
        control.clone_into(display);
    }
    // 여백을 자식과 합치지 않는 것을 빼면 블록과 똑같이 배치한다.
    let is_flow_root = is_root_html
        && computed_properties
            .get_mut("display")
            .filter(|display| *display == "flow-root")
            .map(|display| "block".clone_into(display))
            .is_some();
    let is_atomic_inline = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && computed_properties
            .get_mut("display")
            .is_some_and(|display| blockify_atomic_inline(display, is_html_image));
    let is_inline = profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && computed_properties
            .get("display")
            .is_some_and(|display| display == "inline");
    let vertical_align = (is_inline || is_atomic_inline)
        .then(|| computed_vertical_align(computed, node_id))
        .transpose()?;
    if is_root_html && runtime_paint::will_change_isolates(computed) {
        computed_properties.insert("isolation".to_owned(), "isolate".to_owned());
    }
    let layout_suppressed = ancestor_hidden
        || computed_properties
            .get("display")
            .is_some_and(|value| value == "none");
    let grid_layout = if !layout_suppressed
        && matches!(
            profile,
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        ) {
        if computed_properties
            .get("display")
            .is_some_and(|value| value == "grid")
        {
            Some(super::grid::computed_grid_layout(
                computed,
                node_id,
                &computed_properties,
                if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
                    super::grid::GridLayoutProfileOptions::CSS
                } else {
                    super::grid::GridLayoutProfileOptions {
                        allow_integer_repeat: matches!(
                            profile,
                            ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                        ),
                        allow_intrinsic_tracks: profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1,
                        allow_auto_repeat: profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1,
                        allow_fixed_auto_track_lists: profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1,
                        allow_template_areas: matches!(
                            profile,
                            ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                        ),
                        allow_mixed_repeats: false,
                    }
                },
            )?)
        } else {
            None
        }
    } else {
        None
    };
    let grid_item_placement = (matches!(
        profile,
        ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    ) && !layout_suppressed)
        .then(|| {
            super::grid::computed_grid_item_placement(
                computed,
                &computed_properties,
                matches!(
                    profile,
                    ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                        | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                        | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                ),
            )
        });
    if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && let Some(line_height) =
            line_height_in_layout_units(computed, font_size_css_px, device_pixel_css_px)
    {
        computed_properties.insert("line-height".to_owned(), format!("{line_height}px"));
    }
    for (name, width) in [
        ("border-top-width", layout_border.top),
        ("border-right-width", layout_border.right),
        ("border-bottom-width", layout_border.bottom),
        ("border-left-width", layout_border.left),
    ] {
        if let Some(value) = computed_properties.get_mut(name) {
            *value = format!("{width:.0}px");
        }
    }
    Ok(ComputedElementStyle {
        #[cfg(feature = "cli-document-inspect")]
        matched_rules: None,
        node_id,
        layout_position,
        is_inline_level: is_inline_level(computed.get_box().original_display),
        is_atomic_inline,
        before: None,
        after: None,
        block_kind: match (is_text_column, is_flow_root) {
            (true, _) => ComputedBlockKind::WebkitBox,
            (false, true) => ComputedBlockKind::FlowRoot,
            (false, false)
                if is_root_html
                    && computed.clone_container_type()
                        == style::values::computed::ContainerType::SIZE =>
            {
                ComputedBlockKind::SizeContained
            }
            (false, false) => ComputedBlockKind::Flow,
        },
        max_lines,
        crosses_ink: is_root_html && crosses_ink(computed),
        vertical_align,
        object_position: (is_html_image
            && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1)
            .then(|| crate::ComputedObjectPosition(computed.clone_object_position())),
        stacking_z_index,
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        c11_4_zoom,
        stacking_opacity,
        clip_path: if is_root_html && !layout_suppressed {
            crate::ComputedClipPath::from_style(computed, is_inline).map_err(|_| {
                CssCascadeError::UnsupportedComputedProperty {
                    node: node_id,
                    property: "clip-path",
                    value: computed.computed_value_to_string(PropertyDeclarationId::Longhand(
                        LonghandId::ClipPath,
                    )),
                }
            })?
        } else {
            None
        },
        color_filters: if is_root_html && !layout_suppressed {
            super::super::color_filters::computed(computed, node_id)?
        } else {
            Vec::new()
        },
        // 줄 안의 요소는 변환하지 않는다.
        transform: if is_root_html && !layout_suppressed && !is_inline {
            runtime_paint::computed_transform(computed, node_id)?
        } else {
            None
        },
        stacking_visibility,
        layout_overflow_x,
        layout_overflow_y,
        overflow_clip_margin,
        input_overscroll_behavior_x,
        input_overscroll_behavior_y,
        input_touch_action,
        fixed_containing_block_effects,
        layout_insets: computed_layout_insets(computed),
        font_size_css_px,
        layout_dimensions: computed_layout_dimensions(computed),
        layout_aspect_ratio,
        layout_spacing: computed_layout_spacing(computed),
        grid_layout,
        grid_item_placement,
        layout_border,
        layout_border_paint,
        native_button: None,
        list_item,
        backgrounds: match profile {
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 if !layout_suppressed => {
                runtime_paint::computed_backgrounds(computed, node_id)?
            }
            _ => Default::default(),
        },
        box_shadows: match profile {
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                runtime_paint::computed_box_shadows(computed, node_id)?
            }
            _ => Vec::new(),
        },
        outline: match profile {
            ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 if !layout_suppressed => {
                let width = source_border_widths.get("outline-width").copied();
                runtime_paint::computed_outline(computed, node_id, width, device_pixel_css_px)?
            }
            _ => None,
        },
        corner_radii: (profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1)
            .then(|| runtime_paint::computed_corner_radii(computed))
            .flatten(),
        layout_math_values: computed_layout_math_values(computed, source_math),
        properties: computed_properties,
        cssom_display,
        background_color: background.opaque,
        background_paint: background.paint,
        computed_color,
        computed_background_color: background.computed.or(computed_background_color),
        text_decoration_color,
        text_fill_color,
    })
}

/// 줄 높이를 Chrome이 배치에 쓰는 단위인 화면의 1/64픽셀로 바꿉니다. `normal`이면 `None`입니다.
///
/// Chrome은 글자 크기의 배수로 쓴 높이는 이 단위보다 작은 부분을 버리고, 길이나 백분율로 쓴 높이는
/// 반올림합니다. 줄이 많아지면 이 차이가 쌓여서 글자를 그리는 픽셀이 달라집니다.
fn line_height_in_layout_units(
    computed: &ComputedValues,
    font_size_css_px: f32,
    device_pixel_css_px: f64,
) -> Option<f32> {
    use style::values::computed::LineHeight;

    const UNITS_PER_PIXEL: f32 = 64.0;
    let scale = (1.0 / device_pixel_css_px) as f32;
    let units = match computed.clone_line_height() {
        LineHeight::Normal => return None,
        LineHeight::Number(factor) => {
            // 글자 크기도 이 단위로 반올림해서 쓴다.
            let font_size = (font_size_css_px * scale * UNITS_PER_PIXEL).round();
            (factor.0 * font_size).floor()
        }
        LineHeight::Length(length) => (length.0.px() * scale * UNITS_PER_PIXEL).round(),
    };
    Some(units / UNITS_PER_PIXEL / scale)
}

#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
fn computed_hyphens_alias_value(computed: &ComputedValues) -> Option<String> {
    let name = Name::from(Atom::from("shyph"));
    computed
        .custom_properties()
        .get_for_cssom(&name)
        .map(|value| value.to_variable_value().css_text().to_owned())
}

pub(super) struct ComputedElementSourceOverrides {
    pub(super) is_html_image: bool,
    pub(super) math_values: BTreeMap<String, ComputedCssMath>,
    pub(super) border_widths: BTreeMap<&'static str, f32>,
    /// 테두리의 너비를 내림하는 단위입니다. 기본 HTML에서는 기기의 한 픽셀입니다.
    pub(super) device_pixel_css_px: f64,
    pub(super) word_break_is_break_word: bool,
    /// 운영체제의 모양을 따르는 폼 컨트롤인지 여부입니다.
    pub(super) has_control_look: bool,
}

fn computed_overflow(value: style::values::computed::Overflow) -> ComputedCssOverflow {
    match value {
        style::values::computed::Overflow::Visible => ComputedCssOverflow::Visible,
        style::values::computed::Overflow::Clip => ComputedCssOverflow::Clip,
        style::values::computed::Overflow::Hidden => ComputedCssOverflow::Hidden,
        style::values::computed::Overflow::Scroll => ComputedCssOverflow::Scroll,
        style::values::computed::Overflow::Auto => ComputedCssOverflow::Auto,
    }
}

fn computed_overscroll_behavior(
    value: style::values::computed::OverscrollBehavior,
) -> ComputedCssOverscrollBehavior {
    match value {
        style::values::computed::OverscrollBehavior::Auto => ComputedCssOverscrollBehavior::Auto,
        style::values::computed::OverscrollBehavior::Contain => {
            ComputedCssOverscrollBehavior::Contain
        }
        style::values::computed::OverscrollBehavior::None => ComputedCssOverscrollBehavior::None,
    }
}

fn computed_touch_action(value: style::values::computed::TouchAction) -> ComputedCssTouchAction {
    use style::values::computed::TouchAction;

    if value == TouchAction::AUTO {
        ComputedCssTouchAction::Auto
    } else if value == TouchAction::NONE {
        ComputedCssTouchAction::None
    } else if value == TouchAction::PAN_X {
        ComputedCssTouchAction::PanX
    } else if value == TouchAction::PAN_Y {
        ComputedCssTouchAction::PanY
    } else {
        ComputedCssTouchAction::Unsupported
    }
}

fn fixed_containing_block_effects(computed: &ComputedValues) -> Vec<FixedContainingBlockEffect> {
    let css_value =
        |property| computed.computed_value_to_string(PropertyDeclarationId::Longhand(property));
    let mut effects = Vec::new();
    for (property, effect) in [
        (LonghandId::Transform, FixedContainingBlockEffect::Transform),
        (LonghandId::Translate, FixedContainingBlockEffect::Translate),
        (LonghandId::Rotate, FixedContainingBlockEffect::Rotate),
        (LonghandId::Scale, FixedContainingBlockEffect::Scale),
        (
            LonghandId::OffsetPath,
            FixedContainingBlockEffect::MotionPath,
        ),
        (
            LonghandId::Perspective,
            FixedContainingBlockEffect::Perspective,
        ),
        (LonghandId::Filter, FixedContainingBlockEffect::Filter),
        (
            LonghandId::BackdropFilter,
            FixedContainingBlockEffect::BackdropFilter,
        ),
    ] {
        if css_value(property) != "none" {
            effects.push(effect);
        }
    }
    if css_value(LonghandId::TransformStyle) == "preserve-3d" {
        effects.push(FixedContainingBlockEffect::TransformStylePreserve3d);
    }

    let contain = computed.clone_contain();
    if contain.contains(style::values::computed::Contain::LAYOUT) {
        effects.push(FixedContainingBlockEffect::LayoutContainment);
    }
    if contain.contains(style::values::computed::Contain::PAINT) {
        effects.push(FixedContainingBlockEffect::PaintContainment);
    }

    let will_change = css_value(LonghandId::WillChange);
    let has_will_change =
        |property: &str| will_change.split(',').any(|value| value.trim() == property);
    if ["transform", "translate", "rotate", "scale", "offset-path"]
        .into_iter()
        .any(has_will_change)
    {
        effects.push(FixedContainingBlockEffect::WillChangeTransform);
    }
    for (property, effect) in [
        (
            "perspective",
            FixedContainingBlockEffect::WillChangePerspective,
        ),
        ("filter", FixedContainingBlockEffect::WillChangeFilter),
        (
            "backdrop-filter",
            FixedContainingBlockEffect::WillChangeBackdropFilter,
        ),
        ("contain", FixedContainingBlockEffect::WillChangeContain),
    ] {
        if has_will_change(property) {
            effects.push(effect);
        }
    }
    effects
}

pub(super) fn compute_element_style(
    stylist: &Stylist,
    element: StyloElement<'_>,
    guards: &StylesheetGuards<'_>,
    parent_style: Option<&ComputedValues>,
    parent_word_break_is_break_word: bool,
    viewport: CssViewport,
    stylesheet_sources: &HashMap<usize, String>,
) -> (style::servo_arc::Arc<ComputedValues>, bool) {
    let (computed, _, _, word_break_is_break_word) = compute_element_style_with_math(
        stylist,
        element,
        None,
        guards,
        parent_style,
        parent_word_break_is_break_word,
        viewport,
        stylesheet_sources,
        false,
        &mut |_| None,
    );
    (computed, word_break_is_break_word)
}

/// 요소에 적은 길이를 읽을 때 쓰는 기준입니다.
fn length_context(
    stylist: &Stylist,
    computed: &ComputedValues,
    viewport: CssViewport,
) -> CssLengthContext {
    CssLengthContext {
        font_size_css_px: f64::from(computed.get_font().clone_font_size().computed_size().px()),
        root_font_size_css_px: f64::from(stylist.device().root_font_size().px()),
        viewport_width_css_px: f64::from(viewport.width_css_px),
        viewport_height_css_px: f64::from(viewport.height_css_px),
        percentage_basis_css_px: None,
    }
}

/// `pseudo`가 있으면 요소 대신 그 가상 요소의 스타일을 계산합니다. 이때 `parent_style`은 요소의 스타일입니다.
/// `keeps_font_size`이면 스타일 엔진이 반올림한 글자 크기를 적힌 값으로 되돌립니다. `transition`은 전환을 빼고 계산한
/// 스타일을 받아 전환 단계에 넣을 선언을 돌려줍니다. 선언이 있으면 그 값으로 다시 계산합니다.
#[allow(clippy::too_many_arguments)]
pub(super) fn compute_element_style_with_math(
    stylist: &Stylist,
    element: StyloElement<'_>,
    pseudo: Option<&PseudoElement>,
    guards: &StylesheetGuards<'_>,
    parent_style: Option<&ComputedValues>,
    parent_word_break_is_break_word: bool,
    viewport: CssViewport,
    stylesheet_sources: &HashMap<usize, String>,
    keeps_font_size: bool,
    transition: &mut dyn FnMut(&ComputedValues) -> Option<PropertyDeclarationBlock>,
) -> (
    style::servo_arc::Arc<ComputedValues>,
    BTreeMap<String, ComputedCssMath>,
    BTreeMap<&'static str, f32>,
    bool,
) {
    let mut selector_caches = SelectorCaches::default();
    let matching_mode = match pseudo {
        None => MatchingMode::Normal,
        // 선택자의 끝에 있는 가상 요소를 뺀 나머지를 요소에 맞춘다.
        Some(_) => MatchingMode::ForStatelessPseudoElement,
    };
    let mut matching_context = MatchingContext::<SelectorImpl>::new(
        matching_mode,
        None,
        &mut selector_caches,
        element.view.quirks_mode(),
        NeedsSelectorFlags::Yes,
        MatchingForInvalidation::No,
    );
    let mut declarations = ApplicableDeclarationList::new();
    stylist.push_applicable_declarations(
        element,
        pseudo,
        element.style_attribute().filter(|_| pseudo.is_none()),
        None,
        Default::default(),
        RuleInclusion::All,
        &mut declarations,
        &mut matching_context,
    );
    let mut rules = stylist
        .rule_tree()
        .compute_rule_node(&mut declarations, guards);
    // 가상 요소에는 `style` 속성이 없다.
    let (inline_style, inline_style_text) = match pseudo {
        None => (
            element.data().inline_style.as_ref(),
            element.data().inline_style_text.as_deref(),
        ),
        Some(_) => (None, None),
    };
    let word_break_is_break_word = match winning_word_break_source(
        &rules,
        guards,
        inline_style,
        inline_style_text,
        stylesheet_sources,
    ) {
        Some(WordBreakSource::BreakWord) => true,
        Some(WordBreakSource::Inherit) | None => parent_word_break_is_break_word,
        Some(WordBreakSource::Revert | WordBreakSource::RevertLayer) => false,
        Some(WordBreakSource::Other) => false,
    };
    let flags = matching_context.extra_data.cascade_input_flags;
    let cascade = |rules: &StrongRuleNode, inherited: Option<&ComputedValues>| {
        let inputs = CascadeInputs {
            rules: Some(rules.clone()),
            visited_rules: None,
            flags,
            included_cascade_flags: RuleCascadeFlags::empty(),
        };
        stylist.cascade_style_and_visited(
            Some(element),
            pseudo,
            &inputs,
            guards,
            inherited,
            parent_style,
            FirstLineReparenting::No,
            &Default::default(),
            None,
            &mut RuleCacheConditions::default(),
            &mut TreeCountingCaches::default(),
        )
    };
    let lock = element.view.shared_lock();
    let resolve = |rules: &StrongRuleNode, transition: Option<&PropertyDeclarationBlock>| {
        let mut computed = cascade(rules, parent_style);
        let context = length_context(stylist, &computed, viewport);
        if keeps_font_size
            && let Some(size) = unrounded_font_size(
                &computed,
                parent_style,
                guards,
                context,
                element.view.quirks_mode(),
            )
        {
            let keyword = computed.get_font().clone_font_size().keyword_info;
            computed = match parent_style {
                Some(parent) => {
                    let block = inheriting_font_size(transition);
                    let rules = with_transition_rule(stylist, rules, block, lock, guards);
                    cascade(
                        &rules,
                        Some(&with_font_size(parent, size, KeywordInfo::none())),
                    )
                }
                None => computed.clone(),
            };
            computed = with_font_size(&computed, size, keyword);
        }
        computed
    };
    let mut computed = resolve(&rules, None);
    if let Some(block) = transition(&computed) {
        rules = with_transition_rule(stylist, &rules, block.clone(), lock, guards);
        computed = resolve(&rules, Some(&block));
    }
    let source_math = winning_layout_math_values(&rules, guards, computed.writing_mode);
    let source_border_width_sources = winning_border_width_sources(
        &rules,
        guards,
        inline_style,
        stylesheet_sources,
        computed.writing_mode,
    );
    let length_context = length_context(stylist, &computed, viewport);
    let source_border_widths = computed_border_width_values(
        &source_border_width_sources,
        &computed,
        element.view.quirks_mode(),
        inline_style_text,
        element.view.document_base_url(),
        element.view.shared_lock(),
        length_context,
    );
    (
        computed,
        source_math,
        source_border_widths,
        word_break_is_break_word,
    )
}

/// 글 사이에 한 글자처럼 놓는 상자이면 `display`를 안쪽을 배치하는 방법으로 바꿉니다. 이미지는 `inline`이어도
/// 이런 상자입니다.
fn blockify_atomic_inline(display: &mut String, is_html_image: bool) -> bool {
    let inner = match display.as_str() {
        "inline-block" => "block",
        "inline-flex" => "flex",
        "inline-grid" => "grid",
        "inline" if is_html_image => "block",
        _ => return false,
    };
    inner.clone_into(display);
    true
}

fn is_inline_level(display: style::values::specified::Display) -> bool {
    use style::values::specified::Display;

    display == Display::Inline
        || display == Display::InlineBlock
        || display == Display::InlineFlex
        || display == Display::InlineGrid
}
