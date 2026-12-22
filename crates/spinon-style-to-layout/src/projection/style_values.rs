use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_layout::{
    FlexDirection, GridContainerInput, GridItemInput, LayoutBorder, LayoutBoxSizing,
    LayoutDimension, LayoutEdges, LayoutGap, LayoutLengthPercentage, LayoutOverflow,
    LayoutPositioning, LayoutStyle, TextDirection,
};
use spinon_style::{
    ComputedAspectRatioSizingBox, ComputedCssDimension, ComputedCssGridAutoColumns,
    ComputedCssGridAutoFlow, ComputedCssGridAutoRows, ComputedCssGridLayout,
    ComputedCssGridPlacement, ComputedCssGridTrackLengthPercentage, ComputedCssGridTrackSize,
    ComputedCssMaxSize, ComputedCssOverflow, ComputedCssPosition, ComputedCssSpacingValue,
    ComputedElementStyle, ComputedStyleProfile, ComputedStyleSnapshot,
};

mod flex_values;
mod grid_placement_values;
mod grid_values;
mod positioning_values;
mod primitive_values;
mod root_html_column_flow;
mod root_html_column_math;
mod root_html_direct_text_aspect_ratio;
mod root_html_explicit_placement;
mod root_html_fit_content_auto_rows;
mod root_html_fit_content_calc;
mod root_html_fit_content_named_area;
mod root_html_grid_alignment;
mod root_html_grid_gap;
mod root_html_grid_images;
mod root_html_grid_tracks;
pub(super) use root_html_grid_tracks::validate_measured_tracks;
mod root_html_intrinsic_auto_rows;
mod root_html_intrinsic_named_area;
mod root_html_named_area;
mod root_html_one_axis_placement;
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
use grid_placement_values::project_grid_item_placement;
use grid_values::{
    project_grid_layout_with_math,
    project_root_html_direct_text_aspect_ratio_grid_layout_with_math,
    project_root_html_one_axis_grid_layout_with_math, root_html_auto_row_stretch_candidate,
    root_html_fit_content_auto_rows_with_three_fit_mixed_row_span_tracks,
    root_html_fit_content_implicit_rows_candidate, root_html_has_intrinsic_explicit_tracks,
    root_html_has_supported_intrinsic_implicit_rows, root_html_intrinsic_auto_rows_candidate,
};
use positioning_values::parse_positioning;
use primitive_values::{
    max_size_as_dimension, parse_box_sizing, parse_dimension, parse_display, required,
    unsupported_value,
};
use root_html_direct_text_aspect_ratio::{
    root_html_direct_text_ratio_alignment_nodes, root_html_direct_text_ratio_nodes,
};
use spacing_values::{parse_gap, parse_margin, parse_nonnegative_spacing};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

pub(super) struct ProjectedStyles {
    pub styles: BTreeMap<NodeId, LayoutStyle>,
    pub positioning: BTreeMap<NodeId, LayoutPositioning>,
    pub grid_containers: BTreeMap<NodeId, GridContainerInput>,
    pub deferred_grid_ranges: Vec<usize>,
    pub grid_items: BTreeMap<NodeId, GridItemInput>,
    pub css_math: Vec<spinon_layout::LayoutCssMathValue>,
}

fn validate_root_html_fit_content_calc(
    snapshot: &ComputedStyleSnapshot,
) -> Result<(), StyleLayoutError> {
    if snapshot.profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Ok(());
    }
    for element in snapshot.elements.iter() {
        let Some(grid) = element.grid_layout.as_ref() else {
            continue;
        };
        let Some(property) = grid_values::root_html_fit_content_calc_property(grid) else {
            continue;
        };
        if !root_html_fit_content_calc::element_is_supported_scene(element) {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node: element.node_id,
                property,
                value:
                    "fit-content(calc()) requires one of the exact bounded Root HTML C11.4 scenes"
                        .to_owned(),
            });
        }
    }
    Ok(())
}

pub(super) fn root_html_fit_content_calc_intrinsic_scene(element: &ComputedElementStyle) -> bool {
    if !root_html_fit_content_calc::element_is_supported_scene(element) {
        return false;
    }
    let Some(grid) = element.grid_layout.as_ref() else {
        return false;
    };
    (grid_values::root_html_fit_content_calc_intrinsic_candidate(grid)
        && element.layout_dimensions.width == ComputedCssDimension::MaxContent)
        || (grid_values::root_html_fit_content_calc_cyclic_row_candidate(grid)
            && element.layout_dimensions.height == ComputedCssDimension::MaxContent)
}

pub(super) fn root_html_minmax_calc_minimum_candidate(element: &ComputedElementStyle) -> bool {
    let Some(grid) = element.grid_layout.as_ref() else {
        return false;
    };
    grid_values::root_html_minmax_calc_minimum::candidate(grid)
}

