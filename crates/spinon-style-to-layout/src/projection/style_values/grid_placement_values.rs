use spinon_core::NodeId;
use spinon_layout::{GridContainerInput, GridItemInput, GridPlacementInput, GridPlacementMode};
use spinon_style::{
    ComputedCssGridItemPlacement, ComputedCssGridPlacement, ComputedCssGridTemplateAreas,
};

use crate::StyleLayoutError;

#[path = "grid_placement_values/named_line.rs"]
mod named_line;

/// 줄 번호와 이름을 계산값 그대로 옮긴다. 트랙 수를 정한 뒤 엔진이 줄을 찾는다.
pub(super) fn project_css_grid_item(
    node: NodeId,
    placement: &ComputedCssGridItemPlacement,
) -> Result<GridItemInput, StyleLayoutError> {
    let (row_start, row_end, _) = named_line::project_axis_for_auto_repeat(
        node,
        "grid-row-start",
        "grid-row-end",
        &placement.row_start,
        &placement.row_end,
    )?;
    let (column_start, column_end, _) = named_line::project_axis_for_auto_repeat(
        node,
        "grid-column-start",
        "grid-column-end",
        &placement.column_start,
        &placement.column_end,
    )?;
    Ok(GridItemInput {
        row_start,
        row_end,
        column_start,
        column_end,
    })
}

