use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::{
    FlexDirection, GridContainerInput, GridItemInput, LayoutBlockKind, LayoutBorder,
    LayoutBoxSizing, LayoutDimension, LayoutEdges, LayoutGap, LayoutLengthPercentage,
    LayoutOverflow, LayoutPositioning, LayoutPreferredRatio, LayoutStyle, TextDirection,
};
use spinon_style::{
    ComputedAspectRatioSizingBox, ComputedBlockKind, ComputedCssDimension, ComputedCssMaxSize,
    ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle, ComputedStyleProfile,
    ComputedStyleSnapshot,
};

mod css_grid;
mod flex_values;
mod grid_placement_values;
mod grid_values;
mod positioning_values;
pub use positioning_values::sticky_distances;
mod primitive_values;
mod root_html_images;
mod spacing_values;

use super::fixed_containing_block::validate_fixed_ancestor_effects;
use super::typed_math::CssMathProjector;
use crate::StyleLayoutError;
use flex_values::{
    parse_align_items, parse_direction, parse_flex_direction, parse_flex_wrap,
    parse_justify_content, parse_number, parse_order, parse_runtime_align_content,
    parse_runtime_align_items, parse_runtime_align_self, parse_runtime_justify_content,
    parse_runtime_justify_items, parse_runtime_justify_self,
};
use grid_placement_values::{project_css_grid_item, project_grid_item_placement};
use grid_values::project_grid_layout_with_math;
use positioning_values::parse_positioning;
use primitive_values::{
    max_size_as_dimension, parse_box_sizing, parse_dimension, parse_display, required,
    unsupported_value,
};
use spacing_values::{parse_gap, parse_margin, parse_nonnegative_spacing};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

pub(super) struct ProjectedStyles {
    pub styles: BTreeMap<NodeId, LayoutStyle>,
    pub positioning: BTreeMap<NodeId, LayoutPositioning>,
    pub grid_containers: BTreeMap<NodeId, GridContainerInput>,
    pub grid_items: BTreeMap<NodeId, GridItemInput>,
    pub css_math: Vec<spinon_layout::LayoutCssMathValue>,
}

fn validate_content_box_ratio_gate(
    snapshot: &ComputedStyleSnapshot,
    requested_node: Option<NodeId>,
) -> Result<(), StyleLayoutError> {
    let content_box_ratios = snapshot
        .elements
        .iter()
        .filter(|element| {
            element
                .layout_aspect_ratio
                .is_some_and(|ratio| ratio.sizing_box == ComputedAspectRatioSizingBox::ContentBox)
        })
        .collect::<Vec<_>>();
    // 기본 HTML은 일반 상자의 비율로 처리하므로 fixture의 소유자 검사를 거치지 않는다.
    if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        || requested_node.is_none() && content_box_ratios.is_empty()
    {
        return Ok(());
    }

    let Some(node) =
        requested_node.or_else(|| content_box_ratios.first().map(|element| element.node_id))
    else {
        return Err(StyleLayoutError::UnsupportedProfile {
            profile: format!("{:?}", snapshot.profile),
        });
    };
    let failure = |value: String| StyleLayoutError::UnsupportedComputedValue {
        node,
        property: "aspect-ratio",
        value,
    };
    if snapshot.profile != ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
        return Err(failure(
            "auto <ratio> is restricted to the C11.4 direct-text fixture".into(),
        ));
    }
    let Some(requested_node) = requested_node else {
        return Err(failure(
            "content-box ratio requires its exact direct-text owner gate".into(),
        ));
    };
    if content_box_ratios.len() != 1 || content_box_ratios[0].node_id != requested_node {
        let owners = content_box_ratios
            .iter()
            .map(|element| element.node_id.get().to_string())
            .collect::<Vec<_>>();
        return Err(failure(format!(
            "owner gate {requested_node:?} does not uniquely match content-box ratio owners {owners:?}"
        )));
    }
    let ratio_style = content_box_ratios[0];
    let Some(serialized) = ratio_style.properties.get("aspect-ratio") else {
        return Err(failure(
            "typed content-box ratio has no computed serialization".into(),
        ));
    };
    if !serialized.starts_with("auto ") {
        return Err(failure(format!(
            "content-box basis requires computed auto <ratio>, got {serialized:?}"
        )));
    }
    Ok(())
}

fn validate_aspect_ratio_minmax_gate(
    snapshot: &ComputedStyleSnapshot,
    requested_node: Option<NodeId>,
) -> Result<(), StyleLayoutError> {
    let Some(requested_node) = requested_node else {
        return Ok(());
    };
    let failure = |value: String| StyleLayoutError::UnsupportedComputedValue {
        node: requested_node,
        property: "aspect-ratio",
        value,
    };
    if snapshot.profile != ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
        return Err(failure(
            "ratio min/max constraints are restricted to the C11.4 direct-text fixture".into(),
        ));
    }
    let ratio_owners = snapshot
        .elements
        .iter()
        .filter(|element| element.layout_aspect_ratio.is_some())
        .collect::<Vec<_>>();
    let owners = ratio_owners
        .iter()
        .copied()
        .filter(|element| has_size_constraints(element))
        .collect::<Vec<_>>();
    if ratio_owners.len() != 1
        || ratio_owners[0].node_id != requested_node
        || owners.len() != 1
        || owners[0].node_id != requested_node
    {
        return Err(failure(format!(
            "owner gate {requested_node:?} does not uniquely match ratio owners {:?} with min/max owners {:?}",
            ratio_owners
                .iter()
                .map(|element| element.node_id.get())
                .collect::<Vec<_>>(),
            owners
                .iter()
                .map(|element| element.node_id.get())
                .collect::<Vec<_>>()
        )));
    }
    let ratio_style = owners[0];
    let supported_ratio = match ratio_style
        .properties
        .get("aspect-ratio")
        .map(String::as_str)
    {
        Some("2 / 1") => ratio_style.layout_aspect_ratio.is_some_and(|ratio| {
            ratio.ratio.is_finite()
                && ratio.ratio == 2.0
                && ratio.sizing_box == ComputedAspectRatioSizingBox::BoxSizing
        }),
        Some("auto 2 / 1") => ratio_style.layout_aspect_ratio.is_some_and(|ratio| {
            ratio.ratio.is_finite()
                && ratio.ratio == 2.0
                && ratio.sizing_box == ComputedAspectRatioSizingBox::ContentBox
        }),
        _ => false,
    };
    if !supported_ratio || !supported_fixed_constraints(ratio_style) {
        return Err(failure(
            "ratio min/max fixture supports only computed 2 / 1 and fixed oracle dimensions".into(),
        ));
    }
    Ok(())
}

