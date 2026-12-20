use crate::{
    GridContainerInput, GridPlacementMode, GridTrackSize, LayoutDimension, LayoutDisplay,
    LayoutLengthPercentage, LayoutNode, LayoutStyle, TextDirection,
};

/// 고정 행의 합에 고정 간격만 더하면 자식의 크기와 무관하게 높이를 정할 수 있습니다.
pub(super) fn fixed_tracks(style: LayoutStyle, grid: &GridContainerInput) -> bool {
    matches!(
        grid.placement_mode,
        GridPlacementMode::Existing
            | GridPlacementMode::ExplicitOnly
            | GridPlacementMode::TemplateGrid
    ) && style.direction == TextDirection::Ltr
        && matches!(style.width, LayoutDimension::Fixed(_))
        && matches!(style.gap.row, LayoutLengthPercentage::LengthPx(_))
        && matches!(style.gap.column, LayoutLengthPercentage::LengthPx(_))
        && grid.rows_auto_repeat.is_none()
        && grid.columns_auto_repeat.is_none()
        && !grid.rows.is_empty()
        && !grid.columns.is_empty()
        && grid
            .rows
            .iter()
            .chain(&grid.columns)
            .all(|t| matches!(t, GridTrackSize::LengthPx(_)))
}

pub(super) fn automatic_height(style: LayoutStyle) -> bool {
    style.height == LayoutDimension::Auto
        && style.min_height == LayoutDimension::Auto
        && style.max_height == LayoutDimension::Auto
        && style.aspect_ratio.is_none()
}

pub(super) fn simple_item(node: &LayoutNode) -> bool {
    node.style.display == LayoutDisplay::Block
        && node.children.is_empty()
        && node.style.aspect_ratio.is_none()
        && [node.style.width, node.style.height]
            .iter()
            .all(|size| matches!(size, LayoutDimension::Fixed(_) | LayoutDimension::Auto))
}
