use std::collections::HashMap;

use spinon_core::NodeId;
use taffy::{
    Baselines, CoreStyle, DetailedLayoutInfo, Display, LayoutPartialTree, MaybeResolve,
    NodeId as EngineId,
    style::{AlignItems, GridContainerStyle, GridItemStyle},
};

use super::{CalcLayoutTree, Node};
use crate::{
    LayoutError,
    flex_baseline::{BaselineKind, BaselineMetrics, ContainerBaselines},
};

use BaselineKind::{First, Last};

/// Flex에 기준선을 전달하거나 내부 셀을 정렬할 Grid의 직계 자식만 추적합니다.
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

#[derive(Clone, Copy)]
struct Edge {
    id: EngineId,
    kind: BaselineKind,
}

fn group(parent: &Node, child: &Node) -> Option<BaselineKind> {
    let margin = child.style.margin();
    if margin.top.is_auto() || margin.bottom.is_auto() {
        return None;
    }
    match child
        .style
        .align_self()
        .unwrap_or_else(|| parent.style.align_items())
    {
        AlignItems::BASELINE => Some(First),
        AlignItems::LAST_BASELINE => Some(Last),
        _ => None,
    }
}

pub(super) fn has_group(grid: &Node, nodes: &[Node]) -> bool {
    grid.children.iter().any(|&id| {
        let child = &nodes[usize::from(id)];
        child.style.display() != Display::None
            && !child.style.position().is_out_of_flow()
            && group(grid, child).is_some()
    })
}

impl CalcLayoutTree {
    /// 최종 배치에서 받은 셀 순서를 사용합니다. 숨긴 자식에는 셀이 없습니다.
    /// 셀의 좌표와 항목 위치는 정렬, 여백, 겹침 때문에 다를 수 있습니다.
    fn grid_edges(&self, grid: EngineId) -> Result<Option<[Edge; 2]>, LayoutError> {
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
            // 같은 행에서만 정렬 그룹을 셀 순서보다 우선합니다. 반대편
            // 그룹만 있으면 그 그룹이 실제로 맞춘 줄을 사용합니다.
            let kind = group(parent, self.node(child)).filter(|_| !cell.uses_baseline_fallback);
            // 여러 행에 걸친 셀은 첫 줄은 시작 행에서, 마지막 줄은
            // 끝 행에서만 공유합니다. 반대쪽 행에서는 일반 셀 순서를 따릅니다.
            let single = cell.row_end.checked_sub(1) == Some(cell.row_start);
            let first_kind = kind.filter(|&kind| single || kind == First);
            let last_kind = kind.filter(|&kind| single || kind == Last);
            let start = (
                cell.row_start,
                first_kind != Some(First),
                first_kind.is_none(),
                cell.column_start,
            );
            let end = (
                cell.row_end,
                last_kind == Some(Last),
                last_kind.is_some(),
                cell.column_end,
            );
            if first.is_none_or(|(key, _)| start < key) {
                first = Some((
                    start,
                    Edge {
                        id: child,
                        kind: first_kind.unwrap_or(First),
                    },
                ));
            }
            if last.is_none_or(|(key, _)| end >= key) {
                last = Some((
                    end,
                    Edge {
                        id: child,
                        kind: last_kind.unwrap_or(Last),
                    },
                ));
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

    fn cell_offset(&self, Edge { id, kind }: Edge) -> Result<f32, LayoutError> {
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
        let height = item.layout.size.height;
        let offset = (if kind == Last {
            lines.last
        } else {
            lines.first
        })
        .unwrap_or(height);
        Ok(if item.style.overflow().y.is_scroll_container() {
            offset.clamp(0., height)
        } else {
            offset
        })
    }

    /// 트랙 크기 계산이 끝난 뒤 확정된 행 위치를 사용합니다. Taffy의 최소 너비
    /// 측정 때 붙인 간격 대신 최종 너비에서 측정한 줄과 원래 여백을 사용합니다.
    fn align_grid_cells(&mut self, grid: EngineId) -> Result<(), LayoutError> {
        let parent = self.node(grid);
        let DetailedLayoutInfo::Grid(info) = &parent.detailed_layout_info else {
            return Ok(());
        };
        let mut targets = HashMap::new();
        let mut members = Vec::new();
        for &id in &parent.children {
            let item = self.node(id);
            if item.style.display() == Display::None || item.style.position().is_out_of_flow() {
                continue;
            }
            let Some(kind) = group(parent, item) else {
                continue;
            };
            let invalid = || LayoutError::UnsupportedBaseline {
                node: item
                    .spinon_node
                    .expect("Grid 항목에는 문서 노드가 있습니다"),
                reason: "Grid의 행 또는 기준선 여백이 유효하지 않습니다",
            };
            let cell = info
                .items
                .get(item.layout.order as usize)
                .ok_or_else(invalid)?;
            if cell.uses_baseline_fallback {
                continue;
            }
            let line = if kind == Last {
                cell.row_end.checked_sub(2)
            } else {
                cell.row_start.checked_sub(1)
            }
            .ok_or_else(invalid)?;
            let row = info
                .rows
                .positions
                .get(usize::from(line))
                .ok_or_else(invalid)?;
            // 백분율 여백은 항목이 놓인 영역의 너비를 기준으로 한다.
            let (_, area) = info
                .item_grid_area(item.layout.order as usize)
                .ok_or_else(invalid)?;
            let margin = item.style.margin();
            let margin = (if kind == Last {
                margin.bottom
            } else {
                margin.top
            })
            .maybe_resolve(area.width, |value, basis| {
                self.resolve_calc_value(value, basis)
            })
            .ok_or_else(invalid)?;
            let offset = self.cell_offset(Edge { id, kind })?;
            let y = if kind == Last {
                row.end - margin - item.layout.size.height + offset
            } else {
                row.start + margin + offset
            };
            if !y.is_finite() {
                return Err(invalid());
            }
            let key = (line, kind);
            let target = targets.entry(key).or_insert(y);
            *target = if kind == Last {
                target.min(y)
            } else {
                target.max(y)
            };
            members.push((id, key, offset, margin));
        }
        for (id, key, offset, margin) in members {
            let item = self.node_mut(id);
            item.layout.location.y = targets[&key] - offset + item.relative.y;
            if key.1 == Last {
                item.layout.margin.bottom = margin;
            } else {
                item.layout.margin.top = margin;
            }
        }
        Ok(())
    }

    pub(super) fn grid_lines_for_layout(
        &mut self,
        grid: EngineId,
    ) -> Result<Baselines, LayoutError> {
        let Some([first, last]) = self.grid_edges(grid)? else {
            return Ok(Baselines::NONE);
        };
        self.align_grid_cells(grid)?;
        let line = |edge: Edge| {
            let item = self.node(edge.id);
            Ok::<_, LayoutError>(item.layout.location.y - item.relative.y + self.cell_offset(edge)?)
        };
        Ok(Baselines {
            first: Some(line(first)?),
            last: Some(line(last)?),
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
        let line = |Edge { id, kind }: Edge| {
            let item = self.node(id);
            let child = item
                .spinon_node
                .ok_or(LayoutError::MissingComputedLayout(node))?;
            let lines = self.flex_block_baselines(child, containers)?;
            let offset = lines
                .map(|pair| if kind == Last { pair.last } else { pair.first })
                .unwrap_or(item.layout.size.height);
            Ok::<_, LayoutError>(self.flow_y(child) + offset)
        };
        Ok(Some(BaselineMetrics {
            first: line(first)?,
            last: line(last)?,
        }))
    }
}
