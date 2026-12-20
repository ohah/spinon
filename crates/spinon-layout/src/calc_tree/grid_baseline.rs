use std::collections::HashMap;

use spinon_core::NodeId;
use taffy::{Baselines, CoreStyle, DetailedLayoutInfo, Display, NodeId as EngineId};

use super::{CalcLayoutTree, Node};
use crate::{
    LayoutError,
    flex_baseline::{BaselineMetrics, ContainerBaselines},
};

/// Grid가 Flex에 기준선을 제공하는 경우에만 직계 자식의 최종 측정값을 보관합니다.
#[derive(Default)]
pub(super) struct GridLines {
    by_child: HashMap<EngineId, Option<Baselines>>,
}

impl GridLines {
    pub(super) fn watch(&mut self, grid: &Node) {
        for &child in &grid.children {
            self.by_child.insert(child, None);
        }
    }

    pub(super) fn measured(&mut self, id: EngineId, lines: Baselines) {
        if !self.by_child.is_empty()
            && let Some(slot) = self.by_child.get_mut(&id)
        {
            *slot = Some(lines);
        }
    }
}

impl CalcLayoutTree {
    /// 최종 배치에서 받은 셀 순서를 사용합니다. 숨긴 자식에는 셀이 없습니다.
    /// 셀의 좌표와 항목 위치는 정렬, 여백, 겹침 때문에 다를 수 있습니다.
    fn grid_edges(&self, grid: EngineId) -> Result<Option<[EngineId; 2]>, LayoutError> {
        let parent = self.node(grid);
        let mut items = parent
            .children
            .iter()
            .copied()
            .filter(|&child| {
                let style = &self.node(child).style;
                style.display() != Display::None && !style.position().is_out_of_flow()
            })
            .peekable();
        if items.peek().is_none() {
            return Ok(None);
        }
        let node = parent.spinon_node.expect("Grid에는 문서 노드가 있습니다");
        let invalid = || LayoutError::UnsupportedBaseline {
            node,
            reason: "Grid 배치 결과와 기준선 후보가 일치하지 않습니다",
        };
        let DetailedLayoutInfo::Grid(info) = &parent.detailed_layout_info else {
            return Err(invalid());
        };
        let mut count = 0;
        let mut first = None;
        let mut last = None;
        for (i, child) in items.enumerate() {
            count += 1;
            let position = self.node(child).layout.order as usize;
            if position != i {
                return Err(invalid());
            }
            let cell = info.items.get(position).ok_or_else(invalid)?;
            let start = (cell.row_start, cell.column_start);
            let end = (cell.row_end, cell.column_end);
            if first.is_none_or(|(key, _)| start < key) {
                first = Some((start, child));
            }
            if last.is_none_or(|(key, _)| end >= key) {
                last = Some((end, child));
            }
        }
        if count != info.items.len() {
            return Err(invalid());
        }
        Ok(Some([
            first.ok_or_else(invalid)?.1,
            last.ok_or_else(invalid)?.1,
        ]))
    }

    pub(super) fn grid_lines_for_layout(&self, grid: EngineId) -> Result<Baselines, LayoutError> {
        let Some([first, last]) = self.grid_edges(grid)? else {
            return Ok(Baselines::NONE);
        };
        let line = |id, last| {
            let item = self.node(id);
            let lines = self
                .grid_lines
                .by_child
                .get(&id)
                .copied()
                .flatten()
                .ok_or_else(|| {
                    LayoutError::MissingComputedLayout(
                        item.spinon_node
                            .expect("Grid 항목에는 문서 노드가 있습니다"),
                    )
                })?;
            let offset = if last { lines.last } else { lines.first };
            let height = item.layout.size.height;
            let mut y = offset.unwrap_or(height);
            if item.style.overflow().y.is_scroll_container() {
                y = y.clamp(0., height);
            }
            Ok::<_, LayoutError>(item.layout.location.y - item.relative_y + y)
        };
        Ok(Baselines {
            first: Some(line(first, false)?),
            last: Some(line(last, true)?),
        })
    }

    /// 배치 중 쓴 기준선 캐시를 읽지 않고 최종 너비의 문단과 실제 하위 트리를 확인합니다.
    pub(crate) fn verify_grid_lines(
        &self,
        node: NodeId,
        containers: &ContainerBaselines,
    ) -> Result<Option<BaselineMetrics>, LayoutError> {
        let Some([first, last]) = self.grid_edges(self.engine_id(node))? else {
            return Ok(None);
        };
        let line = |id, last| {
            let item = self.node(id);
            let child = item
                .spinon_node
                .ok_or(LayoutError::MissingComputedLayout(node))?;
            let lines = self.flex_block_baselines(child, containers)?;
            let offset = lines
                .map(|pair| if last { pair.last } else { pair.first })
                .unwrap_or(item.layout.size.height);
            Ok::<_, LayoutError>(self.flow_y(child) + offset)
        };
        Ok(Some(BaselineMetrics {
            first: line(first, false)?,
            last: line(last, true)?,
        }))
    }
}