fn has_size_constraints(element: &ComputedElementStyle) -> bool {
    let dimensions = element.layout_dimensions;
    dimensions.min_width != ComputedCssDimension::Auto
        || dimensions.max_width != ComputedCssMaxSize::None
        || dimensions.min_height != ComputedCssDimension::Auto
        || dimensions.max_height != ComputedCssMaxSize::None
}

fn supported_fixed_constraints(element: &ComputedElementStyle) -> bool {
    size_constraints_allow(element, false, |value| {
        value.is_finite() && (0.0..=60.0).contains(&value)
    })
}

fn size_constraints_allow(
    element: &ComputedElementStyle,
    allow_relative: bool,
    allowed: impl Fn(f32) -> bool,
) -> bool {
    let dimensions = element.layout_dimensions;
    let minimums = [
        ("min-width", dimensions.min_width),
        ("min-height", dimensions.min_height),
    ]
    .into_iter()
    .all(|(property, value)| match value {
        ComputedCssDimension::Auto => true,
        ComputedCssDimension::LengthPx(value) => allowed(value),
        ComputedCssDimension::Percentage(value) if allow_relative => allowed(value),
        ComputedCssDimension::Unsupported if allow_relative => {
            element.layout_math_values.contains_key(property)
        }
        _ => false,
    });
    let maximums = [
        ("max-width", dimensions.max_width),
        ("max-height", dimensions.max_height),
    ]
    .into_iter()
    .all(|(property, value)| match value {
        ComputedCssMaxSize::None => true,
        ComputedCssMaxSize::LengthPx(value) => allowed(value),
        ComputedCssMaxSize::Percentage(value) if allow_relative => allowed(value),
        ComputedCssMaxSize::Unsupported if allow_relative => {
            element.layout_math_values.contains_key(property)
        }
        _ => false,
    });
    minimums && maximums
}

