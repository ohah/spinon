//! Alignment of tracks and final positioning of items
use super::types::{
    image_stretch_axes, keep_stretched_axes, maybe_apply_aspect_ratio_to_constraint_size,
    maybe_apply_aspect_ratio_with_box_sizing, GridTrack,
};
use crate::compute::common::alignment::{
    apply_alignment_fallback, compute_alignment_offset, resolve_self_alignment_safety,
};
use crate::geometry::{InBothAbsAxis, Line, Point, Rect, Size};
use crate::style::{
    AlignContent, AlignContentKeyword, AlignItems, AlignItemsKeyword, AlignSelf, AvailableSpace,
    CoreStyle, Dimension, GridItemStyle, Overflow, Position,
};
use crate::tree::{Layout, LayoutPartialTreeExt, NodeId, OofCandidates, SizingMode};
use crate::util::sys::f32_max;
use crate::util::{MaybeMath, MaybeResolve, ResolveOrZero};

use crate::compute::common::preferred_ratio::{RatioBox, RatioGridItem, StretchKind};
#[cfg(feature = "content_size")]
use crate::compute::common::scrollable_overflow::compute_scrollable_overflow_contribution;
use crate::compute::common::sizing_keyword::{resolve_sizing_keyword, SizingKeywordResolution};
use crate::{AbsoluteAxis, BoxSizing, Direction, LayoutGridContainer};

/// Grid 트랙 사이에 추가되는 분산 간격만 CSS 픽셀의 1/64 단위로 맞춥니다.
#[inline]
pub(super) fn grid_alignment_offset(offset: f32, keyword: AlignContentKeyword) -> f32 {
    use AlignContentKeyword::{SpaceAround, SpaceBetween, SpaceEvenly};
    if matches!(keyword, SpaceAround | SpaceBetween | SpaceEvenly) {
        floor_grid_length(offset)
    } else {
        offset
    }
}

/// 같은 길이가 여러 열에 누적되기 전에 CSS 픽셀의 1/64 단위로 내립니다.
#[inline]
pub(super) fn floor_grid_length(value: f32) -> f32 {
    // 2의 17제곱부터 f32 자체의 간격이 1/64px 이상입니다. 무한대 상한도 보존합니다.
    if value > 0.0 && value < 131_072.0 {
        (value * 64.0) as u32 as f32 / 64.0
    } else {
        value
    }
}

/// 내재 크기 측정과 최종 배치에서 같은 정밀도로 Grid 영역의 백분율을 구한다.
pub(super) fn replaced_percentages(
    size: Size<crate::Dimension>,
    resolved: Size<Option<f32>>,
    replaced: bool,
) -> Size<Option<f32>> {
    if !replaced {
        return resolved;
    }
    size.zip_map(resolved, |axis, value| {
        if axis.0.uses_percentage() {
            value.map(floor_grid_length)
        } else {
            value
        }
    })
}