pub(super) fn root_html_minmax_calc_minimum_intrinsic_scene(
    element: &ComputedElementStyle,
) -> bool {
    root_html_minmax_calc_minimum_candidate(element)
        && (element.layout_dimensions.width == ComputedCssDimension::MaxContent
            || element.layout_dimensions.height == ComputedCssDimension::MaxContent)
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
    if requested_node.is_none() && content_box_ratios.is_empty() {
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
    options: super::StyleLayoutProjectionOptions,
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
    validate_root_html_fit_content_calc(snapshot)?;
    let mut output = BTreeMap::new();
    let mut positioning = BTreeMap::new();
    let mut grid_containers = BTreeMap::new();
    let mut deferred_grid_ranges = Vec::new();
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
    let grid_nodes = is_grid_profile(snapshot.profile)
        .then(|| runtime_grid_nodes(tree, root, snapshot, &grid_styles));
    let root_html_direct_text_ratio_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            root_html_direct_text_ratio_nodes(
                tree,
                snapshot,
                grid_nodes
                    .as_ref()
                    .expect("Root HTML text paint is a Grid profile"),
                &grid_styles,
            )?
        } else {
            BTreeSet::new()
        };
    let (root_html_direct_text_ratio_scene_owners, root_html_direct_text_ratio_scene_items) =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            root_html_direct_text_ratio_alignment_nodes(
                tree,
                snapshot,
                grid_nodes
                    .as_ref()
                    .expect("Root HTML text paint is a Grid profile"),
                &grid_styles,
            )
        } else {
            (BTreeSet::new(), BTreeSet::new())
        };
    if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && let Some(nodes) = grid_nodes.as_ref()
    {
        validate_root_html_intrinsic_auto_row_items(
            tree,
            snapshot,
            nodes,
            &root_html_direct_text_ratio_scene_owners,
        )?;
        root_html_fit_content_auto_rows::validate(tree, snapshot, nodes)?;
    }
    let root_html_dense_grid_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            root_html_dense_grid_nodes(&grid_styles, grid_nodes.as_ref())
        } else {
            BTreeSet::new()
        };
    let root_html_dense_route_nodes =
        root_html_dense_placement_route_nodes(&root_html_dense_grid_nodes, grid_nodes.as_ref());
    let root_html_explicit_placement_route_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_explicit_placement::candidate_nodes(
                    snapshot,
                    nodes,
                    &root_html_dense_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    let root_html_one_axis_placement_route_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_one_axis_placement::candidate_nodes(
                    snapshot,
                    nodes,
                    &root_html_dense_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    let root_html_mixed_explicit_one_axis_route_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_one_axis_placement::mixed_candidate_nodes(
                    snapshot,
                    nodes,
                    &root_html_dense_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    let root_html_mixed_cross_axis_route_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_one_axis_placement::mixed_cross_axis_candidate_nodes(
                    snapshot,
                    nodes,
                    &root_html_dense_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    let root_html_mixed_cross_axis_column_route_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_one_axis_placement::mixed_cross_axis_column_candidate_nodes(
                    snapshot,
                    nodes,
                    &root_html_dense_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    // 이미지가 차지할 명시 영역을 기존 희소 배치로 결정한다. 일반 셀의 승인 조건은 유지한다.
    let mut image_grids = root_html_one_axis_placement_route_nodes.clone();
    if !image_grids.is_empty()
        && let Some(nodes) = &grid_nodes
    {
        image_grids.retain(|owner| nodes.flex_baseline_grids.contains(owner));
        for (item, owner) in &nodes.grid_item_owners {
            if !nodes.html_image_grid_items.contains(item) {
                image_grids.remove(owner);
            }
        }
    }
    let mut root_html_one_axis_or_mixed_placement_route_nodes =
        root_html_one_axis_placement_route_nodes.clone();
    root_html_one_axis_or_mixed_placement_route_nodes.extend(
        root_html_mixed_explicit_one_axis_route_nodes
            .iter()
            .copied(),
    );
    root_html_one_axis_or_mixed_placement_route_nodes
        .extend(root_html_mixed_cross_axis_route_nodes.iter().copied());
    root_html_one_axis_or_mixed_placement_route_nodes.extend(
        root_html_mixed_cross_axis_column_route_nodes
            .iter()
            .copied(),
    );
    let root_html_auto_row_stretch_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            snapshot
                .elements
                .iter()
                .filter(|element| {
                    grid_nodes
                        .as_ref()
                        .is_some_and(|nodes| nodes.grid_containers.contains(&element.node_id))
                        && !root_html_direct_text_ratio_scene_owners.contains(&element.node_id)
                        && root_html_auto_row_stretch_element_candidate(element)
                })
                .map(|element| element.node_id)
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
    let root_html_fit_content_min_content_auto_stretch_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            snapshot
                .elements
                .iter()
                .filter(|element| {
                    grid_nodes
                        .as_ref()
                        .is_some_and(|nodes| nodes.grid_containers.contains(&element.node_id))
                        && element.grid_layout.as_ref().is_some_and(
                            grid_values::root_html_fit_content_auto_rows_with_intrinsic_tracks,
                        )
                        && element
                            .properties
                            .get("align-content")
                            .is_some_and(|value| value == "stretch")
                })
                .map(|element| element.node_id)
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
    let root_html_intrinsic_track_sizing_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            snapshot
                .elements
                .iter()
                .filter(|element| {
                    !root_html_direct_text_ratio_scene_owners.contains(&element.node_id)
                        && (element.grid_layout.as_ref().is_some_and(|grid| {
                            root_html_has_intrinsic_explicit_tracks(grid)
                                || root_html_has_supported_intrinsic_implicit_rows(grid)
                                || root_html_fit_content_implicit_rows_candidate(grid)
                                || grid_values::root_html_minmax_calc_minimum::candidate(grid)
                                || (root_html_fit_content_calc::element_is_supported_scene(element)
                                    && grid_values::root_html_fit_content_calc_intrinsic_candidate(
                                        grid,
                                    ))
                        }) || root_html_auto_row_stretch_nodes.contains(&element.node_id))
                })
                .map(|element| element.node_id)
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
    let root_html_fit_content_calc_alignment_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            snapshot
                .elements
                .iter()
                .filter(|element| {
                    grid_nodes
                        .as_ref()
                        .is_some_and(|nodes| nodes.grid_containers.contains(&element.node_id))
                        && root_html_fit_content_calc::element_is_supported_scene(element)
                })
                .map(|element| element.node_id)
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
    let root_html_minmax_calc_minimum_alignment_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            snapshot
                .elements
                .iter()
                .filter(|element| {
                    element.grid_layout.as_ref().is_some_and(|grid| {
                        grid_values::root_html_minmax_calc_minimum::candidate(grid)
                    })
                })
                .map(|element| element.node_id)
                .collect::<BTreeSet<_>>()
        } else {
            BTreeSet::new()
        };
    let mut root_html_intrinsic_placement_route_nodes =
        root_html_one_axis_or_mixed_placement_route_nodes.clone();
    root_html_intrinsic_placement_route_nodes
        .extend(root_html_intrinsic_track_sizing_nodes.iter().copied());
    let mut root_html_grid_alignment_nodes =
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
                root_html_grid_alignment::eligible_nodes(
                    tree,
                    snapshot,
                    nodes,
                    &root_html_explicit_placement_route_nodes,
                )
            })
        } else {
            BTreeSet::new()
        };
    root_html_grid_alignment_nodes.extend(root_html_direct_text_ratio_scene_owners.iter().copied());
    let mut root_html_grid_item_alignment_nodes = if snapshot.profile
        == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    {
        grid_nodes.as_ref().map_or_else(BTreeSet::new, |nodes| {
            root_html_grid_alignment::eligible_item_nodes(nodes, &root_html_grid_alignment_nodes)
        })
    } else {
        BTreeSet::new()
    };
    root_html_grid_item_alignment_nodes.extend(root_html_direct_text_ratio_scene_items);
    if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && let Some(nodes) = grid_nodes.as_ref()
    {
        root_html_named_area::validate_root_html_named_area_candidate(
            tree,
            snapshot,
            nodes,
            &root_html_dense_route_nodes,
            &root_html_explicit_placement_route_nodes,
            &root_html_intrinsic_placement_route_nodes,
        )?;
        root_html_column_flow::validate_candidate(
            tree,
            snapshot,
            nodes,
            &root_html_mixed_cross_axis_column_route_nodes,
        )?;
        validate_root_html_grid_item_capacity(snapshot, nodes)?;
    }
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
    for (element_index, element) in snapshot.elements.iter().enumerate() {
        let node = element.node_id;
        let root_html_grid_alignment_enabled = root_html_grid_alignment_nodes.contains(&node);
        let root_html_image = root_html
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.html_images.contains(&node));
        let root_html_grid_item_alignment_enabled =
            root_html_grid_item_alignment_nodes.contains(&node);
        let flex_grid = root_html
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.flex_baseline_grids.contains(&node));
        let grid_baseline = flex_grid
            && element
                .properties
                .get("align-items")
                .is_some_and(|value| is_grid_baseline(value));
        let flex_tracks = element.grid_layout.as_ref().filter(|_| flex_grid);
        let flex_fit_tracks =
            flex_tracks.is_some_and(grid_values::root_html_has_fit_content_tracks);
        let flex_intrinsic_columns = flex_tracks.is_some_and(|grid| {
            grid_values::root_html_has_intrinsic_explicit_columns(grid)
                || root_html_grid_tracks::has_track_function(&grid.columns)
        });
        let flex_function_rows =
            flex_tracks.is_some_and(|grid| root_html_grid_tracks::has_track_function(&grid.rows));
        let image_stretch = root_html_image
            && element
                .properties
                .get("align-self")
                .is_some_and(|v| v == "stretch");
        let cell_baseline = root_html
            && grid_nodes.as_ref().is_some_and(|nodes| {
                nodes
                    .grid_item_owners
                    .get(&node)
                    .is_some_and(|owner| nodes.flex_baseline_grids.contains(owner))
                    && element
                        .properties
                        .get("align-self")
                        .is_some_and(|value| is_grid_baseline(value) || value == "start")
            });
        let is_hidden_root_html_subtree_node = grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.hidden.contains(&node));
        let flex_container = root_html
            && !is_hidden_root_html_subtree_node
            && required(element, "display")? == "flex";
        let flex_item = root_html
            && !is_hidden_root_html_subtree_node
            && grid_nodes
                .as_ref()
                .is_some_and(|nodes| nodes.flex_items.contains(&node));
        if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            && !is_hidden_root_html_subtree_node
        {
            reject_root_html_grid_alignment_scope(
                element,
                GridAlignmentChecks {
                    allow_root_html_grid_alignment: root_html_grid_alignment_enabled,
                    grid_baseline,
                    flex_intrinsic_columns,
                    flex_function_rows,
                    cell_baseline,
                    image_stretch,
                    flex_container,
                    flex_item,
                    allow_root_html_grid_item_self_alignment: root_html_grid_item_alignment_enabled,
                    allow_root_html_intrinsic_content_alignment:
                        root_html_intrinsic_track_sizing_nodes.contains(&node),
                    allow_root_html_fit_content_calc_alignment:
                        root_html_fit_content_calc_alignment_nodes.contains(&node),
                    allow_root_html_minmax_calc_minimum_alignment:
                        root_html_minmax_calc_minimum_alignment_nodes.contains(&node),
                    allow_root_html_auto_row_stretch_alignment: root_html_auto_row_stretch_nodes
                        .contains(&node),
                    allow_root_html_fit_content_min_content_auto_stretch_alignment:
                        root_html_fit_content_min_content_auto_stretch_nodes.contains(&node),
                    ..GridAlignmentChecks::default()
                },
            )?;
        }
        if matches!(
            snapshot.profile,
            ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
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
        let supports_root_html_direct_text_ratio_minmax = snapshot.profile
            == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            && root_html_direct_text_ratio_nodes.contains(&element.node_id);
        let supports_c11_4_aspect_ratio_minmax =
            options.aspect_ratio_minmax_node == Some(element.node_id);
        if root_html_image
            && !is_hidden_root_html_subtree_node
            && (element.layout_math_values.contains_key("width")
                || element.layout_math_values.contains_key("height"))
        {
            root_html_grid_images::require_decoded_image(node, intrinsic_sizes)?;
        }
        if let Some(property) = unsupported_aspect_ratio_constraint(element)
            && !supports_grid_image_ratio_transfer
            && !supports_root_html_direct_text_ratio_minmax
            && !supports_c11_4_aspect_ratio_minmax
        {
            if !root_html_image
                || !size_constraints_allow(element, true, |v| v.is_finite() && v >= 0.)
            {
                return Err(StyleLayoutError::UnsupportedAspectRatioConstraint { node, property });
            }
            // 두 축이 모두 고정이어도 실제 이미지가 없으면 새 계산 경로를 열지 않는다.
            if !is_hidden_root_html_subtree_node
                && !intrinsic_sizes.is_some_and(|sizes| sizes.sizes().contains_key(&node))
            {
                return Err(spinon_layout::LayoutError::MissingIntrinsicSize(node).into());
            }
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
            max_height: if supports_size_constraints {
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
                (snapshot.profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    || root_html_image
                    || root_html_direct_text_ratio_nodes.contains(&node))
                .then(|| element.layout_aspect_ratio.map(|ratio| ratio.ratio))
                .flatten()
            } else {
                None
            },
            order: if supports_runtime_flex || flex_item {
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
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    if flex_container
                        || grid_baseline
                        || root_html_grid_alignment_enabled
                        || root_html_minmax_calc_minimum_alignment_nodes.contains(&node) =>
                {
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
            align_self: if supports_runtime_flex
                || flex_item
                || cell_baseline
                || image_stretch
                || root_html_grid_item_alignment_enabled
            {
                parse_runtime_align_self(node, required(element, "align-self")?)?
            } else {
                LayoutStyle::default().align_self
            },
            justify_self: if root_html_grid_item_alignment_enabled {
                parse_runtime_justify_self(node, required(element, "justify-self")?)?
            } else {
                LayoutStyle::default().justify_self
            },
            align_content: if supports_runtime_flex
                || flex_function_rows
                || root_html_grid_alignment_enabled
                || root_html_intrinsic_track_sizing_nodes.contains(&node)
                || root_html_fit_content_calc_alignment_nodes.contains(&node)
            {
                Some(parse_runtime_align_content(
                    node,
                    required(element, "align-content")?,
                )?)
            } else {
                None
            },
            justify_content: match snapshot.profile {
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    if is_hidden_root_html_subtree_node =>
                {
                    LayoutStyle::default().justify_content
                }
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                    if flex_container
                        || root_html_grid_alignment_enabled
                        || root_html_intrinsic_track_sizing_nodes.contains(&node)
                        || root_html_fit_content_calc_alignment_nodes.contains(&node) =>
                {
                    parse_runtime_justify_content(node, required(element, "justify-content")?)?
                }
                ComputedStyleProfile::FlexAlignmentV1
                | ComputedStyleProfile::FlexAlignmentCascadeLayersV1
                | ComputedStyleProfile::RuntimeBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
                | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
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
        if grid_nodes
            .as_ref()
            .is_some_and(|nodes| nodes.hidden.contains(&node))
        {
            style.display = spinon_layout::LayoutDisplay::None;
        }
        if let Some(nodes) = grid_nodes.as_ref() {
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && (nodes.grid_containers.contains(&node) || nodes.grid_items.contains(&node))
            {
                validate_root_html_grid_box_inputs(element, nodes, &root_html_dense_route_nodes)?;
            }
            if nodes.grid_containers.contains(&node) {
                reject_grid_alignment(
                    element,
                    snapshot.profile,
                    GridAlignmentChecks {
                        is_grid_container: true,
                        grid_baseline,
                        flex_intrinsic_columns,
                        flex_function_rows,
                        allow_root_html_grid_alignment: root_html_grid_alignment_nodes
                            .contains(&node),
                        allow_root_html_intrinsic_content_alignment:
                            root_html_intrinsic_track_sizing_nodes.contains(&node),
                        allow_root_html_fit_content_calc_alignment:
                            root_html_fit_content_calc_alignment_nodes.contains(&node),
                        allow_root_html_minmax_calc_minimum_alignment:
                            root_html_minmax_calc_minimum_alignment_nodes.contains(&node),
                        allow_root_html_auto_row_stretch_alignment:
                            root_html_auto_row_stretch_nodes.contains(&node),
                        allow_root_html_fit_content_min_content_auto_stretch_alignment:
                            root_html_fit_content_min_content_auto_stretch_nodes.contains(&node),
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
                        cell_baseline,
                        image_stretch,
                        is_replaced_grid_item: supports_grid_image_ratio_transfer
                            && options.allow_c11_4_replaced_grid_item_align_self_start,
                        allow_root_html_grid_alignment: root_html_grid_item_alignment_nodes
                            .contains(&node),
                        allow_c11_4_overflow_auto_minimum_fixture: options
                            .allow_c11_4_overflow_auto_minimum_fixture,
                        allow_c11_4_grid_text_baseline_fixture: options
                            .allow_c11_4_grid_text_baseline_fixture,
                        ..GridAlignmentChecks::default()
                    },
                )?;
            }
        }
        if style.display == spinon_layout::LayoutDisplay::Grid {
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
            let mut container = if snapshot.profile
                == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_direct_text_ratio_scene_owners.contains(&node)
            {
                project_root_html_direct_text_aspect_ratio_grid_layout_with_math(
                    node,
                    grid,
                    snapshot.profile,
                    &mut math,
                )?
            } else if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_one_axis_or_mixed_placement_route_nodes.contains(&node)
            {
                project_root_html_one_axis_grid_layout_with_math(
                    node,
                    grid,
                    snapshot.profile,
                    &mut math,
                )?
            } else if flex_fit_tracks {
                grid_values::project_flex_fit_tracks(node, grid, &mut math)?
            } else {
                project_grid_layout_with_math(node, grid, snapshot.profile, &mut math)?
            };
            if flex_grid {
                if root_html_grid_tracks::needs_measured_tracks(element, grid) {
                    deferred_grid_ranges.push(element_index);
                }
                if flex_intrinsic_columns
                    || flex_function_rows
                    || container.placement_mode
                        == spinon_layout::GridPlacementMode::RootHtmlIntrinsicTrackSizingV1
                {
                    // Flex 안의 명시 행과 열은 직접 자식의 글자와 이미지 측정을 사용합니다.
                    container.placement_mode = spinon_layout::GridPlacementMode::Existing;
                }
            }
            let root_html_fit_content_rows = snapshot.profile
                == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && grid_values::root_html_fit_content_implicit_rows_candidate(grid);
            if root_html_fit_content_rows {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlFitContentAutoRowsV1;
            } else if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_direct_text_ratio_scene_owners.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlDirectTextAspectRatioV1;
            } else if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_grid_alignment_nodes.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlGridItemSelfAlignmentV1;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_explicit_placement_route_nodes.contains(&node)
                && !root_html_fit_content_rows
            {
                // The explicit-only normalizer owns placement. The typed alignment values above
                // remain on each item LayoutStyle and are still consumed by the layout engine.
                container.placement_mode = spinon_layout::GridPlacementMode::ExplicitOnly;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_mixed_explicit_one_axis_route_nodes.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlMixedExplicitOneAxisAutoPlacementV1;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_mixed_cross_axis_route_nodes.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlMixedCrossAxisAutoPlacementV1;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_mixed_cross_axis_column_route_nodes.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlMixedCrossAxisColumnAutoPlacementV1;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_auto_row_stretch_nodes.contains(&node)
            {
                container.placement_mode =
                    spinon_layout::GridPlacementMode::RootHtmlAutoRowStretchV1;
                container.track_sizing_trace_enabled = true;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_one_axis_placement_route_nodes.contains(&node)
                && !root_html_intrinsic_track_sizing_nodes.contains(&node)
            {
                container.placement_mode = if image_grids.contains(&node) {
                    spinon_layout::GridPlacementMode::SparseRow
                } else {
                    spinon_layout::GridPlacementMode::RootHtmlOneAxisAutoPlacementV1
                };
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 {
                container.justify_items = parse_runtime_justify_items(
                    node,
                    required(element, "justify-items")?,
                    true,
                    false,
                )?;
            } else if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_grid_alignment_nodes.contains(&node)
            {
                container.justify_items = parse_runtime_justify_items(
                    node,
                    required(element, "justify-items")?,
                    true,
                    true,
                )?;
            }
            if snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && element.grid_layout.as_ref().is_some_and(|grid| {
                    grid.columns_auto_repeat.is_some() || grid.rows_auto_repeat.is_some()
                })
            {
                // Keep the default Root HTML candidate isolated from the opt-in C11.4
                // TrackSizing profile after its strict adapter validation.
                container.placement_mode = spinon_layout::GridPlacementMode::RootHtmlAutoRepeatV1;
            }
            grid_containers.insert(node, container);
        }
        if supports_positioning(snapshot.profile) {
            positioning.insert(
                node,
                parse_positioning(
                    element,
                    &mut math,
                    snapshot.profile == ComputedStyleProfile::RuntimeBlockImageV1
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockPositioningV1
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
                        || supports_overflow_clip(snapshot.profile)
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
                        || supports_runtime_flex,
                    snapshot.profile == ComputedStyleProfile::RuntimeBlockPositioningV1
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
                        || supports_overflow_clip(snapshot.profile)
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
                        || snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
                        || snapshot.profile
                            == ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1,
                    cfg!(feature = "c12-5-sticky-fixture-test")
                        && snapshot.profile == ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1,
                )?,
            );
        }
        if output.insert(node, style).is_some() {
            return Err(StyleLayoutError::DuplicateComputedElement(node));
        }
    }
    let root_html_named_area_route = snapshot.profile
        == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && grid_styles
            .values()
            .any(|grid| grid.template_areas.is_some());
    let root_html_column_flow_route = snapshot.profile
        == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        && grid_styles
            .values()
            .any(|grid| grid.auto_flow == ComputedCssGridAutoFlow::Column);
    let root_html_dense_route = !root_html_dense_route_nodes.is_empty();
    let root_html_explicit_placement_route = !root_html_explicit_placement_route_nodes.is_empty();
    let root_html_one_axis_placement_route =
        !root_html_one_axis_or_mixed_placement_route_nodes.is_empty();
    if matches!(
        snapshot.profile,
        ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
            | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
            | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1
    ) || root_html_named_area_route
        || root_html_column_flow_route
        || root_html_dense_route
        || root_html_explicit_placement_route
        || root_html_one_axis_placement_route
    {
        let is_root_html = snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
        let grid_item_nodes = grid_nodes
            .as_ref()
            .map(|nodes| &nodes.grid_items)
            .expect("placement profile has a Grid tree context");
        for element in snapshot.elements.iter().filter(|element| {
            if !grid_item_nodes.contains(&element.node_id) {
                return false;
            }
            if !is_root_html {
                return true;
            }
            grid_nodes
                .as_ref()
                .and_then(|nodes| nodes.grid_item_owners.get(&element.node_id))
                .is_some_and(|owner| {
                    root_html_dense_route_nodes.contains(owner)
                        || root_html_explicit_placement_route_nodes.contains(owner)
                        || root_html_one_axis_or_mixed_placement_route_nodes.contains(owner)
                        || grid_styles.get(owner).is_some_and(|grid| {
                            grid.template_areas.is_some()
                                || grid.auto_flow == ComputedCssGridAutoFlow::Column
                        })
                })
        }) {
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
    if root_html && let Some(nodes) = &grid_nodes {
        root_html_grid_images::validate(nodes, &output, &grid_containers, intrinsic_sizes)?;
    }
    Ok(ProjectedStyles {
        deferred_grid_ranges,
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
    grid_containers: BTreeSet<NodeId>,
    grid_container_handles: BTreeMap<NodeId, HostNodeHandle>,
    flex_baseline_grids: BTreeSet<NodeId>,
    grid_items: BTreeSet<NodeId>,
    html_images: BTreeSet<NodeId>,
    html_image_grid_items: BTreeSet<NodeId>,
    grid_item_owners: BTreeMap<NodeId, NodeId>,
}

fn root_html_auto_row_stretch_element_candidate(element: &ComputedElementStyle) -> bool {
    element
        .grid_layout
        .as_ref()
        .is_some_and(root_html_auto_row_stretch_candidate)
        && root_html_auto_row_content_alignment_is_supported(
            element.properties.get("align-content").map(String::as_str),
        )
        && [
            ("align-items", "normal"),
            ("justify-content", "normal"),
            ("justify-items", "normal"),
        ]
        .into_iter()
        .all(|(property, expected)| {
            element.properties.get(property).map(String::as_str) == Some(expected)
        })
}

fn root_html_auto_row_content_alignment_is_supported(value: Option<&str>) -> bool {
    matches!(
        value,
        Some(
            "normal"
                | "stretch"
                | "start"
                | "flex-start"
                | "end"
                | "flex-end"
                | "center"
                | "safe center"
                | "unsafe center"
                | "safe end"
                | "unsafe end"
                | "safe start"
                | "unsafe start"
                | "safe flex-start"
                | "unsafe flex-start"
                | "safe flex-end"
                | "unsafe flex-end"
                | "space-between"
                | "space-around"
                | "space-evenly"
                | "baseline"
        )
    )
}

fn root_html_auto_row_stretch_row_gap_with_math(
    value: ComputedCssSpacingValue,
    math: Option<&spinon_style::ComputedCssMath>,
) -> bool {
    if let Some(expression) = math {
        return root_html_column_math::supported_root_html_auto_track_calc(expression);
    }
    match value {
        ComputedCssSpacingValue::LengthPx(value) => {
            value.is_finite() && (0.0..=7.5).contains(&value)
        }
        ComputedCssSpacingValue::Percentage(fraction)
            if fraction.is_finite() && fraction >= 0.0 =>
        {
            let used_gap = f64::from(fraction) * 40.0;
            let grid_extent = used_gap * 2.0 + 30.0;
            grid_extent.is_finite() && grid_extent <= f64::from(f32::MAX)
        }
        ComputedCssSpacingValue::Normal => true,
        ComputedCssSpacingValue::Percentage(_)
        | ComputedCssSpacingValue::Auto
        | ComputedCssSpacingValue::Unsupported => false,
    }
}

#[cfg(test)]
fn root_html_auto_row_stretch_row_gap_is_supported(value: ComputedCssSpacingValue) -> bool {
    root_html_auto_row_stretch_row_gap_with_math(value, None)
}

#[cfg(test)]
mod root_html_auto_row_content_alignment_tests {
    use super::{
        root_html_auto_row_content_alignment_is_supported,
        root_html_auto_row_stretch_row_gap_is_supported,
        root_html_auto_row_stretch_row_gap_with_math,
    };
    use spinon_style::{ComputedCssMath, ComputedCssSpacingValue};

    #[test]
    fn allowlist_keeps_baseline_safety_and_unknown_values_closed() {
        for value in [
            "normal",
            "stretch",
            "baseline",
            "start",
            "flex-start",
            "end",
            "flex-end",
            "center",
            "safe center",
            "unsafe center",
            "safe end",
            "unsafe end",
            "safe start",
            "unsafe start",
            "safe flex-start",
            "unsafe flex-start",
            "safe flex-end",
            "unsafe flex-end",
            "space-between",
            "space-around",
            "space-evenly",
        ] {
            assert!(
                root_html_auto_row_content_alignment_is_supported(Some(value)),
                "{value} should be admitted by the fixed auto-row profile"
            );
        }

        for value in [
            "first baseline",
            "last baseline",
            "center safe",
            "safe end center",
            "safe baseline",
            "unsafe center end",
            "self-start",
            "space-between safe",
            "unknown",
        ] {
            assert!(
                !root_html_auto_row_content_alignment_is_supported(Some(value)),
                "{value} should remain outside the fixed auto-row profile"
            );
        }
        assert!(!root_html_auto_row_content_alignment_is_supported(None));
    }

    #[test]
    fn row_gap_admits_finite_px_values_and_representable_percentages() {
        for accepted in [0.0, 2.5, 5.0, 7.5] {
            assert!(
                root_html_auto_row_stretch_row_gap_is_supported(ComputedCssSpacingValue::LengthPx(
                    accepted
                )),
                "{accepted}px should be admitted by the fixed auto-row profile"
            );
        }

        for rejected in [-0.5, 7.5001, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                !root_html_auto_row_stretch_row_gap_is_supported(
                    ComputedCssSpacingValue::LengthPx(rejected)
                ),
                "{rejected}px should remain outside the fixed auto-row profile"
            );
        }

        for accepted in [0.0, 0.0625, 0.125, 0.1875, 0.2, 1.0, 1.2] {
            assert!(
                root_html_auto_row_stretch_row_gap_is_supported(
                    ComputedCssSpacingValue::Percentage(accepted)
                ),
                "percentage fraction {accepted} should be admitted by the definite auto-row profile"
            );
        }
        assert!(root_html_auto_row_stretch_row_gap_is_supported(
            ComputedCssSpacingValue::Normal
        ));

        let maximum_fraction = ((f64::from(f32::MAX) - 30.0) / 80.0) as f32;
        assert!(root_html_auto_row_stretch_row_gap_is_supported(
            ComputedCssSpacingValue::Percentage(maximum_fraction)
        ));
        let next_fraction = f32::from_bits(maximum_fraction.to_bits() + 1);
        for rejected in [
            ComputedCssSpacingValue::Percentage(-0.05),
            ComputedCssSpacingValue::Percentage(f32::NAN),
            ComputedCssSpacingValue::Percentage(f32::INFINITY),
            ComputedCssSpacingValue::Percentage(f32::NEG_INFINITY),
            ComputedCssSpacingValue::Percentage(f32::MAX),
            ComputedCssSpacingValue::Percentage(next_fraction),
            ComputedCssSpacingValue::Auto,
            ComputedCssSpacingValue::Unsupported,
        ] {
            assert!(
                !root_html_auto_row_stretch_row_gap_is_supported(rejected),
                "{rejected:?} should remain outside the fixed auto-row profile"
            );
        }
    }

    #[test]
    fn row_gap_math_requires_one_finite_signed_length_and_percentage() {
        for expression in [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(2.0),
                ComputedCssMath::Percentage(0.0625),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(1.0),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::Percentage(0.1))),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(2.0))),
                ComputedCssMath::Percentage(0.25),
            ]),
        ] {
            assert!(root_html_auto_row_stretch_row_gap_with_math(
                ComputedCssSpacingValue::Unsupported,
                Some(&expression)
            ));
        }

        for expression in [
            ComputedCssMath::LengthPx(5.0),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(1.0),
                ComputedCssMath::LengthPx(2.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(1.0),
                ComputedCssMath::Percentage(f32::NAN),
            ]),
        ] {
            assert!(!root_html_auto_row_stretch_row_gap_with_math(
                ComputedCssSpacingValue::Unsupported,
                Some(&expression)
            ));
        }
    }
}

fn validate_root_html_intrinsic_auto_row_items(
    tree: &HostDocumentSnapshot,
    snapshot: &ComputedStyleSnapshot,
    nodes: &RuntimeGridNodes,
    direct_text_ratio_owners: &BTreeSet<NodeId>,
) -> Result<(), StyleLayoutError> {
    let candidates = snapshot
        .elements
        .iter()
        .filter(|element| {
            nodes.grid_containers.contains(&element.node_id)
                && !direct_text_ratio_owners.contains(&element.node_id)
                && element.grid_layout.as_ref().is_some_and(|grid| {
                    root_html_intrinsic_auto_rows_candidate(grid)
                        || root_html_auto_row_stretch_candidate(grid)
                })
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(());
    }
    let node = candidates[0].node_id;
    let unsupported = |value: &'static str| StyleLayoutError::UnsupportedComputedValue {
        node,
        property: "grid-auto-rows",
        value: value.to_owned(),
    };
    let unsupported_item =
        |item: NodeId, value: &'static str| StyleLayoutError::UnsupportedComputedValue {
            node: item,
            property: "grid-auto-rows",
            value: value.to_owned(),
        };
    if candidates.len() != 1 || nodes.grid_containers.len() != 1 {
        return Err(unsupported(
            "Root HTML intrinsic implicit rows require exactly one visible Grid owner",
        ));
    }
    let element = candidates[0];
    if element
        .grid_layout
        .as_ref()
        .is_some_and(root_html_auto_row_stretch_candidate)
        && !root_html_auto_row_content_alignment_is_supported(
            element.properties.get("align-content").map(String::as_str),
        )
    {
        return Err(StyleLayoutError::UnsupportedComputedValue {
            node: element.node_id,
            property: "align-content",
            value: element
                .properties
                .get("align-content")
                .cloned()
                .unwrap_or_else(|| "<missing>".to_owned()),
        });
    }
    let auto_row_stretch = root_html_auto_row_stretch_element_candidate(element);
    let mut item_count = 0usize;
    {
        let Some(grid) = element.grid_layout.as_ref() else {
            return Err(unsupported(
                "Root HTML intrinsic implicit rows require computed Grid tracks",
            ));
        };
        if !nodes.grid_containers.contains(&element.node_id)
            || (!root_html_intrinsic_auto_rows_candidate(grid) && !auto_row_stretch)
        {
            return Err(unsupported(
                "Root HTML intrinsic implicit rows lost their owner route",
            ));
        }
        let Some(owner) = nodes.grid_container_handles.get(&element.node_id).copied() else {
            return Err(unsupported(
                "Root HTML intrinsic implicit rows require a parsed Grid owner",
            ));
        };
        if auto_row_stretch {
            let dimensions = element.layout_dimensions;
            let exact_40px = |dimension| matches!(dimension, ComputedCssDimension::LengthPx(value) if value == 40.0);
            let automatic_size = dimensions.min_width == ComputedCssDimension::Auto
                && dimensions.max_width == ComputedCssMaxSize::None
                && dimensions.min_height == ComputedCssDimension::Auto
                && dimensions.max_height == ComputedCssMaxSize::None;
            if !root_html_auto_row_stretch_row_gap_with_math(
                element.layout_spacing.row_gap,
                element.layout_math_values.get("row-gap"),
            ) {
                return Err(StyleLayoutError::UnsupportedComputedValue {
                    node: element.node_id,
                    property: "row-gap",
                    value: element
                        .properties
                        .get("row-gap")
                        .cloned()
                        .unwrap_or_else(|| format!("{:?}", element.layout_spacing.row_gap)),
                });
            }
            if !exact_40px(dimensions.width)
                || !exact_40px(dimensions.height)
                || !automatic_size
                || element.layout_aspect_ratio.is_some()
                || element.layout_position != ComputedCssPosition::Static
                || element.layout_spacing.column_gap != ComputedCssSpacingValue::LengthPx(0.0)
                || !root_html_auto_row_content_alignment_is_supported(
                    element.properties.get("align-content").map(String::as_str),
                )
                || element.properties.get("align-items").map(String::as_str) != Some("normal")
            {
                return Err(unsupported(
                    "Root HTML auto-row stretch requires a 40x40px static Grid, zero column-gap, a supported align-content value, and align-items:normal",
                ));
            }
        }
        let children = tree
            .children(owner)
            .ok_or_else(|| {
                unsupported("Root HTML intrinsic implicit rows require inspectable direct items")
            })?
            .collect::<Vec<_>>();
        let visible_item_count = children
            .iter()
            .copied()
            .filter(|child| !nodes.hidden.contains(&child.id()))
            .filter(|child| {
                tree.node(*child).is_none_or(|child_node| {
                    !matches!(child_node.kind(), HostNodeKind::Text(text)
                        if root_html_intrinsic_auto_rows::is_whitespace_text(&text.to_string_lossy()))
                })
            })
            .count();
        let Some(exceeds_track_limit) = root_html_intrinsic_auto_rows::exceeds_track_limit(
            visible_item_count,
            grid.columns.len(),
            grid.rows.len(),
            spinon_layout::GRID_MAX_TRACKS,
        ) else {
            return Err(unsupported(
                "Root HTML intrinsic implicit rows require a non-empty explicit column list",
            ));
        };
        if exceeds_track_limit {
            return Err(unsupported(
                "Root HTML intrinsic implicit rows exceed the 10,000-track limit",
            ));
        }
        if auto_row_stretch && !matches!(visible_item_count, 2 | 3) {
            return Err(unsupported(
                "Root HTML auto-row stretch requires two or three visible direct items",
            ));
        }
        if auto_row_stretch
            && !matches!(
                element.properties.get("align-content").map(String::as_str),
                Some("normal" | "stretch")
            )
            && visible_item_count != 3
        {
            return Err(unsupported(
                "Root HTML positional and distributed auto-row alignment requires one fixed item and two direct-text rows",
            ));
        }
        let item_styles_by_node = snapshot
            .elements
            .iter()
            .map(|item| (item.node_id, item))
            .collect::<BTreeMap<_, _>>();
        let mut visible_item_index = 0usize;
        for child in children {
            if nodes.hidden.contains(&child.id()) {
                continue;
            }
            let Some(child_node) = tree.node(child) else {
                return Err(unsupported(
                    "Root HTML intrinsic implicit rows require inspectable direct items",
                ));
            };
            let text_source = match child_node.kind() {
                HostNodeKind::Text(text)
                    if root_html_intrinsic_auto_rows::is_whitespace_text(
                        &text.to_string_lossy(),
                    ) =>
                {
                    continue;
                }
                HostNodeKind::Element(item)
                    if item.namespace() == HTML_NAMESPACE
                        && item.local_name() == "div"
                        && !nodes.grid_containers.contains(&child.id()) =>
                {
                    let descendants = tree
                        .children(child)
                        .ok_or_else(|| {
                            unsupported_item(
                                child.id(),
                                "direct Grid item has no inspectable child list",
                            )
                        })?
                        .collect::<Vec<_>>();
                    match descendants.as_slice() {
                        [] => None,
                        [text_handle] => {
                            let Some(text_node) = tree.node(*text_handle) else {
                                return Err(unsupported_item(
                                    child.id(),
                                    "text-bearing Grid item has an uninspectable child",
                                ));
                            };
                            match text_node.kind() {
                                HostNodeKind::Text(text) => {
                                    let source = text.to_string_lossy();
                                    if root_html_intrinsic_auto_rows::supports_text_source(&source)
                                    {
                                        Some(source)
                                    } else {
                                        return Err(unsupported_item(
                                            child.id(),
                                            "text-bearing Grid items require one direct child with ASCII alphabetic tokens separated by collapsible ASCII whitespace",
                                        ));
                                    }
                                }
                                _ => {
                                    return Err(unsupported_item(
                                        child.id(),
                                        "text-bearing Grid items require one direct child with ASCII alphabetic tokens separated by collapsible ASCII whitespace",
                                    ));
                                }
                            }
                        }
                        _ => {
                            return Err(unsupported_item(
                                child.id(),
                                "text-bearing Grid items require one direct text child and no nested markup",
                            ));
                        }
                    }
                }
                _ => {
                    return Err(unsupported(
                        "Root HTML intrinsic implicit rows require visible direct HTML div items",
                    ));
                }
            };
            let text_item = text_source.is_some();
            let item_index = visible_item_index;
            visible_item_index = visible_item_index.checked_add(1).ok_or_else(|| {
                unsupported("Root HTML intrinsic implicit row item count overflowed")
            })?;
            let supported_auto_row_stretch_item = matches!(
                (visible_item_count, item_index, text_source.as_deref()),
                (2, 0, None)
                    | (3, 0, None)
                    | (2, 1, Some(_))
                    | (3, 1, Some("A"))
                    | (3, 2, Some("B"))
            );
            if auto_row_stretch && !supported_auto_row_stretch_item {
                return Err(unsupported_item(
                    child.id(),
                    "Root HTML auto-row stretch requires one empty fixed item followed by its supported direct-text item shape",
                ));
            }
            let Some(item_style) = item_styles_by_node.get(&child.id()).copied() else {
                return Err(unsupported_item(
                    child.id(),
                    "Root HTML intrinsic implicit rows require computed direct-item style",
                ));
            };
            let dimensions = item_style.layout_dimensions;
            let fixed_nonnegative = |dimension| {
                matches!(dimension, ComputedCssDimension::LengthPx(value)
                    if value.is_finite() && value >= 0.0)
            };
            let auto_placement = item_style
                .grid_item_placement
                .as_ref()
                .is_some_and(|placement| {
                    [
                        &placement.row_start,
                        &placement.row_end,
                        &placement.column_start,
                        &placement.column_end,
                    ]
                    .into_iter()
                    .all(|value| matches!(value, ComputedCssGridPlacement::Auto))
                });
            let supported_width = if text_item {
                dimensions.width == ComputedCssDimension::Auto
            } else {
                fixed_nonnegative(dimensions.width)
            };
            let supported_size = supported_width
                && dimensions.min_width == ComputedCssDimension::Auto
                && dimensions.max_width == ComputedCssMaxSize::None
                && dimensions.min_height == ComputedCssDimension::Auto
                && dimensions.max_height == ComputedCssMaxSize::None
                && if text_item {
                    dimensions.height == ComputedCssDimension::Auto
                } else {
                    fixed_nonnegative(dimensions.height)
                };
            let auto_row_stretch_size = !auto_row_stretch
                || text_item
                || (dimensions.width == ComputedCssDimension::LengthPx(40.0)
                    && dimensions.height == ComputedCssDimension::LengthPx(10.0));
            let auto_row_stretch_alignment = !auto_row_stretch
                || ["align-self", "justify-self"].into_iter().all(|property| {
                    item_style.properties.get(property).map(String::as_str) == Some("auto")
                });
            let supported_text_style = !text_item
                || (item_style.font_size_css_px == 10.0
                    && [
                        ("font-family", "monospace"),
                        ("font-weight", "400"),
                        ("font-style", "normal"),
                        ("line-height", "10px"),
                        ("white-space-collapse", "collapse"),
                        ("text-wrap-mode", "wrap"),
                        ("word-break", "normal"),
                        ("overflow-wrap", "normal"),
                        ("direction", "ltr"),
                        ("writing-mode", "horizontal-tb"),
                        ("text-transform", "none"),
                        ("text-align", "start"),
                    ]
                    .iter()
                    .all(|(property, expected)| {
                        item_style
                            .properties
                            .get(*property)
                            .is_some_and(|value| value == expected)
                    }));
            if !supported_size
                || !auto_row_stretch_size
                || !auto_row_stretch_alignment
                || item_style.layout_aspect_ratio.is_some()
                || item_style.layout_position != ComputedCssPosition::Static
                || !auto_placement
            {
                return Err(unsupported_item(
                    child.id(),
                    if text_item {
                        "text Grid items require auto width/height/min/max, static positioning, and auto Grid placement"
                    } else {
                        "empty Grid items require fixed non-negative width/height, auto min/max sizes, static positioning, and auto Grid placement"
                    },
                ));
            }
            if !supported_text_style {
                return Err(unsupported_item(
                    child.id(),
                    "text Grid items require monospace 10px font, 10px line-height, normal whitespace wrapping, and horizontal LTR text",
                ));
            }
            item_count = item_count.checked_add(1).ok_or_else(|| {
                unsupported("Root HTML intrinsic implicit row item count overflowed")
            })?;
        }
    }
    if item_count == 0 {
        return Err(unsupported(
            "Root HTML intrinsic implicit rows require at least one visible direct item",
        ));
    }
    if auto_row_stretch && !matches!(item_count, 2 | 3) {
        return Err(unsupported(
            "Root HTML auto-row stretch requires two or three visible direct items",
        ));
    }
    Ok(())
}