pub(super) fn project_styles(
    tree: &HostDocumentSnapshot,
    root: HostNodeHandle,
    snapshot: &ComputedStyleSnapshot,
    options: &super::StyleLayoutProjectionOptions<'_>,
    intrinsic_sizes: Option<&spinon_layout::LayoutIntrinsicSizeSnapshot>,
) -> Result<ProjectedStyles, StyleLayoutError> {
    let content_box_ratio_node = options.content_box_ratio_node.or_else(|| {
        let minmax_node = options.aspect_ratio_minmax_node?;
        snapshot
            .elements
            .iter()
            .any(|element| {
                element.node_id == minmax_node
                    && element.layout_aspect_ratio.is_some_and(|ratio| {
                        ratio.sizing_box == ComputedAspectRatioSizingBox::ContentBox
                    })
            })
            .then_some(minmax_node)
    });
    validate_content_box_ratio_gate(snapshot, content_box_ratio_node)?;
    validate_aspect_ratio_minmax_gate(snapshot, options.aspect_ratio_minmax_node)?;
    validate_fixed_ancestor_effects(tree, root, snapshot)?;
    let mut output = BTreeMap::new();
    let mut positioning = BTreeMap::new();
    let mut grid_containers = BTreeMap::new();
    let mut grid_styles = snapshot
        .elements
        .iter()
        .filter_map(|element| {
            element
                .grid_layout
                .as_ref()
                .map(|grid| (element.node_id, grid))
        })
        .collect::<BTreeMap<_, _>>();
    let mut grid_items = BTreeMap::new();
    let mut math = CssMathProjector::default();
    let grid_nodes =
        is_grid_profile(snapshot.profile).then(|| runtime_grid_nodes(tree, root, snapshot));
    let root_html = snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    let runtime_flex_items = if supports_runtime_flex(snapshot.profile) {
        runtime_flex_item_nodes(tree, root, snapshot)
    } else {
        BTreeSet::new()
    };
    let root_html_style = snapshot.elements.iter().find(|style| {
        style.node_id == root.id()
            && snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    });
    for element in snapshot.elements.iter() {
        let node = element.node_id;
        if grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.line_breaks.contains(&node))
        {
            let style = LayoutStyle {
                display: spinon_layout::LayoutDisplay::Inline,
                ..LayoutStyle::default()
            };
            if output.insert(node, style).is_some() {
                return Err(StyleLayoutError::DuplicateComputedElement(node));
            }
            continue;
        }
        let root_html_image = root_html
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.html_images.contains(&node));
        let is_hidden_root_html_subtree_node = grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.hidden.contains(&node));
        let css_grid = grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.css_grids.contains(&node));
        let grid_direction = grid_nodes
            .as_ref()
            .and_then(|nodes| nodes.css_grid_items.get(&node).copied());
        let css_grid_item = grid_direction.is_some();
        let flex_container = root_html
            && !is_hidden_root_html_subtree_node
            && required(element, "display")? == "flex";
        let flex_item = root_html
            && !is_hidden_root_html_subtree_node
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.flex_items.contains(&node));
        if root_html && !is_hidden_root_html_subtree_node {
            reject_block_alignment(
                element,
                css_grid || flex_container,
                css_grid_item || flex_item,
            )?;
        }
        if matches!(
            snapshot.profile,
            ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        ) {
            if grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.grid_items.contains(&node))
            {
                let order = required(element, "order")?;
                if order != "0" {
                    return Err(StyleLayoutError::UnsupportedComputedValue {
                        node,
                        property: "order",
                        value: order.to_owned(),
                    });
                }
            }
            if grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.grid_containers.contains(&node))
                && element.layout_position == ComputedCssPosition::Absolute
            {
                let indefinite_dimension = [
                    ("width", element.layout_dimensions.width),
                    ("height", element.layout_dimensions.height),
                ]
                .into_iter()
                .find_map(|(property, value)| {
                    (value == ComputedCssDimension::Auto).then_some(property)
                });
                if let Some(property) = indefinite_dimension {
                    return Err(StyleLayoutError::UnsupportedComputedValue {
                        node,
                        property,
                        value: "auto (absolute Grid axis has no definite size)".to_owned(),
                    });
                }
            }
        }
        let supports_grid_image_ratio_transfer = snapshot.profile
            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.html_image_grid_items.contains(&element.node_id));
        let supports_c11_4_aspect_ratio_minmax =
            options.aspect_ratio_minmax_node == Some(element.node_id);
        if root_html_image && !is_hidden_root_html_subtree_node {
            root_html_images::require_decoded_image(node, intrinsic_sizes)?;
        }
        if let Some(property) = unsupported_aspect_ratio_constraint(element)
            && !supports_grid_image_ratio_transfer
            && !supports_c11_4_aspect_ratio_minmax
            && (!root_html
                || root_html_image
                    && !size_constraints_allow(element, true, |v| v.is_finite() && v >= 0.))
        {
            return Err(StyleLayoutError::UnsupportedAspectRatioConstraint { node, property });
        }
        let supports_size_constraints = matches!(
            snapshot.profile,
            ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        );
        let supports_border_layout = matches!(
            snapshot.profile,
            ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
        );
        let supports_runtime_flex = supports_runtime_flex(snapshot.profile) || flex_container;
        let supports_auto_margin = flex_item
            || runtime_flex_items.contains(&node)
            || matches!(
                snapshot.profile,
                ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                    | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    | ComputedStyleProfile::RuntimeBlockFormattingV1
                    | ComputedStyleProfile::RuntimeBlockPositioningV1
                    | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                    | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                    | ComputedStyleProfile::C19BoxPaintOpacityV1
                    | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            );
        let flex_direction = parse_flex_direction(
            node,
            required(element, "flex-direction")?,
            supports_runtime_flex,
        )?;
        let direction = parse_direction(node, required(element, "direction")?)?;
        if direction == TextDirection::Rtl
            && matches!(
                flex_direction,
                FlexDirection::RowReverse | FlexDirection::ColumnReverse
            )
        {
            let value = match flex_direction {
                FlexDirection::RowReverse => "row-reverse",
                FlexDirection::ColumnReverse => "column-reverse",
                FlexDirection::Row | FlexDirection::Column => unreachable!(),
            };
            return Err(unsupported_value(
                node,
                "flex-direction",
                &format!("{value} with direction:rtl"),
            ));
        }
        let blockify_anonymous_grid_image = options.blockify_c11_4_anonymous_grid_images
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.html_image_grid_items.contains(&node));
        let mut display = parse_display(
            node,
            required(element, "display")?,
            matches!(
                snapshot.profile,
                ComputedStyleProfile::RuntimeBlockFormattingV1
                    | ComputedStyleProfile::RuntimeBlockPositioningV1
                    | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                    | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                    | ComputedStyleProfile::C19BoxPaintOpacityV1
                    | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                    | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
            ),
            is_grid_profile(snapshot.profile),
            snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                || blockify_anonymous_grid_image,
        )?;
        if blockify_anonymous_grid_image && display == spinon_layout::LayoutDisplay::Inline {
            display = spinon_layout::LayoutDisplay::Block;
        }
        let css_box_sizing = parse_box_sizing(node, required(element, "box-sizing")?)?;
        let content_box_ratio_owner = (options.content_box_ratio_node == Some(node)
            || options.aspect_ratio_minmax_node == Some(node))
            && element
                .layout_aspect_ratio
                .is_some_and(|ratio| ratio.sizing_box == ComputedAspectRatioSizingBox::ContentBox);
        // 넘침 처리는 그리기뿐 아니라 Flex 항목의 최소 크기와 기준선에도 영향을 준다.
        let projects_overflow = supports_overflow_clip(snapshot.profile)
            || root_html_style.is_some_and(|root_style| {
                !super::overflow_applies_to_viewport(tree, root, root_style, node)
            })
            || options.allow_c11_4_overflow_auto_minimum_fixture;
        let mut style = LayoutStyle {
            display,
            holds_fixed: element.holds_fixed(root.id()),
            block_kind: match element.block_kind {
                ComputedBlockKind::Flow => LayoutBlockKind::Flow,
                ComputedBlockKind::FlowRoot
                | ComputedBlockKind::SizeContained
                | ComputedBlockKind::FlexSize
                | ComputedBlockKind::FlexInlineSize
                | ComputedBlockKind::FlexColumnSize
                | ComputedBlockKind::FlexColumnInlineSize
                | ComputedBlockKind::GridContainerItem { .. } => LayoutBlockKind::FlowRoot,
                ComputedBlockKind::WebkitBox => LayoutBlockKind::WebkitBox,
            },
            overflow_x: if projects_overflow {
                parse_overflow(node, "overflow-x", element.layout_overflow_x)?
            } else {
                LayoutOverflow::Visible
            },
            overflow_y: if projects_overflow {
                parse_overflow(node, "overflow-y", element.layout_overflow_y)?
            } else {
                LayoutOverflow::Visible
            },
            box_sizing: if content_box_ratio_owner {
                LayoutBoxSizing::ContentBox
            } else {
                css_box_sizing
            },
            width: parse_dimension(
                node,
                "width",
                required(element, "width")?,
                element.layout_dimensions.width,
                element.layout_math_values.get("width"),
                &mut math,
            )?,
            height: parse_dimension(
                node,
                "height",
                required(element, "height")?,
                element.layout_dimensions.height,
                element.layout_math_values.get("height"),
                &mut math,
            )?,
            min_width: if supports_size_constraints {
                parse_dimension(
                    node,
                    "min-width",
                    required(element, "min-width")?,
                    element.layout_dimensions.min_width,
                    element.layout_math_values.get("min-width"),
                    &mut math,
                )?
            } else {
                LayoutStyle::default().min_width
            },
            max_width: if supports_size_constraints {
                parse_dimension(
                    node,
                    "max-width",
                    required(element, "max-width")?,
                    max_size_as_dimension(element.layout_dimensions.max_width),
                    element.layout_math_values.get("max-width"),
                    &mut math,
                )?
            } else {
                LayoutStyle::default().max_width
            },
            min_height: if supports_size_constraints {
                parse_dimension(
                    node,
                    "min-height",
                    required(element, "min-height")?,
                    element.layout_dimensions.min_height,
                    element.layout_math_values.get("min-height"),
                    &mut math,
                )?
            } else {
                LayoutStyle::default().min_height
            },
            // 자동 높이를 명시적인 0으로 바꾸면 자식의 비율 높이에도 0이 전달된다.
            // 빈 내용의 상한만 적용하면 최소 높이와 테두리는 적용되고 자식은 그대로 배치된다.
            max_height: if element.block_kind == ComputedBlockKind::SizeContained
                && element.layout_dimensions.height == ComputedCssDimension::Auto
            {
                LayoutDimension::Fixed(0.)
            } else if supports_size_constraints {
                parse_dimension(
                    node,
                    "max-height",
                    required(element, "max-height")?,
                    max_size_as_dimension(element.layout_dimensions.max_height),
                    element.layout_math_values.get("max-height"),
                    &mut math,
                )?
            } else {
                LayoutStyle::default().max_height
            },
            aspect_ratio: if supports_size_constraints {
                (!root_html || root_html_image)
                    .then(|| element.layout_aspect_ratio.map(|ratio| ratio.ratio))
                    .flatten()
            } else {
                None
            },
            preferred_ratio: element
                .layout_aspect_ratio
                .filter(|_| root_html && !root_html_image)
                .and_then(|ratio| {
                    let (width, height) = simple_fraction(ratio.numerator, ratio.denominator)?;
                    Some(LayoutPreferredRatio {
                        width,
                        height,
                        is_content_box: ratio.sizing_box
                            == ComputedAspectRatioSizingBox::ContentBox,
                    })
                }),
            order: if supports_runtime_flex || flex_item || css_grid_item {
                parse_order(node, required(element, "order")?)?
            } else {
                0
            },
            flex_basis: parse_dimension(
                node,
                "flex-basis",
                required(element, "flex-basis")?,
                element.layout_dimensions.flex_basis,
                element.layout_math_values.get("flex-basis"),
                &mut math,
            )?,
            flex_direction,
            flex_wrap: if supports_runtime_flex {
                parse_flex_wrap(node, required(element, "flex-wrap")?)?
            } else {
                LayoutStyle::default().flex_wrap
            },
            direction,
            align_items: match snapshot.profile {
                ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1 => {
                    parse_runtime_align_items(node, required(element, "align-items")?, false)?
                }
                ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => {
                    parse_runtime_align_items(node, required(element, "align-items")?, true)?
                }
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 if flex_container || css_grid => {
                    parse_runtime_align_items(node, required(element, "align-items")?, true)?
                }
                ComputedStyleProfile::FlexAlignmentV1
                | ComputedStyleProfile::FlexAlignmentCascadeLayersV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1 => {
                    parse_align_items(node, required(element, "align-items")?)?
                }
                _ => LayoutStyle::default().align_items,
            },
            align_self: if supports_runtime_flex || flex_item || css_grid_item {
                parse_runtime_align_self(node, required(element, "align-self")?)?
            } else {
                LayoutStyle::default().align_self
            },
            justify_self: if let Some(grid_direction) = grid_direction {
                let justify_self = required(element, "justify-self")?;
                reject_inline_baseline(node, "justify-self", justify_self)?;
                parse_runtime_justify_self(node, justify_self, grid_direction)?
            } else {
                LayoutStyle::default().justify_self
            },
            align_content: if supports_runtime_flex || css_grid {
                Some(parse_runtime_align_content(
                    node,
                    required(element, "align-content")?,
                )?)
            } else {
                None
            },
            justify_content: match snapshot.profile {
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 if flex_container || css_grid => {
                    parse_runtime_justify_content(node, required(element, "justify-content")?)?
                }
                // 블록에서는 배치에 영향이 없다.
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                    LayoutStyle::default().justify_content
                }
                ComputedStyleProfile::FlexAlignmentV1
                | ComputedStyleProfile::FlexAlignmentCascadeLayersV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1 => {
                    parse_justify_content(node, required(element, "justify-content")?)?
                }
                ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => {
                    parse_runtime_justify_content(node, required(element, "justify-content")?)?
                }
                _ => LayoutStyle::default().justify_content,
            },
            flex_grow: parse_number(node, "flex-grow", required(element, "flex-grow")?)?,
            flex_shrink: parse_number(node, "flex-shrink", required(element, "flex-shrink")?)?,
            gap: LayoutGap {
                row: parse_gap(
                    node,
                    "row-gap",
                    required(element, "row-gap")?,
                    element.layout_spacing.row_gap,
                    element.layout_math_values.get("row-gap"),
                    &mut math,
                )?,
                column: parse_gap(
                    node,
                    "column-gap",
                    required(element, "column-gap")?,
                    element.layout_spacing.column_gap,
                    element.layout_math_values.get("column-gap"),
                    &mut math,
                )?,
            },
            margin: match snapshot.profile {
                ComputedStyleProfile::FlexMarginV1
                | ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => LayoutEdges {
                    top: parse_margin(
                        node,
                        "margin-top",
                        required(element, "margin-top")?,
                        element.layout_spacing.margin.top,
                        element.layout_math_values.get("margin-top"),
                        &mut math,
                        supports_auto_margin,
                    )?,
                    right: parse_margin(
                        node,
                        "margin-right",
                        required(element, "margin-right")?,
                        element.layout_spacing.margin.right,
                        element.layout_math_values.get("margin-right"),
                        &mut math,
                        supports_auto_margin,
                    )?,
                    bottom: parse_margin(
                        node,
                        "margin-bottom",
                        required(element, "margin-bottom")?,
                        element.layout_spacing.margin.bottom,
                        element.layout_math_values.get("margin-bottom"),
                        &mut math,
                        supports_auto_margin,
                    )?,
                    left: parse_margin(
                        node,
                        "margin-left",
                        required(element, "margin-left")?,
                        element.layout_spacing.margin.left,
                        element.layout_math_values.get("margin-left"),
                        &mut math,
                        supports_auto_margin,
                    )?,
                },
                _ => LayoutEdges::default(),
            },
            padding: match snapshot.profile {
                ComputedStyleProfile::RuntimeFlexLayoutV1
                | ComputedStyleProfile::RuntimeFlexPaintV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
                | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
                | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                | ComputedStyleProfile::RuntimeBlockImageV1
                | ComputedStyleProfile::RuntimeBlockFormattingV1
                | ComputedStyleProfile::RuntimeBlockPositioningV1
                | ComputedStyleProfile::RuntimeBlockFlexStackingV1
                | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
                | ComputedStyleProfile::C19BoxPaintOpacityV1
                | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
                | ComputedStyleProfile::RuntimeBlockFlexGridV1
                | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => LayoutEdges {
                    top: parse_nonnegative_spacing(
                        node,
                        "padding-top",
                        required(element, "padding-top")?,
                        element.layout_spacing.padding.top,
                        element.layout_math_values.get("padding-top"),
                        &mut math,
                    )?,
                    right: parse_nonnegative_spacing(
                        node,
                        "padding-right",
                        required(element, "padding-right")?,
                        element.layout_spacing.padding.right,
                        element.layout_math_values.get("padding-right"),
                        &mut math,
                    )?,
                    bottom: parse_nonnegative_spacing(
                        node,
                        "padding-bottom",
                        required(element, "padding-bottom")?,
                        element.layout_spacing.padding.bottom,
                        element.layout_math_values.get("padding-bottom"),
                        &mut math,
                    )?,
                    left: parse_nonnegative_spacing(
                        node,
                        "padding-left",
                        required(element, "padding-left")?,
                        element.layout_spacing.padding.left,
                        element.layout_math_values.get("padding-left"),
                        &mut math,
                    )?,
                },
                _ => LayoutEdges::default(),
            },
            border: if supports_border_layout {
                LayoutBorder {
                    top: element.layout_border.top,
                    right: element.layout_border.right,
                    bottom: element.layout_border.bottom,
                    left: element.layout_border.left,
                }
            } else {
                LayoutBorder::default()
            },
        };
        if let ComputedBlockKind::GridContainerItem {
            empty_width,
            empty_height,
            ..
        } = element.block_kind
        {
            // 자동 여백이나 정렬로 늘어나지 않는 격리 축은 자손의 크기를 사용하지 않는다.
            // 선호 크기는 auto로 유지하고, 명시한 최소 크기와 가장자리는 그대로 둔다.
            if empty_width {
                style.max_width = LayoutDimension::Fixed(0.);
            }
            if empty_height {
                style.max_height = LayoutDimension::Fixed(0.);
            }
        }
        if element.block_kind.needs_flex_measurement() {
            // 주축을 격리하는 경우에만 자식 내용의 최소 크기와 기준 길이 기여분을 뺀다.
            let axis = match element.block_kind {
                ComputedBlockKind::FlexSize | ComputedBlockKind::FlexInlineSize => {
                    Some((&mut style.min_width, style.width))
                }
                ComputedBlockKind::FlexColumnSize => Some((&mut style.min_height, style.height)),
                _ => None,
            };
            if let Some((minimum, size)) = axis {
                if *minimum == LayoutDimension::Auto {
                    *minimum = LayoutDimension::Fixed(0.);
                }
                if style.flex_basis == LayoutDimension::Auto && size == LayoutDimension::Auto {
                    style.flex_basis = LayoutDimension::Fixed(0.);
                }
            }
        }
        if options.aspect_ratio_minmax_node == Some(node)
            && content_box_ratio_owner
            && css_box_sizing == LayoutBoxSizing::BorderBox
        {
            let horizontal_edges =
                edge_padding_border(style.padding.left, style.border.left, node)?
                    + edge_padding_border(style.padding.right, style.border.right, node)?;
            let vertical_edges = edge_padding_border(style.padding.top, style.border.top, node)?
                + edge_padding_border(style.padding.bottom, style.border.bottom, node)?;
            style.min_width = content_box_constraint(style.min_width, horizontal_edges, node)?;
            style.max_width = content_box_constraint(style.max_width, horizontal_edges, node)?;
            style.min_height = content_box_constraint(style.min_height, vertical_edges, node)?;
            style.max_height = content_box_constraint(style.max_height, vertical_edges, node)?;
        }
        if root_html {
            style = style.in_layout_units(snapshot.viewport.device_scale_factor);
        }
        if grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.hidden.contains(&node))
        {
            style.display = spinon_layout::LayoutDisplay::None;
        }
        if let Some(nodes) = grid_nodes.as_ref() {
            if nodes.grid_containers.contains(&node) {
                reject_grid_alignment(
                    element,
                    snapshot.profile,
                    GridAlignmentChecks {
                        is_grid_container: true,
                        allow_c11_4_overflow_auto_minimum_fixture: options
                            .allow_c11_4_overflow_auto_minimum_fixture,
                        allow_c11_4_grid_text_baseline_fixture: options
                            .allow_c11_4_grid_text_baseline_fixture,
                        ..GridAlignmentChecks::default()
                    },
                )?;
            }
            if nodes.grid_items.contains(&node) {
                reject_grid_alignment(
                    element,
                    snapshot.profile,
                    GridAlignmentChecks {
                        is_grid_item: true,
                        is_replaced_grid_item: supports_grid_image_ratio_transfer
                            && options.allow_c11_4_replaced_grid_item_align_self_start,
                        allow_c11_4_overflow_auto_minimum_fixture: options
                            .allow_c11_4_overflow_auto_minimum_fixture,
                        allow_c11_4_grid_text_baseline_fixture: options
                            .allow_c11_4_grid_text_baseline_fixture,
                        ..GridAlignmentChecks::default()
                    },
                )?;
            }
        }
        if css_grid {
            let grid =
                element
                    .grid_layout
                    .as_ref()
                    .ok_or(StyleLayoutError::MissingComputedProperty {
                        node,
                        property: "grid-template-columns",
                    })?;
            let mut container = css_grid::project(node, grid, &mut math)?;
            let justify_items = required(element, "justify-items")?;
            reject_inline_baseline(node, "justify-items", justify_items)?;
            container.justify_items =
                parse_runtime_justify_items(node, justify_items, true, Some(style.direction))?;
            grid_containers.insert(node, container);
        } else if style.display == spinon_layout::LayoutDisplay::Grid {
            let grid = element.grid_layout.as_ref().ok_or_else(|| {
                crate::StyleLayoutError::UnsupportedComputedValue {
                    node,
                    property: "grid-template-columns",
                    value: element
                        .properties
                        .get("grid-template-columns")
                        .cloned()
                        .unwrap_or_else(|| "<계산값 없음>".to_owned()),
                }
            })?;
            grid_styles.insert(node, grid);
            let mut container =
                project_grid_layout_with_math(node, grid, snapshot.profile, &mut math)?;
            if snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
                container.justify_items = parse_runtime_justify_items(
                    node,
                    required(element, "justify-items")?,
                    true,
                    None,
                )?;
            }
            grid_containers.insert(node, container);
        }
        // 상자가 없는 요소는 배치하지 않으므로 어떤 `position`을 써도 된다.
        if supports_positioning(snapshot.profile) && !is_hidden_root_html_subtree_node {
            let placed = parse_positioning(
                element,
                &mut math,
                snapshot.profile == ComputedStyleProfile::RuntimeBlockImageV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockPositioningV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
                    || supports_overflow_clip(snapshot.profile)
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                    || snapshot.profile
                        == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                    || snapshot.profile
                        == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                    || supports_runtime_flex
                    || root_html,
                root_html
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockPositioningV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
                    || supports_overflow_clip(snapshot.profile)
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                    || snapshot.profile
                        == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                    || snapshot.profile
                        == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                    || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1,
                cfg!(feature = "c12-5-sticky-fixture-test")
                    && snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1,
                root_html,
            )?;
            let scale = snapshot.viewport.device_scale_factor;
            let placed = if root_html {
                placed.in_layout_units(scale)
            } else {
                placed
            };
            positioning.insert(node, placed);
        }
        if css_grid_item && let Some(placement) = &element.grid_item_placement {
            grid_items.insert(node, project_css_grid_item(node, placement)?);
        }
        if output.insert(node, style).is_some() {
            return Err(StyleLayoutError::DuplicateComputedElement(node));
        }
    }
    if matches!(
        snapshot.profile,
        ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    ) {
        let grid_item_nodes = grid_nodes
            .as_ref()
            .map(|nodes| &nodes.grid_items)
            .expect("placement profile has a Grid tree context");
        for element in snapshot
            .elements
            .iter()
            .filter(|element| grid_item_nodes.contains(&element.node_id))
        {
            let placement = element.grid_item_placement.as_ref().ok_or(
                crate::StyleLayoutError::MissingComputedProperty {
                    node: element.node_id,
                    property: "grid-row-start",
                },
            )?;
            let owner = grid_nodes
                .as_ref()
                .and_then(|nodes| nodes.grid_item_owners.get(&element.node_id))
                .copied()
                .ok_or(crate::StyleLayoutError::MissingComputedElement(
                    element.node_id,
                ))?;
            let grid_style = grid_styles
                .get(&owner)
                .ok_or(crate::StyleLayoutError::MissingComputedElement(owner))?;
            let (placement, implicit_usage) = {
                let container = grid_containers
                    .get(&owner)
                    .ok_or(crate::StyleLayoutError::MissingComputedElement(owner))?;
                project_grid_item_placement(
                    element.node_id,
                    placement,
                    container,
                    grid_style.template_areas.as_ref(),
                    options.allow_implicit_named_lines
                        && snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1,
                )?
            };
            let fixed_size_item = output.get(&element.node_id).is_some_and(|style| {
                matches!(style.width, LayoutDimension::Fixed(_))
                    && matches!(style.height, LayoutDimension::Fixed(_))
            });
            let allows_positive_named_line_auto_tracks =
                implicit_usage.allows_positive_auto_track_sizing && fixed_size_item;
            let allows_positive_named_line_pair_auto_tracks =
                implicit_usage.allows_positive_named_line_pair_auto_track_sizing && fixed_size_item;
            let allows_negative_named_line_pair_auto_tracks =
                implicit_usage.allows_negative_named_line_pair_auto_track_sizing && fixed_size_item;
            let is_negative_named_line_pair_auto_tracks_both_axes =
                implicit_usage.allows_negative_named_line_pair_auto_track_sizing_both_axes;
            if implicit_usage.uses_implicit_tracks {
                let container = grid_containers
                    .get_mut(&owner)
                    .ok_or(crate::StyleLayoutError::MissingComputedElement(owner))?;
                use spinon_layout::GridPlacementMode;
                if is_negative_named_line_pair_auto_tracks_both_axes {
                    container.placement_mode = GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes;
                } else if container.placement_mode
                    == GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracksBothAxes
                {
                    // 최종 item 수와 두 축 shape는 layout validator가 검사합니다.
                } else if allows_negative_named_line_pair_auto_tracks {
                    container.placement_mode =
                        GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks;
                } else if container.placement_mode
                    == GridPlacementMode::TemplateGridNegativeNamedLinePairAutoImplicitTracks
                {
                    // 전체 Grid 자식 수를 검증할 때까지 strict pair mode를 유지합니다.
                } else if implicit_usage.requires_signed_extent {
                    container.placement_mode = GridPlacementMode::TemplateGridSignedImplicitTracks;
                } else {
                    match container.placement_mode {
                        GridPlacementMode::TemplateGridSignedImplicitTracks => {}
                        GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks
                            if !allows_positive_named_line_pair_auto_tracks =>
                        {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridImplicitTracks;
                        }
                        GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks => {}
                        GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                            if !allows_positive_named_line_auto_tracks =>
                        {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridImplicitTracks;
                        }
                        GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks
                            if allows_positive_named_line_pair_auto_tracks =>
                        {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridImplicitTracks;
                        }
                        GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks => {}
                        GridPlacementMode::TemplateGridImplicitTracks => {}
                        _ if allows_positive_named_line_pair_auto_tracks => {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridPositiveNamedLinePairAutoImplicitTracks;
                        }
                        _ if allows_positive_named_line_auto_tracks => {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridPositiveNamedLineAutoImplicitTracks;
                        }
                        _ => {
                            container.placement_mode =
                                GridPlacementMode::TemplateGridImplicitTracks;
                        }
                    }
                }
            }
            if let Some(placement) = placement {
                grid_items.insert(element.node_id, placement);
            }
        }
    }
    Ok(ProjectedStyles {
        styles: output,
        positioning,
        grid_containers,
        grid_items,
        css_math: math.into_values(),
    })
}