/// Align the grid tracks within the grid according to the align-content (rows) or
/// justify-content (columns) property. This only does anything if the size of the
/// grid is not equal to the size of the grid container in the axis being aligned.
pub(super) fn align_tracks(
    grid_container_content_box_size: f32,
    padding: Line<f32>,
    border: Line<f32>,
    tracks: &mut [GridTrack],
    track_alignment_style: AlignContent,
    axis_is_reversed: bool,
) {
    let used_size = GridTrack::total_base_size(tracks);
    let free_space = grid_container_content_box_size - used_size;
    let origin = padding.start + border.start;

    // Count the number of non-collapsed tracks (not counting gutters)
    let num_tracks = tracks
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|track| !track.is_collapsed)
        .count();

    // Grid layout treats gaps as full tracks rather than applying them at alignment so we
    // simply pass zero here. Grid layout is never reversed.
    let gap = 0.0;
    let layout_is_reversed = false;
    let track_alignment = apply_alignment_fallback(free_space, num_tracks, track_alignment_style);
    let track_alignment = if axis_is_reversed {
        track_alignment.reversed()
    } else {
        track_alignment
    };

    // If every track is collapsed then no track receives the alignment offset below, but the
    // grid's lines should still be aligned within the container (e.g. at the inline-start edge
    // for RTL), so apply the offset to the origin instead.
    let empty_grid_offset = if num_tracks == 0 {
        compute_alignment_offset(
            free_space,
            num_tracks,
            gap,
            track_alignment,
            layout_is_reversed,
            true,
        )
    } else {
        0.0
    };

    // Compute offsets. Tracks are stored in logical order; when the axis is reversed (RTL)
    // physical offsets are assigned right-to-left by iterating the tracks in reverse.
    let mut total_offset = f64::from(origin) + f64::from(empty_grid_offset);
    let mut seen_non_collapsed_track = false;
    let mut position_track = |i: usize, track: &mut GridTrack| {
        // Odd tracks are gutters (but slices are zero-indexed, so odd tracks have even indices)
        let is_gutter = i % 2 == 0;
        let is_non_collapsed_track = !is_gutter && !track.is_collapsed;

        // Alignment offsets should be applied only to non-collapsed tracks.
        let is_first = is_non_collapsed_track && !seen_non_collapsed_track;

        let offset = if is_non_collapsed_track {
            compute_alignment_offset(
                free_space,
                num_tracks,
                gap,
                track_alignment,
                layout_is_reversed,
                is_first,
            )
        } else {
            0.0
        };

        total_offset += f64::from(grid_alignment_offset(offset, track_alignment));
        track.offset = total_offset as f32;
        total_offset += f64::from(track.base_size);
        if is_non_collapsed_track {
            seen_non_collapsed_track = true;
        }
    };
    if axis_is_reversed {
        tracks
            .iter_mut()
            .rev()
            .enumerate()
            .for_each(|(i, track)| position_track(i, track));
    } else {
        tracks
            .iter_mut()
            .enumerate()
            .for_each(|(i, track)| position_track(i, track));
    }
}