fn root_html_dense_grid_nodes(
    grid_styles: &BTreeMap<NodeId, &ComputedCssGridLayout>,
    grid_nodes: Option<&RuntimeGridNodes>,
) -> BTreeSet<NodeId> {
    let Some(grid_nodes) = grid_nodes else {
        return BTreeSet::new();
    };
    grid_styles
        .iter()
        .filter_map(|(node, grid)| {
            (grid_nodes.grid_containers.contains(node)
                && matches!(
                    grid.auto_flow,
                    ComputedCssGridAutoFlow::RowDense | ComputedCssGridAutoFlow::ColumnDense
                ))
            .then_some(*node)
        })
        .collect()
}

fn root_html_dense_placement_route_nodes(
    dense_grid_nodes: &BTreeSet<NodeId>,
    grid_nodes: Option<&RuntimeGridNodes>,
) -> BTreeSet<NodeId> {
    let Some(grid_nodes) = grid_nodes else {
        return BTreeSet::new();
    };
    let mut related = dense_grid_nodes.clone();
    let mut pending = related.iter().copied().collect::<Vec<_>>();
    while let Some(child) = pending.pop() {
        if let Some(parent) = grid_nodes.grid_item_owners.get(&child).copied()
            && related.insert(parent)
        {
            pending.push(parent);
        }
    }
    related
}

