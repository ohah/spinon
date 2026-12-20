use crate::{
    GridContainerInput, GridPlacementMode, GridTrackSize, LayoutDimension, LayoutDisplay,
    LayoutLengthPercentage, LayoutNode, LayoutStyle, TextDirection,
};

impl GridContainerInput {
    /// 높이가 자동이면 행의 내용과 기준선에 따라 필요한 공간을 정합니다.
    pub fn supports_flex_baselines(&self, style: LayoutStyle) -> bool {
        let supported = |track: &GridTrackSize| {
            matches!(
                track,
                GridTrackSize::LengthPx(_)
                    | GridTrackSize::Percentage(_)
                    | GridTrackSize::Fraction(_)
            )
        };
        let fixed_height = matches!(style.height, LayoutDimension::Fixed(_));
        let auto_height = automatic_height(style);
        matches!(
            self.placement_mode,
            GridPlacementMode::Existing
                | GridPlacementMode::ExplicitOnly
                | GridPlacementMode::TemplateGrid
        ) && style.direction == TextDirection::Ltr
            && matches!(style.width, LayoutDimension::Fixed(_))
            && matches!(style.gap.row, LayoutLengthPercentage::LengthPx(_))
            && matches!(style.gap.column, LayoutLengthPercentage::LengthPx(_))
            && self.rows_auto_repeat.is_none()
            && self.columns_auto_repeat.is_none()
            && !self.rows.is_empty()
            && !self.columns.is_empty()
            && self.rows.iter().all(|track| {
                matches!(track, GridTrackSize::LengthPx(_))
                    || ((fixed_height || auto_height) && supported(track))
                    || (auto_height
                        && matches!(
                            track,
                            GridTrackSize::Auto
                                | GridTrackSize::MinContent
                                | GridTrackSize::MaxContent
                        ))
            })
            && self.columns.iter().all(supported)
    }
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