/// Align and size a grid item into it's final position
#[allow(clippy::too_many_arguments)]
pub(super) fn align_and_position_item(
    tree: &mut impl LayoutGridContainer,
    node: NodeId,
    order: u32,
    grid_area: Rect<f32>,
    // Percentage basis for the item's styles. Grid passes the grid area size; grid lanes (css-grid-3) items
    // have the container's content box as their containing block in the stacking axis.
    containing_block_size: Size<f32>,
    container_alignment_styles: InBothAbsAxis<AlignItems>,
    baseline_shim: f32,
    direction: Direction,
    // 내용에 맞춘 너비를 잴 때 쓰는 영역의 높이. 행의 높이를 모르고 잰 너비를 그대로 쓰면 `None`이다.
    keyword_width_row_height: Option<f32>,
    // 너비가 `auto`이고 영역에 맞춰 늘어나지 않아 `fit-content`처럼 정하는 항목이다.
    shrinks_to_fit_width: bool,
    container_border_box_width: f32,
    container_border: Rect<f32>,
    #[cfg(feature = "content_size")] container_is_scroll_container: bool,
    bubbled_candidates: &mut OofCandidates,
) -> (Rect<f32>, f32, f32) {
    let grid_area_size = Size {
        width: grid_area.right - grid_area.left,
        height: grid_area.bottom - grid_area.top,
    };

    let style = tree.get_grid_child_style(node);

    let overflow = style.overflow();
    #[cfg(feature = "content_size")]
    let contain = style.contain();
    let scrollbar_width = style.scrollbar_width();
    let aspect_ratio = style.aspect_ratio();
    let is_replaced = style.is_replaced();
    // Fall back to the container's justify-items/align-items if unset (`None`), and then resolve
    // writing-mode-relative self-start/self-end keywords against the item's own direction.
    // The horizontal axis is the inline axis (Taffy only supports horizontal-tb); the vertical
    // (block) axis resolves them to plain start/end.
    let item_direction = style.direction();
    let justify_self = style
        .justify_self()
        .unwrap_or(container_alignment_styles.horizontal)
        .resolve_self_relative(item_direction, direction, true);
    let align_self = style
        .align_self()
        .unwrap_or(container_alignment_styles.vertical)
        .resolve_self_relative(item_direction, direction, false);

    let position = style.position();
    let inset_horizontal = style.inset().horizontal_components().map(|size| {
        size.resolve_to_option(containing_block_size.width, |val, basis| {
            tree.calc(val, basis)
        })
    });
    let inset_vertical = style.inset().vertical_components().map(|size| {
        size.resolve_to_option(containing_block_size.height, |val, basis| {
            tree.calc(val, basis)
        })
    });
    let padding = style.padding().map(|p| {
        p.resolve_or_zero(Some(containing_block_size.width), |val, basis| {
            tree.calc(val, basis)
        })
    });
    let border = style.border().map(|p| {
        p.resolve_or_zero(Some(containing_block_size.width), |val, basis| {
            tree.calc(val, basis)
        })
    });
    let padding_border_size = (padding + border).sum_axes();

    let preferred_ratio = RatioBox::new(&style, padding_border_size);
    let box_sizing = style.box_sizing();
    let box_sizing_adjustment = if box_sizing == BoxSizing::ContentBox {
        padding_border_size
    } else {
        Size::ZERO
    };

    let size_style = style.size();
    let preferred_size =
        size_style.maybe_resolve(containing_block_size, |val, basis| tree.calc(val, basis));
    let preferred_size = replaced_percentages(size_style, preferred_size, is_replaced);
    let item_margin = style.margin();
    let stretched = image_stretch_axes(
        is_replaced && !position.is_out_of_flow(),
        size_style,
        Size {
            width: item_margin.left.is_auto() || item_margin.right.is_auto(),
            height: item_margin.top.is_auto() || item_margin.bottom.is_auto(),
        },
        Size {
            width: justify_self,
            height: align_self,
        },
    );
    let inherent_size = keep_stretched_axes(
        preferred_size.maybe_apply_aspect_ratio(aspect_ratio),
        preferred_size,
        stretched,
    )
    .maybe_add(box_sizing_adjustment);
    let minimum_size = style
        .min_size()
        .maybe_resolve(containing_block_size, |val, basis| tree.calc(val, basis))
        .maybe_add(box_sizing_adjustment);
    // Replaced elements use the transferred suggestions during Grid sizing. For a non-replaced
    // item, an opposite-axis constraint must not clamp an axis that alignment has already made
    // definite; the child layout applies its direct min/max constraints after the ratio resolves.
    let min_size = if is_replaced {
        maybe_apply_aspect_ratio_to_constraint_size(minimum_size, preferred_size, aspect_ratio)
    } else {
        minimum_size
    }
    .or(padding_border_size.map(Some))
    .maybe_max(padding_border_size);
    let maximum_size = style
        .max_size()
        .maybe_resolve(containing_block_size, |val, basis| tree.calc(val, basis));
    let max_size = if is_replaced {
        maybe_apply_aspect_ratio_to_constraint_size(maximum_size, preferred_size, aspect_ratio)
    } else {
        maximum_size
    }
    .maybe_add(box_sizing_adjustment);

    // Resolve `normal` alignment (the default if alignment is set on neither the parent or the node itself)
    // Note: if the child has a preferred aspect ratio but neither width or height are set, then the width is stretched
    // and the then height is calculated from the width according the aspect ratio
    // Replaced elements are not stretched: they are sized as for `start`.
    // See: https://www.w3.org/TR/css-grid-1/#grid-item-sizing
    let alignment_styles = InBothAbsAxis {
        horizontal: match justify_self.keyword {
            AlignItemsKeyword::Normal => {
                if inherent_size.width.is_some()
                    || size_style.width.is_sizing_keyword()
                    || is_replaced
                {
                    AlignSelf::START
                } else {
                    AlignSelf::STRETCH
                }
            }
            _ => justify_self,
        },
        vertical: match align_self.keyword {
            AlignItemsKeyword::Normal => {
                if inherent_size.height.is_some()
                    || size_style.height.is_sizing_keyword()
                    || aspect_ratio.is_some()
                    || preferred_ratio.is_some()
                    || is_replaced
                {
                    AlignSelf::START
                } else {
                    AlignSelf::STRETCH
                }
            }
            _ => align_self,
        },
    };

    // Note: This is not a bug. It is part of the CSS spec that both horizontal and vertical margins
    // resolve against the WIDTH of the grid area.
    let margin = style.margin().map(|margin| {
        margin.resolve_to_option(containing_block_size.width, |val, basis| {
            tree.calc(val, basis)
        })
    });

    drop(style);

    let grid_area_minus_item_margins_size = Size {
        width: grid_area_size
            .width
            .maybe_sub(margin.left)
            .maybe_sub(margin.right)
            .max(0.0),
        height: (grid_area_size
            .height
            .maybe_sub(margin.top)
            .maybe_sub(margin.bottom)
            - baseline_shim)
            .max(0.0),
    };

    // A size that is a sizing keyword (min-content, max-content, fit-content,
    // fit-content(...), stretch) either resolves to an exact size or is resolved
    // by measuring the item under the corresponding available space constraint
    let width_style = if shrinks_to_fit_width {
        Dimension::fit_content()
    } else {
        size_style.width
    };
    let keyword_width = inherent_size.width.is_none().then(|| {
        resolve_sizing_keyword(
            width_style,
            Some(grid_area_minus_item_margins_size.width),
            Some(containing_block_size.width),
            |val, basis| tree.calc(val, basis),
        )
    });
    let keyword_height = inherent_size.height.is_none().then(|| {
        resolve_sizing_keyword(
            size_style.height,
            Some(grid_area_minus_item_margins_size.height),
            Some(containing_block_size.height),
            |val, basis| tree.calc(val, basis),
        )
    });

    // If both axes need to be measured then resolve them with a single measure call
    let keyword_measured_size: Size<Option<f32>> = match (&keyword_width, &keyword_height) {
        (
            Some(Some(SizingKeywordResolution::Measure(available_width))),
            Some(Some(SizingKeywordResolution::Measure(available_height))),
        ) if !position.is_out_of_flow() => tree
            .measure_child_size_both(
                node,
                Size::NONE,
                containing_block_size.map(Option::Some),
                Size {
                    width: *available_width,
                    height: *available_height,
                },
                SizingMode::InherentSize,
                Line::FALSE,
            )
            .map(Option::Some),
        _ => Size::NONE,
    };

    // 비율이 있는 일반 상자는 정렬 방식과 정해진 축에 따라 두 축을 함께 구한다.
    let ratio_size = preferred_ratio
        .filter(|_| !position.is_out_of_flow())
        .map(|ratio| {
            RatioGridItem {
                ratio,
                size: inherent_size,
                min: minimum_size,
                max: max_size,
                area: grid_area_minus_item_margins_size.map(Some),
                stretch: Size {
                    width: StretchKind::new(
                        justify_self.keyword,
                        size_style.width,
                        margin.left.is_none() || margin.right.is_none(),
                    ),
                    height: StretchKind::new(
                        align_self.keyword,
                        size_style.height,
                        margin.top.is_none() || margin.bottom.is_none(),
                    ),
                },
            }
            .known_dimensions(false)
        })
        // 두 축을 모두 모르면 크기 키워드에 맞춰 항목을 잰다.
        .filter(|size| *size != Size::NONE);
    // 높이를 지정했거나 `align-self: stretch`로 늘였으면 너비를 비율로 구하되 내용보다 좁히지 않는다.
    let ratio_size = ratio_size.map(|size| {
        let measures_width = size.width.is_none() && size.height.is_some();
        let measured_width = measures_width.then(|| {
            tree.measure_child_size(
                node,
                size,
                containing_block_size.map(Option::Some),
                Size {
                    width: AvailableSpace::MaxContent,
                    height: AvailableSpace::Definite(grid_area_minus_item_margins_size.height),
                },
                SizingMode::InherentSize,
                AbsoluteAxis::Horizontal,
                Line::FALSE,
            )
        });
        Size {
            width: size.width.or(measured_width),
            height: size.height,
        }
    });

    // If node is absolutely positioned and width is not set explicitly, then deduce it
    // from left, right and container_content_box if both are set.
    let width = inherent_size.width.or_else(|| {
        // Apply width derived from both the left and right properties of an absolutely
        // positioned element being set
        if position.is_out_of_flow() {
            if let (Some(left), Some(right)) = (inset_horizontal.start, inset_horizontal.end) {
                return Some(f32_max(
                    grid_area_minus_item_margins_size.width - left - right,
                    0.0,
                ));
            }
        }

        if let Some(Some(resolution)) = keyword_width {
            // 늘인 높이는 정해진 높이이므로 비율이 있는 자식의 너비가 달라질 수 있다.
            let stretched_height = keyword_width_row_height
                .filter(|_| {
                    margin.top.is_some()
                        && margin.bottom.is_some()
                        && size_style.height.is_auto()
                        && alignment_styles.vertical == AlignSelf::STRETCH
                        && !position.is_out_of_flow()
                })
                .maybe_sub(margin.top)
                .maybe_sub(margin.bottom)
                .map(|height| (height - baseline_shim).max(0.0))
                .maybe_clamp(min_size.height, max_size.height);
            return Some(match resolution {
                SizingKeywordResolution::Exact(width) => width,
                SizingKeywordResolution::Measure(available_width) => {
                    keyword_measured_size.width.unwrap_or_else(|| {
                        tree.measure_child_size(
                            node,
                            Size {
                                width: None,
                                height: inherent_size
                                    .height
                                    .maybe_clamp(min_size.height, max_size.height)
                                    .or(stretched_height),
                            },
                            containing_block_size.map(Option::Some),
                            Size {
                                width: available_width,
                                height: AvailableSpace::Definite(
                                    grid_area_minus_item_margins_size.height,
                                ),
                            },
                            SizingMode::InherentSize,
                            AbsoluteAxis::Horizontal,
                            Line::FALSE,
                        )
                    })
                }
            });
        }

        // Apply width based on stretch alignment if:
        //  - Alignment style is "stretch"
        //  - The node is not absolutely positioned
        //  - The node does not have auto margins in this axis.
        if margin.left.is_some()
            && margin.right.is_some()
            && alignment_styles.horizontal == AlignSelf::STRETCH
            && !position.is_out_of_flow()
        {
            return Some(grid_area_minus_item_margins_size.width);
        }

        None
    });

    // Reapply aspect ratio after stretch and absolute position width adjustments
    let size = Size {
        width,
        height: inherent_size.height,
    };
    let Size { width, height } = keep_stretched_axes(
        maybe_apply_aspect_ratio_with_box_sizing(
            size,
            aspect_ratio,
            box_sizing,
            padding_border_size,
        ),
        size,
        stretched,
    );

    let height = height.or_else(|| {
        if position.is_out_of_flow() {
            if let (Some(top), Some(bottom)) = (inset_vertical.start, inset_vertical.end) {
                return Some(f32_max(
                    grid_area_minus_item_margins_size.height - top - bottom,
                    0.0,
                ));
            }
        }

        if let Some(Some(resolution)) = keyword_height {
            return Some(match resolution {
                SizingKeywordResolution::Exact(height) => height,
                SizingKeywordResolution::Measure(available_height) => {
                    keyword_measured_size.height.unwrap_or_else(|| {
                        tree.measure_child_size(
                            node,
                            Size {
                                width,
                                height: None,
                            },
                            containing_block_size.map(Option::Some),
                            Size {
                                width: width.map(AvailableSpace::Definite).unwrap_or(
                                    AvailableSpace::Definite(
                                        grid_area_minus_item_margins_size.width,
                                    ),
                                ),
                                height: available_height,
                            },
                            SizingMode::InherentSize,
                            AbsoluteAxis::Vertical,
                            Line::FALSE,
                        )
                    })
                }
            });
        }

        // Apply height based on stretch alignment if:
        //  - Alignment style is "stretch"
        //  - The node is not absolutely positioned
        //  - The node does not have auto margins in this axis.
        if margin.top.is_some()
            && margin.bottom.is_some()
            && alignment_styles.vertical == AlignSelf::STRETCH
            && !position.is_out_of_flow()
        {
            return Some(grid_area_minus_item_margins_size.height);
        }

        None
    });
    // Reapply aspect ratio after stretch and absolute position height adjustments
    let Size { width, height } = maybe_apply_aspect_ratio_with_box_sizing(
        Size { width, height },
        aspect_ratio,
        box_sizing,
        padding_border_size,
    );

    // Clamp size by min and max width/height
    let Size { width, height } =
        ratio_size.unwrap_or(Size { width, height }.maybe_clamp(min_size, max_size));

    // Layout node
    let size = if position.is_out_of_flow() && (width.is_none() || height.is_none()) {
        tree.measure_child_size_both(
            node,
            Size { width, height },
            containing_block_size.map(Option::Some),
            grid_area_minus_item_margins_size.map(AvailableSpace::Definite),
            SizingMode::InherentSize,
            Line::FALSE,
        )
        .map(Some)
    } else {
        Size { width, height }
    };

    let mut layout_output = tree.perform_child_layout(
        node,
        size,
        containing_block_size.map(Option::Some),
        grid_area_minus_item_margins_size.map(AvailableSpace::Definite),
        SizingMode::InherentSize,
        Line::FALSE,
    );

    // Resolve final size
    let Size { width, height } = size
        .unwrap_or(layout_output.size)
        .maybe_clamp(min_size, max_size);

    let (x, x_margin) = align_item_within_area(
        Line {
            start: grid_area.left,
            end: grid_area.right,
        },
        alignment_styles.horizontal,
        width,
        position,
        inset_horizontal,
        margin.horizontal_components(),
        0.0,
        direction,
    );
    let (y, y_margin) = align_item_within_area(
        Line {
            start: grid_area.top,
            end: grid_area.bottom,
        },
        alignment_styles.vertical,
        height,
        position,
        inset_vertical,
        margin.vertical_components(),
        baseline_shim,
        Direction::Ltr,
    );

    let scrollbar_size = Size {
        width: if overflow.y == Overflow::Scroll {
            scrollbar_width
        } else {
            0.0
        },
        height: if overflow.x == Overflow::Scroll {
            scrollbar_width
        } else {
            0.0
        },
    };

    let resolved_margin = Rect {
        left: x_margin.start,
        right: x_margin.end,
        top: y_margin.start,
        bottom: y_margin.end,
    };

    // Bubble out-of-flow candidates from the item's subtree, translating anchors from
    // item-relative to container-relative coordinates
    let mut item_candidates = layout_output.oof_candidates.take();
    if !item_candidates.is_empty() {
        item_candidates.translate(Point { x, y });
        bubbled_candidates.append(&mut item_candidates);
    }

    tree.set_unrounded_layout(
        node,
        &Layout {
            order,
            location: Point { x, y },
            size: Size { width, height },
            #[cfg(feature = "content_size")]
            scrollable_overflow_rect: layout_output.scrollable_overflow_rect,
            scrollbar_size,
            padding,
            border,
            margin: resolved_margin,
        },
    );

    #[cfg(feature = "content_size")]
    let contribution = {
        // Contributions to the container's scrollable overflow rect are measured from the
        // container's padding-box origin (mirrored for RTL), matching the scrollable overflow region.
        let contribution_location = if direction.is_rtl() {
            Point {
                x: container_border_box_width - (x + width) - container_border.right,
                y: y - container_border.top,
            }
        } else {
            Point {
                x: x - container_border.left,
                y: y - container_border.top,
            }
        };
        compute_scrollable_overflow_contribution(
            contribution_location,
            Size { width, height },
            layout_output.scrollable_overflow_rect,
            overflow,
            contain,
            container_is_scroll_container,
        )
    };
    #[cfg(not(feature = "content_size"))]
    let contribution = Rect::ZERO;

    (contribution, y, height)
}