fn validate_root_html_grid_item_capacity(
    snapshot: &ComputedStyleSnapshot,
    nodes: &RuntimeGridNodes,
) -> Result<(), StyleLayoutError> {
    let mut item_counts = BTreeMap::<NodeId, usize>::new();
    for owner in nodes.grid_item_owners.values() {
        let count = item_counts.entry(*owner).or_default();
        *count =
            count
                .checked_add(1)
                .ok_or_else(|| StyleLayoutError::UnsupportedComputedValue {
                    node: *owner,
                    property: "grid-auto-rows",
                    value: "Root HTML Grid item 수가 표현 가능한 범위를 넘었습니다".to_owned(),
                })?;
    }
    for element in snapshot.elements.iter() {
        if !nodes.grid_containers.contains(&element.node_id) {
            continue;
        }
        let grid = element.grid_layout.as_ref().ok_or_else(|| {
            StyleLayoutError::UnsupportedComputedValue {
                node: element.node_id,
                property: "grid-template-columns",
                value: "computed Grid track 정보가 없습니다".to_owned(),
            }
        })?;
        if grid.auto_flow == ComputedCssGridAutoFlow::Column {
            // column-flow의 explicit-plus-implicit column cap은 전용 후보 검증기에서 확인합니다.
            continue;
        }
        let (explicit_columns, explicit_rows) =
            grid_values::root_html_auto_repeat::expanded_track_counts(element, grid)?;
        let explicit_capacity = explicit_columns.checked_mul(explicit_rows).ok_or_else(|| {
            StyleLayoutError::UnsupportedComputedValue {
                node: element.node_id,
                property: if grid.columns_auto_repeat.is_some() {
                    "grid-template-columns"
                } else {
                    "grid-template-rows"
                },
                value: "Root HTML Grid expanded explicit cell capacity overflowed".to_owned(),
            }
        })?;
        if grid.columns_auto_repeat.is_some() || grid.rows_auto_repeat.is_some() {
            for item in snapshot
                .elements
                .iter()
                .filter(|item| nodes.grid_item_owners.get(&item.node_id) == Some(&element.node_id))
            {
                let placement = item.grid_item_placement.as_ref().ok_or_else(|| {
                    StyleLayoutError::UnsupportedComputedValue {
                        node: item.node_id,
                        property: "grid-row-start",
                        value: "Root HTML auto-repeat requires typed default-auto item placement"
                            .to_owned(),
                    }
                })?;
                if [
                    &placement.row_start,
                    &placement.row_end,
                    &placement.column_start,
                    &placement.column_end,
                ]
                .into_iter()
                .any(|value| !matches!(value, ComputedCssGridPlacement::Auto))
                {
                    return Err(StyleLayoutError::UnsupportedComputedValue {
                        node: item.node_id,
                        property: "grid-row-start",
                        value: "Root HTML auto-repeat requires all grid item placement longhands to be auto"
                            .to_owned(),
                    });
                }
            }
        }
        let item_count = item_counts
            .get(&element.node_id)
            .copied()
            .unwrap_or_default();
        let is_fixed_implicit_row_track = |track: &ComputedCssGridTrackSize| {
            matches!(
                track,
                ComputedCssGridTrackSize::LengthPx(value)
                    | ComputedCssGridTrackSize::Percentage(value)
                    | ComputedCssGridTrackSize::Fraction(value)
                    if value.is_finite() && *value >= 0.0
            )
        };
        let single_positive_px_track = |tracks: &[ComputedCssGridTrackSize]| {
            matches!(
                tracks,
                [ComputedCssGridTrackSize::LengthPx(value)]
                    if value.is_finite() && *value > 0.0
            )
        };
        let root_implicit_rows_common = grid.auto_flow == ComputedCssGridAutoFlow::Row
            && matches!(grid.auto_columns, ComputedCssGridAutoColumns::Auto)
            && grid.template_areas.is_none()
            && grid.columns_auto_repeat.is_none()
            && grid.rows_auto_repeat.is_none();
        let has_intrinsic_columns = grid_values::root_html_has_intrinsic_explicit_columns(grid);
        let intrinsic_column_auto_row_capacity = has_intrinsic_columns
            && !grid
                .columns
                .iter()
                .chain(&grid.rows)
                .any(|track| matches!(track, ComputedCssGridTrackSize::FitContent(_)));
        let fixed_track_auto_row_capacity =
            !grid_values::root_html_has_intrinsic_explicit_tracks(grid)
                && single_positive_px_track(&grid.columns)
                && grid.columns_fixed_repeat_group_count == 0
                && grid.rows_fixed_repeat_group_count == 0;
        let intrinsic_auto_row_capacity =
            grid_values::root_html_has_supported_intrinsic_implicit_rows(grid)
                && root_implicit_rows_common
                && single_positive_px_track(&grid.rows)
                && (fixed_track_auto_row_capacity
                    || (grid_values::root_html_has_intrinsic_implicit_min_content_rows(grid)
                        && intrinsic_column_auto_row_capacity));
        let fit_content_auto_row_capacity =
            grid_values::root_html_fit_content_implicit_rows_candidate(grid)
                && root_implicit_rows_common;
        let auto_row_stretch_capacity =
            grid_values::root_html_auto_row_stretch_candidate(grid) && root_implicit_rows_common;
        let fixed_root_implicit_rows =
            grid_values::root_html_has_supported_implicit_rows(&grid.auto_rows)
                && root_implicit_rows_common
                && grid.columns.iter().all(is_fixed_implicit_row_track)
                && grid.rows.iter().all(is_fixed_implicit_row_track);
        let supported_root_implicit_rows = fixed_root_implicit_rows
            || intrinsic_auto_row_capacity
            || fit_content_auto_row_capacity
            || auto_row_stretch_capacity;
        let implicit_row_capacity = supported_root_implicit_rows
            .then(|| {
                grid.columns
                    .len()
                    .checked_mul(spinon_layout::GRID_MAX_TRACKS)
            })
            .flatten()
            .unwrap_or(explicit_capacity);
        let supported_root_dense_placement = matches!(
            grid.auto_flow,
            ComputedCssGridAutoFlow::RowDense | ComputedCssGridAutoFlow::ColumnDense
        ) && grid.template_areas.is_none()
            && grid.columns_auto_repeat.is_none()
            && grid.rows_auto_repeat.is_none()
            && grid.columns.iter().all(is_fixed_implicit_row_track)
            && grid.rows.iter().all(is_fixed_implicit_row_track)
            && matches!(
                &grid.auto_rows,
                ComputedCssGridAutoRows::Auto | ComputedCssGridAutoRows::LengthPx(_)
            )
            && matches!(
                &grid.auto_columns,
                ComputedCssGridAutoColumns::Auto | ComputedCssGridAutoColumns::LengthPx(_)
            );
        let dense_placement_capacity = if supported_root_dense_placement {
            let maximum_rows = if matches!(
                &grid.auto_rows,
                ComputedCssGridAutoRows::LengthPx(value) if value.is_finite() && *value >= 0.0
            ) {
                spinon_layout::GRID_MAX_TRACKS
            } else {
                grid.rows.len()
            };
            let maximum_columns = if matches!(
                &grid.auto_columns,
                ComputedCssGridAutoColumns::LengthPx(value) if value.is_finite() && *value >= 0.0
            ) {
                spinon_layout::GRID_MAX_TRACKS
            } else {
                grid.columns.len()
            };
            maximum_rows
                .checked_mul(maximum_columns)
                .unwrap_or(explicit_capacity)
        } else {
            explicit_capacity
        };
        if item_count > implicit_row_capacity.max(dense_placement_capacity) {
            let property = root_html_grid_capacity_error_property(grid.auto_flow);
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node: element.node_id,
                property: if grid.columns_auto_repeat.is_some() {
                    "grid-template-columns"
                } else if grid.rows_auto_repeat.is_some() {
                    "grid-template-rows"
                } else {
                    property
                },
                value: if grid.columns_auto_repeat.is_some() || grid.rows_auto_repeat.is_some() {
                    "Root HTML Grid item 수가 expanded explicit cell capacity를 넘었습니다"
                        .to_owned()
                } else {
                    "Root HTML Grid item 수가 explicit 및 제한 implicit track 용량을 넘었습니다"
                        .to_owned()
                },
            });
        }
    }
    Ok(())
}