#[derive(Default)]
struct RuntimeGridNodes {
    flex_items: BTreeSet<NodeId>,
    hidden: BTreeSet<NodeId>,
    /// 보이는 `br`. 상자를 만들지 않으므로 Flex·Grid 아이템이 아니고 자신의 스타일도 쓰지 않는다.
    line_breaks: BTreeSet<NodeId>,
    /// 정해진 장면만 받는 profile의 Grid
    grid_containers: BTreeSet<NodeId>,
    grid_items: BTreeSet<NodeId>,
    /// 기본 HTML 화면의 Grid
    css_grids: BTreeSet<NodeId>,
    /// 항목마다 부모 Grid의 방향
    css_grid_items: BTreeMap<NodeId, TextDirection>,
    html_images: BTreeSet<NodeId>,
    html_image_grid_items: BTreeSet<NodeId>,
    grid_item_owners: BTreeMap<NodeId, NodeId>,
}

fn is_grid_profile(profile: ComputedStyleProfile) -> bool {
    matches!(
        profile,
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            | ComputedStyleProfile::RuntimeBlockFlexGridV1
            | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    )
}

fn runtime_grid_nodes(
    tree: &HostDocumentSnapshot,
    root: HostNodeHandle,
    snapshot: &ComputedStyleSnapshot,
) -> RuntimeGridNodes {
    let root_html = snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
    let displays = snapshot
        .elements
        .iter()
        .filter_map(|element| {
            element
                .properties
                .get("display")
                .map(|display| (element.node_id, display.as_str()))
        })
        .collect::<BTreeMap<_, _>>();
    let right_to_left = snapshot
        .elements
        .iter()
        .filter(|element| {
            element
                .properties
                .get("direction")
                .is_some_and(|v| v == "rtl")
        })
        .map(|element| element.node_id)
        .collect::<BTreeSet<_>>();
    let mut nodes = RuntimeGridNodes::default();
    let mut pending = vec![(root, false)];
    while let Some((parent, ancestor_hidden)) = pending.pop() {
        let display = displays.get(&parent.id()).copied().unwrap_or("block");
        let hidden = ancestor_hidden || display == "none";
        if hidden {
            nodes.hidden.insert(parent.id());
        } else if display == "grid" {
            if root_html {
                nodes.css_grids.insert(parent.id());
            } else {
                nodes.grid_containers.insert(parent.id());
            }
        }
        let Some(children) = tree.children(parent) else {
            continue;
        };
        for child in children {
            let kind = tree.node(child).map(|n| n.kind());
            if root_html
                && !hidden
                && matches!(kind, Some(HostNodeKind::Element(e)) if e.is_html_line_break())
                && displays
                    .get(&child.id())
                    .is_some_and(|value| *value != "none")
            {
                nodes.line_breaks.insert(child.id());
                continue;
            }
            if root_html && !hidden && display == "flex" {
                nodes.flex_items.insert(child.id());
            }
            let image = matches!(kind, Some(HostNodeKind::Element(e))
                if e.local_name() == "img" && e.namespace() == HTML_NAMESPACE);
            if root_html && image {
                nodes.html_images.insert(child.id());
            }
            let ignored_grid_whitespace_text = matches!(kind, Some(HostNodeKind::Text(text))
                if text.to_string_lossy().chars().all(|ch| matches!(ch, '\t' | '\n' | '\u{000c}' | '\r' | ' ')));
            if !hidden
                && display == "grid"
                && !ignored_grid_whitespace_text
                && displays
                    .get(&child.id())
                    .is_none_or(|display| *display != "none")
            {
                if root_html {
                    let direction = if right_to_left.contains(&parent.id()) {
                        TextDirection::Rtl
                    } else {
                        TextDirection::Ltr
                    };
                    nodes.css_grid_items.insert(child.id(), direction);
                } else {
                    nodes.grid_items.insert(child.id());
                    nodes.grid_item_owners.insert(child.id(), parent.id());
                    if image {
                        nodes.html_image_grid_items.insert(child.id());
                    }
                }
            }
            pending.push((child, hidden));
        }
    }
    nodes
}