pub(super) fn project_grid_item_placement(
    node: NodeId,
    placement: &ComputedCssGridItemPlacement,
    container: &GridContainerInput,
    template_areas: Option<&ComputedCssGridTemplateAreas>,
    allow_implicit_named_lines: bool,
) -> Result<(Option<GridItemInput>, named_line::ImplicitNamedLineUsage), StyleLayoutError> {
    let (row_start, row_end, row_implicit_usage) = match container.rows_auto_repeat.as_ref() {
        Some(_) => {
            let (start, end, used_implicit_tracks) = named_line::project_axis_for_auto_repeat(
                node,
                "grid-row-start",
                "grid-row-end",
                &placement.row_start,
                &placement.row_end,
            )?;
            (
                start,
                end,
                named_line::ImplicitNamedLineUsage {
                    uses_implicit_tracks: used_implicit_tracks,
                    requires_signed_extent: false,
                    allows_positive_auto_track_sizing: false,
                    allows_positive_named_line_pair_auto_track_sizing: false,
                    allows_negative_named_line_pair_auto_track_sizing: false,
                    allows_negative_named_line_pair_auto_track_sizing_both_axes: false,
                },
            )
        }
        None => named_line::project_axis_with_areas_and_implicit_named_lines(
            node,
            "grid-row-start",
            "grid-row-end",
            &placement.row_start,
            &placement.row_end,
            named_line::LineMetadata {
                names: &container.rows_line_names,
                opposite_names: &container.columns_line_names,
                areas: template_areas,
                axis: named_line::GridAxis::Rows,
                track_count: container.rows.len(),
                allow_area_dimension_mismatch: container.placement_mode
                    == GridPlacementMode::TemplateGrid,
            },
            allow_implicit_named_lines,
        )?,
    };
    let (column_start, column_end, column_implicit_usage) =
        match container.columns_auto_repeat.as_ref() {
            Some(_) => {
                let (start, end, used_implicit_tracks) = named_line::project_axis_for_auto_repeat(
                    node,
                    "grid-column-start",
                    "grid-column-end",
                    &placement.column_start,
                    &placement.column_end,
                )?;
                (
                    start,
                    end,
                    named_line::ImplicitNamedLineUsage {
                        uses_implicit_tracks: used_implicit_tracks,
                        requires_signed_extent: false,
                        allows_positive_auto_track_sizing: false,
                        allows_positive_named_line_pair_auto_track_sizing: false,
                        allows_negative_named_line_pair_auto_track_sizing: false,
                        allows_negative_named_line_pair_auto_track_sizing_both_axes: false,
                    },
                )
            }
            None => named_line::project_axis_with_areas_and_implicit_named_lines(
                node,
                "grid-column-start",
                "grid-column-end",
                &placement.column_start,
                &placement.column_end,
                named_line::LineMetadata {
                    names: &container.columns_line_names,
                    opposite_names: &container.rows_line_names,
                    areas: template_areas,
                    axis: named_line::GridAxis::Columns,
                    track_count: container.columns.len(),
                    allow_area_dimension_mismatch: container.placement_mode
                        == GridPlacementMode::TemplateGrid,
                },
                allow_implicit_named_lines,
            )?,
        };
    let allows_positive_auto_track_sizing = template_areas.is_none()
        && match (
            row_implicit_usage.uses_implicit_tracks,
            column_implicit_usage.uses_implicit_tracks,
        ) {
            (true, false) => {
                has_trailing_named_start_and_auto_end(&placement.row_start, &placement.row_end)
                    && is_definite_axis(&column_start, &column_end)
            }
            (false, true) => {
                has_trailing_named_start_and_auto_end(
                    &placement.column_start,
                    &placement.column_end,
                ) && is_definite_axis(&row_start, &row_end)
            }
            _ => false,
        };
    let allows_positive_named_line_pair_auto_track_sizing = template_areas.is_none()
        && match (
            row_implicit_usage.uses_implicit_tracks,
            column_implicit_usage.uses_implicit_tracks,
        ) {
            (true, false) => {
                row_implicit_usage.allows_positive_named_line_pair_auto_track_sizing
                    && is_definite_axis(&column_start, &column_end)
            }
            (false, true) => {
                column_implicit_usage.allows_positive_named_line_pair_auto_track_sizing
                    && is_definite_axis(&row_start, &row_end)
            }
            _ => false,
        };
    let allows_negative_named_line_pair_auto_track_sizing = template_areas.is_none()
        && match (
            row_implicit_usage.uses_implicit_tracks,
            column_implicit_usage.uses_implicit_tracks,
        ) {
            (true, false) => {
                row_implicit_usage.allows_negative_named_line_pair_auto_track_sizing
                    && is_definite_axis(&column_start, &column_end)
            }
            (false, true) => {
                column_implicit_usage.allows_negative_named_line_pair_auto_track_sizing
                    && is_definite_axis(&row_start, &row_end)
            }
            _ => false,
        };
    let allows_negative_named_line_pair_auto_track_sizing_both_axes = template_areas.is_none()
        && row_implicit_usage.allows_negative_named_line_pair_auto_track_sizing
        && column_implicit_usage.allows_negative_named_line_pair_auto_track_sizing
        && negative_named_line_pair_names_match_across_axes(placement);
    let usage = named_line::ImplicitNamedLineUsage {
        uses_implicit_tracks: row_implicit_usage.uses_implicit_tracks
            || column_implicit_usage.uses_implicit_tracks,
        requires_signed_extent: row_implicit_usage.requires_signed_extent
            || column_implicit_usage.requires_signed_extent,
        allows_positive_auto_track_sizing,
        allows_positive_named_line_pair_auto_track_sizing,
        allows_negative_named_line_pair_auto_track_sizing,
        allows_negative_named_line_pair_auto_track_sizing_both_axes,
    };
    let result = GridItemInput {
        row_start,
        row_end,
        column_start,
        column_end,
    };
    if matches!(&result.row_start, spinon_layout::GridPlacementInput::Auto)
        && matches!(&result.row_end, spinon_layout::GridPlacementInput::Auto)
        && matches!(
            &result.column_start,
            spinon_layout::GridPlacementInput::Auto
        )
        && matches!(&result.column_end, spinon_layout::GridPlacementInput::Auto)
    {
        Ok((None, usage))
    } else {
        Ok((Some(result), usage))
    }
}