fn root_html_grid_capacity_error_property(auto_flow: ComputedCssGridAutoFlow) -> &'static str {
    match auto_flow {
        ComputedCssGridAutoFlow::ColumnDense => "grid-auto-columns",
        _ => "grid-auto-rows",
    }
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

fn validate_root_html_grid_box_inputs(
    element: &ComputedElementStyle,
    nodes: &RuntimeGridNodes,
    dense_route: &BTreeSet<NodeId>,
) -> Result<(), StyleLayoutError> {
    let node = element.node_id;
    let owner = nodes.grid_item_owners.get(&node);
    let is_grid_container = nodes.grid_containers.contains(&node);
    let is_grid_item = nodes.grid_items.contains(&node);
    let allow_grid_item_display_grid = owner.is_some_and(|id| dense_route.contains(id));
    let is_dense_placement_route_node = dense_route.contains(&node);
    let flex_cell = owner.is_some_and(|id| nodes.flex_baseline_grids.contains(id));
    let flex_baseline_grid = nodes.flex_baseline_grids.contains(&node) || flex_cell;
    let image_cell = flex_cell && !is_grid_container && nodes.html_image_grid_items.contains(&node);
    if is_dense_placement_route_node && (is_grid_container || is_grid_item) {
        validate_root_html_grid_visibility(node, required(element, "visibility")?)?;
    }
    if is_grid_item {
        let display = required(element, "display")?;
        if display != "block" && !(allow_grid_item_display_grid && display == "grid") {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property: "display",
                value: format!(
                    "Root HTML Grid item display {display:?} is outside this block-item slice"
                ),
            });
        }
    }
    let is_zero = |value: ComputedCssSpacingValue| matches!(value, ComputedCssSpacingValue::LengthPx(value) if value == 0.0);
    let allow_minmax_calc_minimum_margin_bottom = is_grid_container
        && element
            .grid_layout
            .as_ref()
            .is_some_and(grid_values::root_html_minmax_calc_minimum::candidate)
        && element.layout_spacing.margin.bottom == ComputedCssSpacingValue::LengthPx(8.0)
        && !element.layout_math_values.contains_key("margin-bottom");
    for (property, value) in [
        ("margin-top", element.layout_spacing.margin.top),
        ("margin-right", element.layout_spacing.margin.right),
        ("margin-bottom", element.layout_spacing.margin.bottom),
        ("margin-left", element.layout_spacing.margin.left),
        ("padding-top", element.layout_spacing.padding.top),
        ("padding-right", element.layout_spacing.padding.right),
        ("padding-bottom", element.layout_spacing.padding.bottom),
        ("padding-left", element.layout_spacing.padding.left),
    ] {
        let cell_spacing = ((flex_baseline_grid
            && !is_grid_container
            && matches!(property, "margin-top" | "margin-bottom"))
            || (image_cell && property.starts_with("padding-")))
            && matches!(value, ComputedCssSpacingValue::LengthPx(px) if px.is_finite() && px >= 0.);
        if (!is_zero(value)
            && !cell_spacing
            && !(property == "margin-bottom" && allow_minmax_calc_minimum_margin_bottom))
            || element.layout_math_values.contains_key(property)
        {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property,
                value: element
                    .properties
                    .get(property)
                    .cloned()
                    .unwrap_or_else(|| format!("{value:?}")),
            });
        }
    }
    let allow_percentage_fit_content_border = is_grid_container
        && element.grid_layout.as_ref().is_some_and(|grid| {
            grid.columns.iter().chain(&grid.rows).any(|track| {
                matches!(
                    track,
                    ComputedCssGridTrackSize::FitContent(
                        ComputedCssGridTrackLengthPercentage::Percentage(value)
                    ) if value.is_finite() && *value >= 0.0
                )
            })
        });
    let allow_three_fit_mixed_border = is_grid_container
        && element
            .grid_layout
            .as_ref()
            .is_some_and(root_html_fit_content_auto_rows_with_three_fit_mixed_row_span_tracks)
        && element.layout_dimensions.width == ComputedCssDimension::LengthPx(42.0)
        && element.layout_dimensions.height == ComputedCssDimension::LengthPx(222.0)
        && root_html_fit_content_auto_rows::one_pixel_red_border(element);
    let allow_fraction_minmax_border = is_grid_container
        && element
            .grid_layout
            .as_ref()
            .is_some_and(root_html_grid_tracks::has_fraction_maximum_minmax_track);
    for (property, value) in [
        ("border-top-width", element.layout_border.top),
        ("border-right-width", element.layout_border.right),
        ("border-bottom-width", element.layout_border.bottom),
        ("border-left-width", element.layout_border.left),
    ] {
        let fixed_fraction_minmax_border =
            allow_fraction_minmax_border && value.is_finite() && value >= 0.0;
        if !value.is_finite()
            || value < 0.0
            || (value != 0.0
                && !image_cell
                && !allow_percentage_fit_content_border
                && !allow_three_fit_mixed_border
                && !fixed_fraction_minmax_border)
        {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property,
                value: element
                    .properties
                    .get(property)
                    .cloned()
                    .unwrap_or_else(|| format!("{value}px")),
            });
        }
    }
    if is_grid_container {
        if let Some(grid) = element.grid_layout.as_ref() {
            root_html_grid_tracks::validate_fraction_axis_inputs(
                element,
                grid,
                flex_baseline_grid,
            )?;
            root_html_grid_tracks::validate_percentage_axis_inputs(
                element,
                grid,
                flex_baseline_grid,
            )?;
            if grid.columns_auto_repeat.is_some() || grid.rows_auto_repeat.is_some() {
                grid_values::root_html_auto_repeat::validate_container(element, grid)?;
            }
            if grid_values::root_html_has_supported_implicit_rows(&grid.auto_rows) {
                for (property, initial) in [
                    ("align-items", "normal"),
                    ("align-content", "normal"),
                    ("justify-content", "normal"),
                    ("justify-items", "normal"),
                ] {
                    if element
                        .properties
                        .get(property)
                        .is_some_and(|value| value != initial)
                    {
                        return Err(StyleLayoutError::UnsupportedComputedValue {
                            node,
                            property,
                            value: element.properties[property].clone(),
                        });
                    }
                }
            }
        }
        for (property, value, basis) in [
            (
                "row-gap",
                element.layout_spacing.row_gap,
                element.layout_dimensions.height,
            ),
            (
                "column-gap",
                element.layout_spacing.column_gap,
                element.layout_dimensions.width,
            ),
        ] {
            root_html_grid_gap::validate_root_html_gap(element, property, value, basis)?;
        }
        if let Some(grid) = element.grid_layout.as_ref() {
            root_html_grid_tracks::validate_percentage_track_ranges(
                element,
                grid,
                flex_baseline_grid,
            )?;
        }
    }
    if element.layout_position != ComputedCssPosition::Static {
        return Err(StyleLayoutError::UnsupportedComputedValue {
            node,
            property: "position",
            value: element
                .properties
                .get("position")
                .cloned()
                .unwrap_or_else(|| format!("{:?}", element.layout_position)),
        });
    }
    for (property, value) in [
        ("overflow-x", element.layout_overflow_x),
        ("overflow-y", element.layout_overflow_y),
    ] {
        if value != Some(ComputedCssOverflow::Visible) {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property,
                value: element
                    .properties
                    .get(property)
                    .cloned()
                    .unwrap_or_else(|| format!("{value:?}")),
            });
        }
    }
    let writing_mode = element
        .properties
        .get("writing-mode")
        .map(String::as_str)
        .unwrap_or("horizontal-tb");
    if writing_mode != "horizontal-tb" {
        return Err(StyleLayoutError::UnsupportedComputedValue {
            node,
            property: "writing-mode",
            value: writing_mode.to_owned(),
        });
    }
    let direction = element
        .properties
        .get("direction")
        .map(String::as_str)
        .unwrap_or("ltr");
    if direction != "ltr" {
        return Err(StyleLayoutError::UnsupportedComputedValue {
            node,
            property: "direction",
            value: direction.to_owned(),
        });
    }
    Ok(())
}