#[derive(Clone, Copy, Default)]
struct GridAlignmentChecks {
    is_grid_container: bool,
    is_grid_item: bool,
    is_replaced_grid_item: bool,
    allow_c11_4_overflow_auto_minimum_fixture: bool,
    allow_c11_4_grid_text_baseline_fixture: bool,
}

fn reject_grid_alignment(
    element: &ComputedElementStyle,
    profile: ComputedStyleProfile,
    checks: GridAlignmentChecks,
) -> Result<(), StyleLayoutError> {
    let mut unsupported = Vec::new();
    if checks.is_grid_container {
        unsupported.extend([
            ("align-items", "normal"),
            ("align-content", "normal"),
            ("justify-content", "normal"),
            ("justify-items", "normal"),
        ]);
    }
    if checks.is_grid_item {
        unsupported.extend([("align-self", "auto"), ("justify-self", "auto")]);
    }
    for (property, initial) in unsupported {
        if let Some(value) = element.properties.get(property)
            && value != initial
            && !(checks.is_grid_container && property == "align-items" && value == "start")
            && !(checks.is_grid_container
                && checks.allow_c11_4_grid_text_baseline_fixture
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && property == "align-items"
                && matches!(
                    value.as_str(),
                    "baseline" | "first baseline" | "last baseline"
                ))
            && !(checks.is_grid_item
                && checks.allow_c11_4_grid_text_baseline_fixture
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && property == "align-self"
                && matches!(
                    value.as_str(),
                    "baseline" | "first baseline" | "last baseline"
                ))
            && !(checks.is_grid_container
                && checks.allow_c11_4_overflow_auto_minimum_fixture
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && property == "align-items"
                && value == "stretch")
            && !(checks.is_grid_container
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && property == "justify-items"
                && value == "start")
            && !(checks.is_grid_container
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && matches!(property, "align-content" | "justify-content")
                && value == "start")
            && !(checks.is_grid_container
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                && matches!(property, "align-content" | "justify-content")
                && value == "start")
            && !(checks.is_grid_item
                && checks.is_replaced_grid_item
                && profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                && property == "align-self"
                && value == "start")
        {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node: element.node_id,
                property,
                value: value.clone(),
            });
        }
    }
    Ok(())
}

