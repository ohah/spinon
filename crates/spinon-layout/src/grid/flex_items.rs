use crate::{
    GridContainerInput, GridPlacementMode, GridTrackSize, LayoutDimension, LayoutDisplay,
    LayoutLengthPercentage, LayoutNode, LayoutStyle, TextDirection,
};

impl GridContainerInput {
    /// Flex에서 크기를 정할 수 있는 명시 트랙에 한해 기준선을 전달합니다.
    pub fn supports_flex_baselines(&self, style: LayoutStyle) -> bool {
        let supported = |track: &GridTrackSize| {
            matches!(
                track,
                GridTrackSize::LengthPx(_)
                    | GridTrackSize::Percentage(_)
                    | GridTrackSize::Fraction(_)
            )
        };
        let intrinsic = |track: &GridTrackSize| {
            matches!(
                track,
                GridTrackSize::Auto | GridTrackSize::MinContent | GridTrackSize::MaxContent
            )
        };
        let fit_track = |track: &GridTrackSize| {
            matches!(
                track, GridTrackSize::FitContent(
                    crate::GridTrackLengthPercentage::LengthPx(value)
                    | crate::GridTrackLengthPercentage::Percentage(value)
                ) if value.is_finite() && *value >= 0.0
            )
        };
        let minmax_track = |track: &GridTrackSize| {
            matches!(track, GridTrackSize::MinMax { min, max }
                if !matches!(min, crate::GridTrackMinSizingFunction::Calc(_))
                    && !matches!(max, crate::GridTrackMaxSizingFunction::Calc(_))
                    && super::valid_min_track_sizing_function(*min)
                    && super::valid_max_track_sizing_function(*max))
        };
        let default_flow = self.auto_flow == crate::GridAutoFlow::Row
            && self.template_areas.is_none()
            && matches!(self.auto_rows, crate::GridAutoRows::Auto)
            && matches!(self.auto_columns, crate::GridAutoColumns::Auto);
        let fixed_height = matches!(style.height, LayoutDimension::Fixed(_));
        let auto_height = automatic_height(style);
        let track_function = |track: &GridTrackSize| minmax_track(track) || fit_track(track);
        let has_function_rows = self.rows.iter().any(track_function);
        matches!(
            self.placement_mode,
            GridPlacementMode::Existing
                | GridPlacementMode::ExplicitOnly
                | GridPlacementMode::SparseRow
                | GridPlacementMode::TemplateGrid
        ) && style.direction == TextDirection::Ltr
            && (matches!(style.width, LayoutDimension::Fixed(_))
                || automatic_width(style) && default_flow)
            && matches!(style.gap.row, LayoutLengthPercentage::LengthPx(_))
            && matches!(style.gap.column, LayoutLengthPercentage::LengthPx(_))
            && self.rows_auto_repeat.is_none()
            && self.columns_auto_repeat.is_none()
            && !self.rows.is_empty()
            && !self.columns.is_empty()
            && self.rows.iter().all(|track| {
                matches!(track, GridTrackSize::LengthPx(_))
                    || ((fixed_height || auto_height) && supported(track))
                    || ((auto_height || (fixed_height && has_function_rows)) && intrinsic(track))
                    || (default_flow && (fixed_height || auto_height) && track_function(track))
            })
            && self.columns.iter().all(|track| {
                supported(track)
                    || (default_flow
                        && (fixed_height || auto_height)
                        && (intrinsic(track) || track_function(track)))
            })
    }
}

pub(super) fn automatic_width(style: LayoutStyle) -> bool {
    style.width == LayoutDimension::Auto
        && style.min_width == LayoutDimension::Auto
        && style.max_width == LayoutDimension::Auto
        && style.aspect_ratio.is_none()
}

pub(super) fn automatic_height(style: LayoutStyle) -> bool {
    style.height == LayoutDimension::Auto
        && style.min_height == LayoutDimension::Auto
        && style.max_height == LayoutDimension::Auto
        && style.aspect_ratio.is_none()
}

pub(super) fn simple_item(node: &LayoutNode, replaced: bool, decoded_image: bool) -> bool {
    node.style.display == LayoutDisplay::Block
        && node.children.is_empty()
        && (replaced || node.style.aspect_ratio.is_none())
        && [node.style.width, node.style.height].iter().all(|size| {
            matches!(size, LayoutDimension::Fixed(_) | LayoutDimension::Auto)
                || (replaced && matches!(size, LayoutDimension::Percent(_)))
                || (decoded_image && matches!(size, LayoutDimension::Calc(_)))
        })
}