/// Align and size a grid item along a single axis
#[allow(clippy::too_many_arguments)]
pub(super) fn align_item_within_area(
    grid_area: Line<f32>,
    alignment_style: AlignSelf,
    resolved_size: f32,
    position: Position,
    inset: Line<Option<f32>>,
    margin: Line<Option<f32>>,
    baseline_shim: f32,
    direction: Direction,
) -> (f32, Line<f32>) {
    // Calculate grid area dimension in the axis
    let shim_at_end = alignment_style.keyword == AlignItemsKeyword::LastBaseline;
    let non_auto_margin = Line {
        start: margin.start.unwrap_or(0.0) + if shim_at_end { 0.0 } else { baseline_shim },
        end: margin.end.unwrap_or(0.0) + if shim_at_end { baseline_shim } else { 0.0 },
    };
    let grid_area_size = f32_max(grid_area.end - grid_area.start, 0.0);
    let free_space = f32_max(grid_area_size - resolved_size - non_auto_margin.sum(), 0.0);

    // Expand auto margins to fill available space
    let auto_margin_count = margin.start.is_none() as u8 + margin.end.is_none() as u8;
    let auto_margin_size = if auto_margin_count > 0 {
        free_space / auto_margin_count as f32
    } else {
        0.0
    };
    let resolved_margin = Line {
        start: margin.start.unwrap_or(auto_margin_size)
            + if shim_at_end { 0.0 } else { baseline_shim },
        end: margin.end.unwrap_or(auto_margin_size) + if shim_at_end { baseline_shim } else { 0.0 },
    };

    let overflows = resolved_size + non_auto_margin.sum() > grid_area_size;
    // 자동 여백이 있으면 자기 정렬은 적용되지 않는다. 항목이 영역보다 크면 자동 여백이 0이 되므로
    // 시작 위치에 둔다. 절대 위치 상자의 정적 위치는 기존 정렬을 그대로 쓴다.
    let alignment_keyword = if auto_margin_count > 0 && !position.is_out_of_flow() {
        AlignItemsKeyword::Start
    } else {
        resolve_self_alignment_safety(alignment_style, overflows)
    };

    // Compute offset in the axis
    let alignment_based_offset = match alignment_keyword {
        // TODO: Add support for baseline alignment. For now we treat it as "start".
        AlignItemsKeyword::Start
        | AlignItemsKeyword::FlexStart
        | AlignItemsKeyword::Baseline
        | AlignItemsKeyword::Stretch => {
            if direction.is_rtl() {
                grid_area_size - resolved_size - resolved_margin.end
            } else {
                resolved_margin.start
            }
        }
        AlignItemsKeyword::End | AlignItemsKeyword::FlexEnd | AlignItemsKeyword::LastBaseline => {
            if direction.is_rtl() {
                resolved_margin.start
            } else {
                grid_area_size - resolved_size - resolved_margin.end
            }
        }
        AlignItemsKeyword::Center => {
            (grid_area_size - resolved_size + resolved_margin.start - resolved_margin.end) / 2.0
        }
        // Normal is resolved, and SelfStart/SelfEnd are resolved to Start/End against
        // the item's own direction, in `align_and_position_item`.
        AlignItemsKeyword::Normal | AlignItemsKeyword::SelfStart | AlignItemsKeyword::SelfEnd => {
            unreachable!()
        }
    };

    let offset_within_area = if position.is_out_of_flow() {
        match (inset.start, inset.end) {
            (Some(start), Some(end)) => {
                if direction.is_rtl() {
                    grid_area_size - end - resolved_size - non_auto_margin.end
                } else {
                    start + non_auto_margin.start
                }
            }
            (Some(start), None) => start + non_auto_margin.start,
            (None, Some(end)) => grid_area_size - end - resolved_size - non_auto_margin.end,
            (None, None) => alignment_based_offset,
        }
    } else {
        alignment_based_offset
    };

    let mut start = grid_area.start + offset_within_area;
    if position == Position::Relative {
        let relative_inset = if direction.is_rtl() {
            inset.end.map(|pos| -pos).or(inset.start)
        } else {
            inset.start.or(inset.end.map(|pos| -pos))
        };
        start += relative_inset.unwrap_or(0.0);
    }

    (start, resolved_margin)
}
