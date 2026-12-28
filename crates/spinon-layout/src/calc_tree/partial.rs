use std::{cell::Cell, collections::BTreeMap};

use spinon_core::{DocumentGeneration, EnvironmentRevision, NodeId};
use taffy::{Layout, LayoutInput as Constraint, LayoutOutput as Answer, RunMode};

use super::{CalcLayoutTree, TaffyNodeId};
use crate::{
    LayoutDisplay, LayoutFrame, LayoutInput, LayoutNode, LayoutOutput, LayoutPosition,
    LayoutSourceRevision, LayoutUsedBoxEdges, RootSizingPolicy, Viewport,
};

/// 기본 HTML 작업자마다 한 번의 성공한 계산만 보관한다.
#[derive(Default)]
pub struct PartialLayout {
    context: Option<Context>,
    entries: BTreeMap<NodeId, Box<Entry>>,
    stats: PartialLayoutStats,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PartialLayoutStats {
    /// 직전 요청에서 답을 가져와 실제로 생략한 최종 배치 호출 수
    pub reused_layouts: usize,
    /// 그 중 시작 좌표까지 일치해 절대 좌표 계산을 생략한 자손 수
    pub reused_frames: usize,
}

impl PartialLayout {
    pub fn stats(&self) -> PartialLayoutStats {
        self.stats
    }
}

#[derive(PartialEq)]
struct Context {
    generation: DocumentGeneration,
    environment: EnvironmentRevision,
    root: NodeId,
    sizing: RootSizingPolicy,
    viewport: Viewport,
}

struct Entry {
    source: LayoutNode,
    constraint: Constraint,
    answer: Answer,
    layout: Layout,
    line: u32,
    frame: LayoutFrame,
    edges: LayoutUsedBoxEdges,
}

#[derive(Default)]
struct Slot {
    eligible: bool,
    start: usize,
    previous: Option<Box<Entry>>,
    current: Option<(Constraint, Answer)>,
    restored: bool,
}

pub(super) struct Pass {
    context: Context,
    slots: Vec<Slot>,
    reused_layouts: usize,
    reused_frames: Cell<usize>,
}

impl CalcLayoutTree {
    pub(crate) fn prepare_partial(
        &mut self,
        input: &LayoutInput,
        index: &BTreeMap<NodeId, usize>,
        postorder: &[NodeId],
        mut cache: PartialLayout,
    ) {
        let LayoutSourceRevision::HostDocument { generation, .. } = input.source_revision() else {
            return;
        };
        // 임시 엔진 번호나 포인터에 의존하는 상태와 기준선 측정의 부작용은 넘기지 않는다.
        if postorder.len() > 4096
            || !self.native_positions
            || !input.css_math.is_empty()
            || !input.grid_containers.is_empty()
            || !input.grid_items.is_empty()
            || !self.box_paragraphs.is_empty()
            || !self.anchored_boxes.is_empty()
            || self.baseline_paths.contains(&true)
            || input
                .positioning
                .values()
                .any(|p| p.position != LayoutPosition::Static)
            || input
                .nodes
                .iter()
                .any(|n| matches!(n.style.display, LayoutDisplay::None | LayoutDisplay::Grid))
            || !input
                .nodes
                .iter()
                .any(|n| n.style.display == LayoutDisplay::Flex && !n.children.is_empty())
        {
            return;
        }
        let context = Context {
            generation,
            environment: input.revision.environment(),
            root: input.root,
            sizing: input.root_sizing,
            viewport: input.viewport,
        };
        if cache.context.as_ref() != Some(&context) {
            cache.entries.clear();
        }
        let mut slots: Vec<_> = (0..postorder.len()).map(|_| Slot::default()).collect();
        for parent in input
            .nodes
            .iter()
            .filter(|n| n.style.display == LayoutDisplay::Flex)
        {
            for &child in &parent.children {
                slots[usize::from(self.engine_id(child))].eligible = true;
            }
        }
        for (pos, &id) in postorder.iter().enumerate() {
            let source = &input.nodes[index[&id]];
            let children = || {
                source
                    .children
                    .iter()
                    .map(|&child| usize::from(self.engine_id(child)))
            };
            // 후위 순회에서 한 가지는 연속 구간이다. 자손 하나만 바뀌어도 모든 조상을 무효화한다.
            let eligible = slots[pos].eligible
                && (source.style.display == LayoutDisplay::Flex || source.children.is_empty())
                && !input.text_paragraphs.contains_key(&id)
                && self.nodes[pos].replaced_sizing.is_none()
                && children().all(|child| slots[child].eligible);
            slots[pos].eligible = eligible;
            if eligible {
                slots[pos].start = children().next().map_or(pos, |first| slots[first].start);
                if children().all(|child| slots[child].previous.is_some()) {
                    slots[pos].previous = cache
                        .entries
                        .remove(&id)
                        .filter(|entry| entry.source == *source);
                }
            }
        }
        self.partial = Some(Box::new(Pass {
            context,
            slots,
            reused_layouts: 0,
            reused_frames: Cell::new(0),
        }));
    }

