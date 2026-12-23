use super::CalcLayoutTree;
use crate::compact_taffy_style::CompactTaffyStyle;
use crate::{GRID_MAX_TRACKS, LayoutError};
use taffy::{DetailedGridInfo, DetailedLayoutInfo, LayoutGridContainer, NodeId as TaffyNodeId};

impl LayoutGridContainer for CalcLayoutTree {
    type GridContainerStyle<'a> = &'a CompactTaffyStyle;
    type GridItemStyle<'a> = &'a CompactTaffyStyle;

    fn get_grid_container_style(&self, node_id: TaffyNodeId) -> Self::GridContainerStyle<'_> {
        &self.node(node_id).style
    }

    fn get_grid_child_style(&self, child_node_id: TaffyNodeId) -> Self::GridItemStyle<'_> {
        &self.node(child_node_id).style
    }

    fn set_detailed_grid_info(
        &mut self,
        node_id: TaffyNodeId,
        detailed_grid_info: DetailedGridInfo<Self::CustomIdent>,
    ) {
        if self.node(node_id).auto_repeat_grid
            && let Some(node) = self.node(node_id).spinon_node
        {
            for (property, tracks) in [
                ("grid-template-columns", &detailed_grid_info.columns),
                ("grid-template-rows", &detailed_grid_info.rows),
            ] {
                // 엔진은 한도를 넘는 트랙을 만들지 않고 항목을 마지막 트랙에 겹쳐 놓는다.
                let count = tracks.positions.len();
                if count >= GRID_MAX_TRACKS {
                    self.record_error(LayoutError::GridTrackLimitExceeded {
                        node,
                        property,
                        count,
                        maximum: GRID_MAX_TRACKS,
                    });
                }
            }
        }
        self.node_mut(node_id).detailed_layout_info =
            DetailedLayoutInfo::Grid(Box::new(detailed_grid_info));
    }
}