fn validate_root_html_grid_visibility(
    node: NodeId,
    visibility: &str,
) -> Result<(), StyleLayoutError> {
    if matches!(visibility, "visible" | "hidden") {
        return Ok(());
    }
    Err(StyleLayoutError::UnsupportedComputedValue {
        node,
        property: "visibility",
        value: "Root HTML Grid 제한 경로는 visible 또는 hidden만 지원합니다".to_owned(),
    })
}

fn runtime_grid_nodes(
    tree: &HostDocumentSnapshot,
    root: HostNodeHandle,
    snapshot: &ComputedStyleSnapshot,
    grids: &BTreeMap<NodeId, &ComputedCssGridLayout>,
) -> RuntimeGridNodes {
    let displays = snapshot
        .elements
        .iter()
        .filter_map(|element| {
            element
                .properties
                .get("display")
                .map(|display| (element.node_id, (display.as_str(), element)))
        })
        .collect::<BTreeMap<_, _>>();
    let mut nodes = RuntimeGridNodes::default();
    let mut pending = vec![(root, false, false)];
    while let Some((parent, ancestor_hidden, in_flex)) = pending.pop() {
        let current = displays.get(&parent.id());
        let display = current.map_or("block", |(display, _)| *display);
        let hidden = ancestor_hidden || display == "none";
        if hidden {
            nodes.hidden.insert(parent.id());
        } else if display == "grid" {
            if in_flex
                && let Some((_, element)) = current
                && let Some(grid) = grids.get(&parent.id())
                && root_html_grid_tracks::supports_flex_baselines(element, grid)
            {
                nodes.flex_baseline_grids.insert(parent.id());
            }
            nodes.grid_containers.insert(parent.id());
            nodes.grid_container_handles.insert(parent.id(), parent);
        }
        let Some(children) = tree.children(parent) else {
            continue;
        };
        for child in children {
            if !hidden
                && display == "flex"
                && snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
            {
                nodes.flex_items.insert(child.id());
            }
            let kind = tree.node(child).map(|n| n.kind());
            let image = matches!(kind, Some(HostNodeKind::Element(e))
                if e.local_name() == "img" && e.namespace() == HTML_NAMESPACE);
            if image && snapshot.profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
                nodes.html_images.insert(child.id());
            }
            let ignored_grid_whitespace_text = matches!(kind, Some(HostNodeKind::Text(text))
                if text.to_string_lossy().chars().all(|ch| matches!(ch, '\t' | '\n' | '\u{000c}' | '\r' | ' ')));
            if !hidden
                && display == "grid"
                && !ignored_grid_whitespace_text
                && displays
                    .get(&child.id())
                    .is_none_or(|(display, _)| *display != "none")
            {
                nodes.grid_items.insert(child.id());
                nodes.grid_item_owners.insert(child.id(), parent.id());
                if image {
                    nodes.html_image_grid_items.insert(child.id());
                }
            }
            pending.push((
                child,
                hidden,
                display == "flex" || (in_flex && display == "block"),
            ));
        }
    }
    nodes
}