    // 보통의 요청 내 캐시에서 찾지 못한 경우에만 이전 요청과 비교한다.
    pub(super) fn reuse_layout(&mut self, node: TaffyNodeId, input: &Constraint) -> Option<Answer> {
        let pass = self.partial.as_mut()?;
        let pos = usize::from(node);
        let slot = pass.slots.get(pos)?;
        if input.run_mode != RunMode::PerformLayout || slot.previous.as_ref()?.constraint != *input
        {
            return None;
        }
        let start = slot.start;
        let branch = &mut pass.slots[start..=pos];
        if branch
            .iter()
            .any(|s| s.previous.is_none() || s.current.is_some() || s.restored)
        {
            return None;
        }
        let answer = branch.last()?.previous.as_ref()?.answer.clone();
        // 가지의 뿌리 위치·순서는 지금의 부모가 정한다. 자손의 내부 배치만 복원한다.
        for (node, child) in self.nodes[start..pos].iter_mut().zip(branch.iter()) {
            let entry = child.previous.as_ref()?;
            node.layout = entry.layout;
            node.flex_line = entry.line;
        }
        for s in branch {
            s.restored = true;
        }
        pass.reused_layouts += 1;
        self.nodes[pos].cache.store(input, answer.clone());
        Some(answer)
    }

    pub(super) fn record_layout(&mut self, node: TaffyNodeId, input: &Constraint, answer: &Answer) {
        if matches!(input.run_mode, RunMode::ComputeSize) {
            return;
        }
        if let Some(slot) = self.partial_slot(node) {
            slot.previous = None;
            slot.restored = false;
            slot.current = (slot.eligible
                && input.run_mode == RunMode::PerformLayout
                && answer.oof_candidates.is_empty())
            .then(|| (*input, answer.clone()));
        }
    }

    fn partial_slot(&mut self, node: TaffyNodeId) -> Option<&mut Slot> {
        self.partial.as_mut()?.slots.get_mut(usize::from(node))
    }

    pub(super) fn clear_partial_node(&mut self, node: TaffyNodeId) {
        if let Some(slot) = self.partial_slot(node) {
            *slot = Slot::default();
        }
    }

    pub(crate) fn restore_frames(
        &self,
        node: TaffyNodeId,
        frame: LayoutFrame,
        frames: &mut BTreeMap<NodeId, LayoutFrame>,
        edges: &mut BTreeMap<NodeId, LayoutUsedBoxEdges>,
        order: &mut BTreeMap<NodeId, u32>,
    ) -> bool {
        let Some(pass) = &self.partial else {
            return false;
        };
        let pos = usize::from(node);
        let slot = &pass.slots[pos];
        if !slot.restored
            || slot.start == pos
            || slot.previous.as_ref().is_none_or(|e| e.frame != frame)
        {
            return false;
        }
        let descendants = &pass.slots[slot.start..pos];
        if descendants.iter().any(|child| !child.restored) {
            return false;
        }
        for child in descendants {
            let entry = child
                .previous
                .as_ref()
                .expect("복원한 자손에는 이전 배치가 있습니다");
            let id = entry.source.id;
            frames.insert(id, entry.frame);
            edges.insert(id, entry.edges);
            order.insert(id, entry.layout.order);
        }
        pass.reused_frames
            .set(pass.reused_frames.get() + descendants.len());
        true
    }

    pub(crate) fn finish_partial(
        &mut self,
        input: &LayoutInput,
        index: &BTreeMap<NodeId, usize>,
        output: &LayoutOutput,
    ) -> PartialLayout {
        let Some(pass) = self.partial.take() else {
            return PartialLayout::default();
        };
        let mut entries = BTreeMap::new();
        for (node, slot) in self.nodes.iter().zip(pass.slots) {
            let Some(id) = node.spinon_node else { continue };
            let entry = if slot.restored {
                let mut entry = slot.previous.expect("복원한 가지에는 이전 배치가 있습니다");
                entry.frame = output.frames[&id];
                entry.edges = output.used_box_edges[&id];
                entry.layout = node.layout;
                entry.line = node.flex_line;
                entry
            } else if let Some((constraint, answer)) = slot.current {
                Box::new(Entry {
                    source: input.nodes[index[&id]].clone(),
                    constraint,
                    answer,
                    layout: node.layout,
                    line: node.flex_line,
                    frame: output.frames[&id],
                    edges: output.used_box_edges[&id],
                })
            } else {
                continue;
            };
            entries.insert(id, entry);
        }
        PartialLayout {
            context: Some(pass.context),
            entries,
            stats: PartialLayoutStats {
                reused_layouts: pass.reused_layouts,
                reused_frames: pass.reused_frames.get(),
            },
        }
    }
}