/// 가로 기준선으로 항목을 맞추는 계산은 아직 없다. 시작 위치로 바꾸면 Chrome과 달라진다.
fn reject_inline_baseline(
    node: NodeId,
    property: &'static str,
    value: &str,
) -> Result<(), StyleLayoutError> {
    if value.ends_with("baseline") {
        return Err(unsupported_value(node, property, value));
    }
    Ok(())
}

/// 블록 배치에서 위치를 바꾸지만 아직 계산하지 않는 정렬 속성을 거부한다.
///
/// 블록의 `align-items`, `justify-content`와 블록 자식의 `align-self`처럼 배치에 영향이 없는
/// 속성은 그대로 둔다. Flex에서 쓰는 `justify-items`와 `justify-self`도 마찬가지다.
/// <https://drafts.csswg.org/css-align-3/#overview>
fn reject_block_alignment(
    element: &ComputedElementStyle,
    arranges_items: bool,
    is_item: bool,
) -> Result<(), StyleLayoutError> {
    if required(element, "display")? == "inline" {
        return Ok(());
    }
    for (property, initial, supported) in [
        ("align-content", "normal", arranges_items),
        ("justify-items", "normal", arranges_items),
        ("justify-self", "auto", is_item),
    ] {
        if !supported
            && let Some(value) = element.properties.get(property)
            && value != initial
        {
            return Err(unsupported_value(element.node_id, property, value));
        }
    }
    Ok(())
}