fn is_grid_baseline(value: &str) -> bool {
    matches!(value, "baseline" | "first baseline" | "last baseline")
}

#[derive(Clone, Copy, Default)]
struct GridAlignmentChecks {
    grid_baseline: bool,
    flex_intrinsic_columns: bool,
    flex_function_rows: bool,
    cell_baseline: bool,
    image_stretch: bool,
    is_grid_container: bool,
    is_grid_item: bool,
    is_replaced_grid_item: bool,
    allow_root_html_grid_alignment: bool,
    flex_container: bool,
    flex_item: bool,
    allow_root_html_grid_item_self_alignment: bool,
    allow_root_html_intrinsic_content_alignment: bool,
    allow_root_html_fit_content_calc_alignment: bool,
    allow_root_html_minmax_calc_minimum_alignment: bool,
    allow_root_html_auto_row_stretch_alignment: bool,
    allow_root_html_fit_content_min_content_auto_stretch_alignment: bool,
    allow_c11_4_overflow_auto_minimum_fixture: bool,
    allow_c11_4_grid_text_baseline_fixture: bool,
}

impl GridAlignmentChecks {
    fn allows_intrinsic_alignment(self, property: &str, value: &str) -> bool {
        (self.allow_root_html_intrinsic_content_alignment
            && matches!(property, "align-content" | "justify-content")
            && value == "start")
            || ((self.flex_intrinsic_columns && property == "justify-content"
                || (self.flex_function_rows && property == "align-content"))
                && root_html_grid_alignment::supports_alignment_value(property, value))
    }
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
            && !(checks.is_grid_container
                && property == "align-items"
                && (value == "start" || checks.grid_baseline))
            && !(checks.is_grid_item
                && property == "align-self"
                && (checks.cell_baseline || checks.image_stretch))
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
            && !(checks.is_grid_container
                && checks.allow_root_html_grid_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_grid_alignment::supports_alignment_value(property, value))
            && !(checks.is_grid_container
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && checks.allows_intrinsic_alignment(property, value))
            && !(checks.is_grid_container
                && checks.allow_root_html_fit_content_calc_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && matches!(property, "align-content" | "justify-content")
                && value == "start")
            && !(checks.is_grid_container
                && checks.allow_root_html_minmax_calc_minimum_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && property == "align-items"
                && value == "stretch")
            && !(checks.is_grid_container
                && checks.allow_root_html_auto_row_stretch_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && property == "align-content"
                && root_html_auto_row_content_alignment_is_supported(Some(value)))
            && !(checks.is_grid_container
                && checks.allow_root_html_fit_content_min_content_auto_stretch_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && property == "align-content"
                && value == "stretch")
            && !(checks.is_grid_item
                && checks.allow_root_html_grid_alignment
                && profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
                && root_html_grid_alignment::supports_alignment_value(property, value))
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

fn reject_root_html_grid_alignment_scope(
    element: &ComputedElementStyle,
    checks: GridAlignmentChecks,
) -> Result<(), StyleLayoutError> {
    if !checks.allow_root_html_grid_alignment {
        for property in [
            "align-content",
            "justify-content",
            "align-items",
            "justify-items",
        ] {
            if let Some(value) = element.properties.get(property)
                && value != "normal"
                && !(checks.flex_container && property != "justify-items")
                && !(checks.grid_baseline && property == "align-items")
                && !checks.allows_intrinsic_alignment(property, value)
                && !(checks.allow_root_html_fit_content_calc_alignment
                    && matches!(property, "align-content" | "justify-content")
                    && value == "start")
                && !(checks.allow_root_html_minmax_calc_minimum_alignment
                    && property == "align-items"
                    && value == "stretch")
                && !(checks.allow_root_html_auto_row_stretch_alignment
                    && property == "align-content"
                    && root_html_auto_row_content_alignment_is_supported(Some(value)))
                && !(checks.allow_root_html_fit_content_min_content_auto_stretch_alignment
                    && property == "align-content"
                    && value == "stretch")
            {
                return Err(StyleLayoutError::UnsupportedComputedValue {
                    node: element.node_id,
                    property,
                    value: value.clone(),
                });
            }
        }
    }
    if !checks.allow_root_html_grid_item_self_alignment {
        for property in ["align-self", "justify-self"] {
            if let Some(value) = element.properties.get(property)
                && value != "auto"
                && !((checks.flex_item || checks.cell_baseline || checks.image_stretch)
                    && property == "align-self")
            {
                return Err(StyleLayoutError::UnsupportedComputedValue {
                    node: element.node_id,
                    property,
                    value: value.clone(),
                });
            }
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

#[cfg(test)]
mod root_html_grid_gap_tests {
    use super::root_html_grid_gap::resolved_root_html_gap;
    use spinon_style::{ComputedCssDimension, ComputedCssSpacingValue};

    #[test]
    fn root_html_grid_gap_admits_normal_px_and_resolvable_percentages() {
        for accepted in [
            ComputedCssSpacingValue::Normal,
            ComputedCssSpacingValue::LengthPx(0.0),
            ComputedCssSpacingValue::LengthPx(5.0),
            ComputedCssSpacingValue::Percentage(0.0),
            ComputedCssSpacingValue::Percentage(0.1),
            ComputedCssSpacingValue::Percentage(1.2),
        ] {
            assert!(
                resolved_root_html_gap(accepted, ComputedCssDimension::LengthPx(200.0),).is_some(),
                "should admit {accepted:?}"
            );
        }

        for rejected in [
            ComputedCssSpacingValue::LengthPx(-0.5),
            ComputedCssSpacingValue::LengthPx(f32::NAN),
            ComputedCssSpacingValue::LengthPx(f32::INFINITY),
            ComputedCssSpacingValue::Percentage(-0.1),
            ComputedCssSpacingValue::Percentage(f32::NAN),
            ComputedCssSpacingValue::Percentage(f32::INFINITY),
            ComputedCssSpacingValue::Auto,
            ComputedCssSpacingValue::Unsupported,
        ] {
            assert!(
                resolved_root_html_gap(rejected, ComputedCssDimension::LengthPx(200.0),).is_none(),
                "should reject {rejected:?}"
            );
        }
    }

    #[test]
    fn root_html_grid_percentage_gap_requires_definite_finite_axis_basis() {
        for basis in [
            ComputedCssDimension::Auto,
            ComputedCssDimension::LengthPx(-1.0),
            ComputedCssDimension::LengthPx(f32::NAN),
            ComputedCssDimension::LengthPx(f32::INFINITY),
        ] {
            assert!(
                resolved_root_html_gap(ComputedCssSpacingValue::Percentage(0.1), basis,).is_none(),
                "should reject basis {basis:?}"
            );
        }
        assert!(
            resolved_root_html_gap(
                ComputedCssSpacingValue::Percentage(f32::MAX),
                ComputedCssDimension::LengthPx(2.0),
            )
            .is_none()
        );
        assert_eq!(
            resolved_root_html_gap(
                ComputedCssSpacingValue::Percentage(0.75),
                ComputedCssDimension::LengthPx(0.0),
            ),
            Some(0.0)
        );
    }
}

#[cfg(test)]
mod root_html_grid_capacity_tests {
    use super::{root_html_grid_capacity_error_property, validate_root_html_grid_visibility};
    use spinon_core::NodeId;
    use spinon_style::ComputedCssGridAutoFlow;

    #[test]
    fn root_html_dense_capacity_rejection_names_the_auto_track_on_the_primary_axis() {
        assert_eq!(
            root_html_grid_capacity_error_property(ComputedCssGridAutoFlow::RowDense),
            "grid-auto-rows"
        );
        assert_eq!(
            root_html_grid_capacity_error_property(ComputedCssGridAutoFlow::ColumnDense),
            "grid-auto-columns"
        );
    }

    #[test]
    fn root_html_grid_keeps_hidden_layout_participation_but_rejects_collapse() {
        let node = NodeId::new(11_248).unwrap();
        assert!(validate_root_html_grid_visibility(node, "visible").is_ok());
        assert!(validate_root_html_grid_visibility(node, "hidden").is_ok());
        assert!(matches!(
            validate_root_html_grid_visibility(node, "collapse"),
            Err(crate::StyleLayoutError::UnsupportedComputedValue {
                node: actual,
                property: "visibility",
                ..
            }) if actual == node
        ));
    }
}

#[cfg(test)]
mod root_html_dense_route_tests {
    use super::{
        RuntimeGridNodes, root_html_dense_grid_nodes, root_html_dense_placement_route_nodes,
    };
    use spinon_core::NodeId;
    use spinon_style::{
        ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRows,
        ComputedCssGridLayout,
    };
    use std::collections::{BTreeMap, BTreeSet};

    fn grid(auto_flow: ComputedCssGridAutoFlow) -> ComputedCssGridLayout {
        ComputedCssGridLayout {
            columns: Vec::new(),
            rows: Vec::new(),
            columns_fixed_repeat_group_count: 0,
            rows_fixed_repeat_group_count: 0,
            columns_auto_repeat: None,
            rows_auto_repeat: None,
            columns_line_names: Vec::new(),
            rows_line_names: Vec::new(),
            template_areas: None,
            auto_flow,
            auto_rows: ComputedCssGridAutoRows::Auto,
            auto_columns: ComputedCssGridAutoColumns::Auto,
        }
    }

    #[test]
    fn dense_grid_owners_stay_distinct_from_sparse_ancestor_route_nodes() {
        let dense_node = NodeId::new(11_249).unwrap();
        let sparse_ancestor = NodeId::new(11_250).unwrap();
        let unrelated_dense = NodeId::new(11_251).unwrap();
        let dense_grid = grid(ComputedCssGridAutoFlow::RowDense);
        let sparse_grid = grid(ComputedCssGridAutoFlow::Row);
        let unrelated_grid = grid(ComputedCssGridAutoFlow::ColumnDense);
        let styles = BTreeMap::from([
            (dense_node, &dense_grid),
            (sparse_ancestor, &sparse_grid),
            (unrelated_dense, &unrelated_grid),
        ]);
        let runtime_nodes = RuntimeGridNodes {
            grid_containers: BTreeSet::from([dense_node, sparse_ancestor]),
            grid_item_owners: BTreeMap::from([(dense_node, sparse_ancestor)]),
            ..RuntimeGridNodes::default()
        };

        let dense_nodes = root_html_dense_grid_nodes(&styles, Some(&runtime_nodes));
        assert_eq!(dense_nodes, BTreeSet::from([dense_node]));
        assert_eq!(
            root_html_dense_placement_route_nodes(&dense_nodes, Some(&runtime_nodes)),
            BTreeSet::from([dense_node, sparse_ancestor])
        );
    }
}