fn has_trailing_named_start_and_auto_end(
    start: &ComputedCssGridPlacement,
    end: &ComputedCssGridPlacement,
) -> bool {
    matches!(
        (start, end),
        (
            ComputedCssGridPlacement::NamedLine { .. },
            ComputedCssGridPlacement::Auto
        )
    )
}

fn is_definite_axis(start: &GridPlacementInput, end: &GridPlacementInput) -> bool {
    matches!(
        (start, end),
        (
            GridPlacementInput::Line(_),
            GridPlacementInput::Line(_) | GridPlacementInput::Auto
        )
    )
}

fn negative_named_line_pair_names_match_across_axes(
    placement: &ComputedCssGridItemPlacement,
) -> bool {
    match (
        &placement.row_start,
        &placement.row_end,
        &placement.column_start,
        &placement.column_end,
    ) {
        (
            ComputedCssGridPlacement::NamedLine {
                name: row_start, ..
            },
            ComputedCssGridPlacement::NamedLine { name: row_end, .. },
            ComputedCssGridPlacement::NamedLine {
                name: column_start, ..
            },
            ComputedCssGridPlacement::NamedLine {
                name: column_end, ..
            },
        ) => row_start == row_end && column_start == column_end && row_start == column_start,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::project_grid_item_placement;
    use spinon_core::NodeId;
    use spinon_layout::{
        GridAutoRepeat, GridAutoRepeatMode, GridContainerInput, GridPlacementInput, GridTrackSize,
    };
    use spinon_style::{ComputedCssGridItemPlacement, ComputedCssGridPlacement};

    fn container() -> GridContainerInput {
        GridContainerInput {
            columns: vec![
                GridTrackSize::LengthPx(20.0),
                GridTrackSize::LengthPx(40.0),
                GridTrackSize::LengthPx(10.0),
            ],
            rows: vec![GridTrackSize::LengthPx(40.0)],
            columns_auto_repeat: Some(GridAutoRepeat {
                mode: GridAutoRepeatMode::AutoFill,
                start: 1,
                end: 2,
                line_names: vec![vec!["item".into()], vec!["item-end".into()]],
            }),
            columns_line_names: vec![
                vec!["container-start".into()],
                vec!["repeat-start".into()],
                vec!["repeat-end".into()],
                vec!["container-end".into()],
            ],
            ..GridContainerInput::default()
        }
    }

    #[test]
    fn auto_repeat_item_projection_preserves_named_placements_for_taffy() {
        let placement = ComputedCssGridItemPlacement {
            row_start: ComputedCssGridPlacement::Line(1),
            row_end: ComputedCssGridPlacement::Line(2),
            column_start: ComputedCssGridPlacement::NamedLine {
                name: "item".into(),
                occurrence: Some(-1),
            },
            column_end: ComputedCssGridPlacement::SpanNamed {
                name: "item-end".into(),
                count: 2,
            },
        };
        let (item, used_implicit) = project_grid_item_placement(
            NodeId::new(22).unwrap(),
            &placement,
            &container(),
            None,
            false,
        )
        .unwrap();
        let item = item.unwrap();

        assert_eq!(item.row_start, GridPlacementInput::Line(1));
        assert_eq!(item.row_end, GridPlacementInput::Line(2));
        assert_eq!(
            item.column_start,
            GridPlacementInput::NamedLine {
                name: "item".into(),
                occurrence: -1,
            }
        );
        assert_eq!(
            item.column_end,
            GridPlacementInput::SpanNamed {
                name: "item-end".into(),
                count: 2,
            }
        );
        assert!(!used_implicit.uses_implicit_tracks);
    }

    #[test]
    fn auto_repeat_item_projection_preserves_an_unlisted_name_for_implicit_fallback() {
        let placement = ComputedCssGridItemPlacement {
            row_start: ComputedCssGridPlacement::Auto,
            row_end: ComputedCssGridPlacement::Auto,
            column_start: ComputedCssGridPlacement::NamedLine {
                name: "missing".into(),
                occurrence: None,
            },
            column_end: ComputedCssGridPlacement::Auto,
        };
        let (item, used_implicit) = project_grid_item_placement(
            NodeId::new(23).unwrap(),
            &placement,
            &container(),
            None,
            false,
        )
        .unwrap();
        let item = item.unwrap();
        assert_eq!(
            item.column_start,
            GridPlacementInput::NamedLine {
                name: "missing".into(),
                occurrence: 0,
            }
        );
        assert_eq!(item.column_end, GridPlacementInput::Auto);
        assert!(!used_implicit.uses_implicit_tracks);
    }

    #[test]
    fn negative_named_pair_gate_separates_one_axis_and_both_axes_profiles() {
        let container = GridContainerInput {
            columns: vec![
                GridTrackSize::LengthPx(20.0),
                GridTrackSize::LengthPx(30.0),
                GridTrackSize::LengthPx(40.0),
            ],
            rows: vec![GridTrackSize::LengthPx(10.0)],
            columns_line_names: vec![vec![], vec![], vec![], vec![]],
            rows_line_names: vec![vec![], vec![]],
            ..GridContainerInput::default()
        };
        let placement = ComputedCssGridItemPlacement {
            row_start: ComputedCssGridPlacement::Line(1),
            row_end: ComputedCssGridPlacement::Line(2),
            column_start: ComputedCssGridPlacement::NamedLine {
                name: "ghost".into(),
                occurrence: Some(-4),
            },
            column_end: ComputedCssGridPlacement::NamedLine {
                name: "ghost".into(),
                occurrence: Some(-1),
            },
        };
        let (item, usage) = project_grid_item_placement(
            NodeId::new(24).unwrap(),
            &placement,
            &container,
            None,
            true,
        )
        .unwrap();
        let item = item.unwrap();
        assert_eq!(item.column_start, GridPlacementInput::Line(-8));
        assert_eq!(item.column_end, GridPlacementInput::Line(-5));
        assert!(usage.requires_signed_extent);
        assert!(usage.allows_negative_named_line_pair_auto_track_sizing);

        let mut both_axes_implicit = placement;
        both_axes_implicit.row_start = ComputedCssGridPlacement::NamedLine {
            name: "ghost".into(),
            occurrence: Some(-4),
        };
        both_axes_implicit.row_end = ComputedCssGridPlacement::NamedLine {
            name: "ghost".into(),
            occurrence: Some(-1),
        };
        let (item, usage) = project_grid_item_placement(
            NodeId::new(25).unwrap(),
            &both_axes_implicit,
            &container,
            None,
            true,
        )
        .unwrap();
        let item = item.unwrap();
        assert_eq!(item.column_start, GridPlacementInput::Line(-8));
        assert_eq!(item.column_end, GridPlacementInput::Line(-5));
        assert_eq!(item.row_start, GridPlacementInput::Line(-6));
        assert_eq!(item.row_end, GridPlacementInput::Line(-3));
        assert!(usage.requires_signed_extent);
        assert!(!usage.allows_negative_named_line_pair_auto_track_sizing);
        assert!(usage.allows_negative_named_line_pair_auto_track_sizing_both_axes);

        both_axes_implicit.row_start = ComputedCssGridPlacement::NamedLine {
            name: "row-ghost".into(),
            occurrence: Some(-4),
        };
        both_axes_implicit.row_end = ComputedCssGridPlacement::NamedLine {
            name: "row-ghost".into(),
            occurrence: Some(-1),
        };
        let (_, usage) = project_grid_item_placement(
            NodeId::new(26).unwrap(),
            &both_axes_implicit,
            &container,
            None,
            true,
        )
        .unwrap();
        assert!(usage.requires_signed_extent);
        assert!(!usage.allows_negative_named_line_pair_auto_track_sizing_both_axes);
    }
}