fn supports_positioning(profile: ComputedStyleProfile) -> bool {
    matches!(
        profile,
        ComputedStyleProfile::RuntimeFlexLayoutV1
            | ComputedStyleProfile::RuntimeFlexPaintV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
            | ComputedStyleProfile::RuntimeBlockPaintV1
            | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
            | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            | ComputedStyleProfile::RuntimeBlockImageV1
            | ComputedStyleProfile::RuntimeBlockFormattingV1
            | ComputedStyleProfile::RuntimeBlockPositioningV1
            | ComputedStyleProfile::RuntimeBlockFlexStackingV1
            | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
            | ComputedStyleProfile::RuntimeBlockFlexGridV1
            | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    )
}

fn supports_overflow_clip(profile: ComputedStyleProfile) -> bool {
    matches!(
        profile,
        ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
    )
}

fn parse_overflow(
    node: NodeId,
    property: &'static str,
    value: Option<ComputedCssOverflow>,
) -> Result<LayoutOverflow, StyleLayoutError> {
    let value = value.ok_or(StyleLayoutError::MissingComputedProperty { node, property })?;
    Ok(match value {
        ComputedCssOverflow::Visible => LayoutOverflow::Visible,
        ComputedCssOverflow::Clip => LayoutOverflow::Clip,
        ComputedCssOverflow::Hidden => LayoutOverflow::Hidden,
        ComputedCssOverflow::Scroll => LayoutOverflow::Scroll,
        ComputedCssOverflow::Auto => LayoutOverflow::Auto,
    })
}

