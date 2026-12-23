use spinon_core::NodeId;
use spinon_layout::{
    GridAutoFlow, GridAutoTrackSize, GridContainerInput, GridPlacementMode, LayoutAlignItems,
    LayoutCssMathProperty::{self, GridTemplateColumns, GridTemplateRows},
};
use spinon_style::{
    ComputedCssGridAutoColumns, ComputedCssGridAutoFlow, ComputedCssGridAutoRepeat,
    ComputedCssGridAutoRows, ComputedCssGridLayout, ComputedCssGridTrackSize,
};

use super::super::typed_math::CssMathProjector;
use super::grid_values::{
    project_auto_repeat, project_line_names, project_template_areas, project_tracks,
    validate_axis_line_names,
};
use crate::StyleLayoutError;

/// 트랙과 줄 이름, 영역을 계산값 그대로 옮긴다. 배치와 크기는 엔진이 CSS 규칙대로 정한다.
pub(super) fn project(
    node: NodeId,
    grid: &ComputedCssGridLayout,
    math: &mut CssMathProjector,
) -> Result<GridContainerInput, StyleLayoutError> {
    let mut tracks = |source: &[ComputedCssGridTrackSize],
                      property: &'static str,
                      math_property: LayoutCssMathProperty| {
        project_tracks(
            source,
            node,
            property,
            math_property,
            math,
            &mut |tracks, count| tracks.try_reserve_exact(count).map_err(|_| ()),
        )
    };
    let columns = tracks(&grid.columns, "grid-template-columns", GridTemplateColumns)?;
    let rows = tracks(&grid.rows, "grid-template-rows", GridTemplateRows)?;
    let auto_columns = match &grid.auto_columns {
        ComputedCssGridAutoColumns::Auto => GridAutoTrackSize::Auto,
        ComputedCssGridAutoColumns::LengthPx(value) => GridAutoTrackSize::LengthPx(*value),
        ComputedCssGridAutoColumns::TrackList(list) => {
            GridAutoTrackSize::TrackList(tracks(list, "grid-auto-columns", GridTemplateColumns)?)
        }
        ComputedCssGridAutoColumns::Unsupported(value) => {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property: "grid-auto-columns",
                value: value.clone(),
            });
        }
    };
    let auto_rows = match &grid.auto_rows {
        ComputedCssGridAutoRows::Auto => GridAutoTrackSize::Auto,
        ComputedCssGridAutoRows::LengthPx(value) => GridAutoTrackSize::LengthPx(*value),
        ComputedCssGridAutoRows::TrackList(list) => {
            GridAutoTrackSize::TrackList(tracks(list, "grid-auto-rows", GridTemplateRows)?)
        }
        ComputedCssGridAutoRows::Unsupported(value) => {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property: "grid-auto-rows",
                value: value.clone(),
            });
        }
    };
    let mut reserve = |_| Ok(());
    let mut axis = |property: &'static str,
                    tracks: &[ComputedCssGridTrackSize],
                    names: &[Vec<String>],
                    auto_repeat: Option<&ComputedCssGridAutoRepeat>| {
        validate_axis_line_names(node, property, tracks, names, auto_repeat)?;
        let repeat = auto_repeat
            .map(|repeat| project_auto_repeat(node, property, repeat, &mut reserve))
            .transpose()?;
        Ok::<_, StyleLayoutError>((
            project_line_names(node, property, names, &mut reserve)?,
            repeat,
        ))
    };
    let (columns_line_names, columns_auto_repeat) = axis(
        "grid-template-columns",
        &grid.columns,
        &grid.columns_line_names,
        grid.columns_auto_repeat.as_ref(),
    )?;
    let (rows_line_names, rows_auto_repeat) = axis(
        "grid-template-rows",
        &grid.rows,
        &grid.rows_line_names,
        grid.rows_auto_repeat.as_ref(),
    )?;
    let template_areas = grid
        .template_areas
        .as_ref()
        .map(|areas| project_template_areas(node, areas, &mut reserve))
        .transpose()?;
    Ok(GridContainerInput {
        columns,
        rows,
        columns_auto_repeat,
        rows_auto_repeat,
        columns_line_names,
        rows_line_names,
        template_areas,
        justify_items: LayoutAlignItems::Normal,
        auto_flow: match grid.auto_flow {
            ComputedCssGridAutoFlow::Row => GridAutoFlow::Row,
            ComputedCssGridAutoFlow::Column => GridAutoFlow::Column,
            ComputedCssGridAutoFlow::RowDense => GridAutoFlow::RowDense,
            ComputedCssGridAutoFlow::ColumnDense => GridAutoFlow::ColumnDense,
        },
        auto_rows,
        auto_columns,
        placement_mode: GridPlacementMode::Css,
        track_sizing_trace_enabled: false,
    })
}