fn supports_runtime_flex(profile: ComputedStyleProfile) -> bool {
    matches!(
        profile,
        ComputedStyleProfile::RuntimeFlexLayoutV1
            | ComputedStyleProfile::RuntimeFlexPaintV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
            | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesV1
            | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
            | ComputedStyleProfile::RuntimeBlockFlexStackingV1
            | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
            | ComputedStyleProfile::C19BoxPaintOpacityV1
            | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
            | ComputedStyleProfile::RuntimeBlockFlexGridV1
            | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    )
}

fn runtime_flex_item_nodes(
    tree: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &ComputedStyleSnapshot,
) -> BTreeSet<NodeId> {
    let display_by_node = styles
        .elements
        .iter()
        .filter_map(|element| {
            element
                .properties
                .get("display")
                .map(|display| (element.node_id, display.as_str()))
        })
        .collect::<BTreeMap<_, _>>();
    let mut flex_items = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(parent) = pending.pop() {
        let is_flex_container = display_by_node
            .get(&parent.id())
            .is_some_and(|display| *display == "flex");
        let Some(children) = tree.children(parent) else {
            continue;
        };
        for child in children {
            if is_flex_container {
                flex_items.insert(child.id());
            }
            pending.push(child);
        }
    }
    flex_items
}

fn unsupported_aspect_ratio_constraint(element: &ComputedElementStyle) -> Option<&'static str> {
    element.layout_aspect_ratio?;
    let dimensions = element.layout_dimensions;
    if dimensions.min_width != ComputedCssDimension::Auto {
        Some("min-width")
    } else if dimensions.max_width != ComputedCssMaxSize::None {
        Some("max-width")
    } else if dimensions.min_height != ComputedCssDimension::Auto {
        Some("min-height")
    } else if dimensions.max_height != ComputedCssMaxSize::None {
        Some("max-height")
    } else {
        None
    }
}

fn edge_padding_border(
    padding: LayoutLengthPercentage,
    border: f32,
    node: NodeId,
) -> Result<f32, StyleLayoutError> {
    match padding {
        LayoutLengthPercentage::LengthPx(value) => Ok(value + border),
        _ => Err(StyleLayoutError::UnsupportedComputedValue {
            node,
            property: "padding",
            value: "C11.4 ratio min/max requires fixed pixel box edges".into(),
        }),
    }
}

fn content_box_constraint(
    dimension: LayoutDimension,
    edge_sum: f32,
    node: NodeId,
) -> Result<LayoutDimension, StyleLayoutError> {
    match dimension {
        LayoutDimension::Fixed(value) => Ok(LayoutDimension::Fixed((value - edge_sum).max(0.0))),
        LayoutDimension::Auto => Ok(LayoutDimension::Auto),
        _ => Err(StyleLayoutError::UnsupportedComputedValue {
            node,
            property: "min/max-size",
            value: "C11.4 ratio min/max requires fixed pixel constraints".into(),
        }),
    }
}

/// 정수가 아닌 비율을 Chrome처럼 오차가 0.000001보다 작은 가장 간단한 분수로 바꾼다. 그 오차 안에서
/// 0과 같으면 비율이 없는 것으로 본다.
fn simple_fraction(width: f32, height: f32) -> Option<(f32, f32)> {
    /// `f32`로 정확히 나타낼 수 있는 가장 큰 연속 정수
    const LARGEST_TERM: f64 = 16_777_216.0;
    let ratio = f64::from(width / height);
    if width.fract() == 0.0 && height.fract() == 0.0 {
        return Some((width, height));
    }
    let mut previous = (0.0, 1.0);
    let mut current = (1.0, 0.0);
    let mut rest = ratio;
    loop {
        let whole = rest.floor();
        let next = (
            whole * current.0 + previous.0,
            whole * current.1 + previous.1,
        );
        if next.0 > LARGEST_TERM || next.1 > LARGEST_TERM {
            return Some((width, height));
        }
        if (next.0 / next.1 - ratio).abs() < f64::from(1e-6_f32) {
            // 두 항 모두 `LARGEST_TERM`보다 작은 정수이므로 `f32`로 정확히 옮겨진다.
            return (next.0 > 0.0).then_some((next.0 as f32, next.1 as f32));
        }
        (previous, current) = (current, next);
        rest = 1.0 / (rest - whole);
    }
}

#[cfg(test)]
mod ratio_tests {
    use super::simple_fraction;

    #[test]
    fn ratios_become_the_simplest_fraction_within_a_millionth() {
        for ((width, height), expected) in [
            ((16.0, 9.0), Some((16.0, 9.0))),
            ((1.5, 1.0), Some((3.0, 2.0))),
            ((0.333_333_3, 1.0), Some((1.0, 3.0))),
            ((1.777_777_8, 1.0), Some((16.0, 9.0))),
            // Chrome은 오차가 0.000001보다 작으면 0으로 보고 비율을 쓰지 않는다.
            ((1e-6, 1.0), Some((1.0, 1_000_000.0))),
            ((9.99e-7, 1.0), None),
            ((2e-37, 1.0), None),
        ] {
            assert_eq!(simple_fraction(width, height), expected, "{width}/{height}");
        }
    }
}

#[cfg(test)]
mod c13_2_tests {
    use super::parse_overflow;
    use spinon_core::NodeId;
    use spinon_layout::LayoutOverflow;
    use spinon_style::ComputedCssOverflow;

    #[test]
    fn scrollable_overflow_keywords_remain_distinct_in_layout_projection() {
        let node = NodeId::new(62).unwrap();
        for (computed, projected) in [
            (ComputedCssOverflow::Visible, LayoutOverflow::Visible),
            (ComputedCssOverflow::Clip, LayoutOverflow::Clip),
            (ComputedCssOverflow::Hidden, LayoutOverflow::Hidden),
            (ComputedCssOverflow::Scroll, LayoutOverflow::Scroll),
            (ComputedCssOverflow::Auto, LayoutOverflow::Auto),
        ] {
            assert_eq!(
                parse_overflow(node, "overflow-x", Some(computed)).unwrap(),
                projected
            );
        }
    }
}
