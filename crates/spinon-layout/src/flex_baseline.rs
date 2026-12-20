mod lines;
mod metrics;

use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{
    FlexDirection, LayoutAlignContent, LayoutAlignItems, LayoutAlignSelf, LayoutDisplay,
    LayoutError, LayoutInput, LayoutStyle, TextDirection, calc_tree::CalcLayoutTree,
};

const GEOMETRY_EPSILON: f32 = 0.001;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BaselineKind {
    First,
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BaselineMetrics {
    pub(super) first: f32,
    pub(super) last: f32,
}

// 안쪽 Flex와 Grid의 두 기준선을 자식부터 계산합니다. 정렬에 쓰지 않는 가지의
// 오류는 바깥 줄이 실제로 그 항목을 선택할 때만 전달합니다.
pub(super) type ContainerBaselines = BTreeMap<NodeId, Result<Option<BaselineMetrics>, LayoutError>>;

#[derive(Clone, Debug)]
pub(super) struct FlexLine {
    pub(super) items: Vec<NodeId>,
}

/// 줄 높이와 항목의 위치는 Taffy가 한 번 계산합니다. 여기서는 허용된 입력과
/// 최종 프레임에서 각 그룹이 공유하는 기준선만 확인합니다.
pub(super) fn validate(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    postorder: &[NodeId],
    tree: &CalcLayoutTree,
) -> Result<(), LayoutError> {
    validate_baseline_content_alignment(input, index)?;

    let needed = &tree.baseline_paths;
    let mut metrics = ContainerBaselines::new();
    for parent in postorder {
        let parent_style = input.nodes[index[parent]].style;
        if parent_style.display == LayoutDisplay::Grid && needed[index[parent]] {
            let pair = if parent_style.direction != TextDirection::Ltr {
                Err(unsupported(
                    *parent,
                    "RTL Grid 기준선 전파는 지원하지 않습니다",
                ))
            } else if input.nodes[index[parent]]
                .children
                .iter()
                .any(|&child| participates(child, parent_style, input, index, tree))
            {
                Err(unsupported(
                    *parent,
                    "Grid 내부 기준선 정렬 그룹은 지원하지 않습니다",
                ))
            } else {
                tree.verify_grid_lines(*parent, &metrics)
            };
            metrics.insert(*parent, pair);
        }
        if parent_style.display != LayoutDisplay::Flex {
            continue;
        }
        if needed[index[parent]] {
            let pair = metrics::container_baselines(*parent, input, index, tree, &metrics);
            metrics.insert(*parent, pair);
        }
        if !input.nodes[index[parent]]
            .children
            .iter()
            .any(|child| participates(*child, parent_style, input, index, tree))
        {
            continue;
        }

        if matches!(
            parent_style.flex_direction,
            FlexDirection::Column | FlexDirection::ColumnReverse
        ) {
            // horizontal-tb에서 column container의 cross axis는 inline baseline과
            // 수직입니다. 이 경우 CSS의 cross-start fallback을 사용합니다.
            continue;
        }
        if parent_style.direction != TextDirection::Ltr {
            return Err(unsupported(
                *parent,
                "RTL baseline 축은 C17 전까지 지원하지 않습니다",
            ));
        }

        let flex_lines = lines::collect(*parent, input, index, tree)?;
        for line in &flex_lines {
            let mut expected = [None::<f32>; 2];
            for child in &line.items {
                let style = input.nodes[index[child]].style;
                let Some(kind) = effective_baseline_kind(parent_style, style) else {
                    continue;
                };
                if lines::has_cross_axis_auto_margin(style) {
                    continue;
                }
                let offset = metrics::item_baseline(*child, kind, tree, &metrics)?;
                let baseline = tree.flow_y(*child) + offset;
                let group = usize::from(kind == BaselineKind::Last);
                let target = expected[group].get_or_insert(baseline);
                if !baseline.is_finite() || (baseline - *target).abs() > GEOMETRY_EPSILON {
                    return Err(unsupported(
                        *parent,
                        "같은 Flex 그룹의 기준선 좌표가 다릅니다",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn validate_baseline_content_alignment(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
) -> Result<(), LayoutError> {
    for node in &input.nodes {
        if node.style.display == LayoutDisplay::None
            || node.style.align_content != Some(LayoutAlignContent::FirstBaseline)
        {
            continue;
        }
        if node.style.display == LayoutDisplay::Grid
            && input
                .grid_containers
                .get(&node.id)
                .is_some_and(|container| {
                    container.placement_mode == crate::GridPlacementMode::RootHtmlAutoRowStretchV1
                })
        {
            let parent_display = input
                .nodes
                .iter()
                .find(|parent| parent.children.contains(&node.id))
                .map(|parent| parent.style.display);
            if matches!(
                parent_display,
                Some(LayoutDisplay::Flex | LayoutDisplay::Grid)
            ) {
                return Err(unsupported(
                    node.id,
                    "Root HTML baseline fallback excludes a direct Flex/Grid baseline-sharing parent",
                ));
            }
            continue;
        }
        if node.style.display != LayoutDisplay::Flex {
            return Err(unsupported(
                node.id,
                "align-content:first baseline의 Block 동작은 현재 profile에서 지원하지 않습니다",
            ));
        }
        for child in &node.children {
            let child_node = &input.nodes[index[child]];
            if child_node.style.display == LayoutDisplay::None {
                continue;
            }
            let has_visible_children = child_node.children.iter().any(|descendant| {
                input.nodes[index[descendant]].style.display != LayoutDisplay::None
            });
            if has_visible_children
                || input.text_paragraphs.contains_key(child)
                || matches!(child_node.style.width, crate::LayoutDimension::Auto)
                || matches!(child_node.style.height, crate::LayoutDimension::Auto)
            {
                return Err(unsupported(
                    node.id,
                    "align-content:first baseline은 빈 fixed-size item의 pinned Chrome geometry만 지원합니다",
                ));
            }
        }
    }
    Ok(())
}

// 바깥에서 안쪽으로 실제 기준선 정렬에서 도달 가능한 경로만 표시합니다.
// 일반 블록과 Flex, Grid가 번갈아 나와도 호출 스택을 추가로 쌓지 않습니다.
pub(super) fn baseline_paths(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    postorder: &[NodeId],
    tree: &CalcLayoutTree,
) -> Vec<bool> {
    let mut needed = vec![false; input.nodes.len()];
    for parent in postorder.iter().rev() {
        let node = &input.nodes[index[parent]];
        let row = node.style.display == LayoutDisplay::Flex
            && matches!(
                node.style.flex_direction,
                FlexDirection::Row | FlexDirection::RowReverse
            );
        let inherits = needed[index[parent]]
            && matches!(
                node.style.display,
                LayoutDisplay::Block
                    | LayoutDisplay::FlowRoot
                    | LayoutDisplay::Flex
                    | LayoutDisplay::Grid
            );
        if !row && !inherits {
            continue;
        }
        for &child in &node.children {
            if (inherits && tree.is_in_flow(child))
                || (row && participates(child, node.style, input, index, tree))
            {
                needed[index[&child]] = true;
            }
        }
    }
    needed
}

fn participates(
    child: NodeId,
    parent_style: LayoutStyle,
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    tree: &CalcLayoutTree,
) -> bool {
    let style = input.nodes[index[&child]].style;
    effective_baseline_kind(parent_style, style).is_some()
        && !lines::has_cross_axis_auto_margin(style)
        && tree.is_in_flow(child)
}

pub(super) fn effective_baseline_kind(
    parent: LayoutStyle,
    child: LayoutStyle,
) -> Option<BaselineKind> {
    match child.align_self {
        LayoutAlignSelf::Auto => align_items_baseline(parent.align_items),
        LayoutAlignSelf::FirstBaseline => Some(BaselineKind::First),
        LayoutAlignSelf::LastBaseline => Some(BaselineKind::Last),
        _ => None,
    }
}

fn align_items_baseline(value: LayoutAlignItems) -> Option<BaselineKind> {
    match value {
        LayoutAlignItems::FirstBaseline => Some(BaselineKind::First),
        LayoutAlignItems::LastBaseline => Some(BaselineKind::Last),
        _ => None,
    }
}

fn unsupported(node: NodeId, reason: &'static str) -> LayoutError {
    LayoutError::UnsupportedBaseline { node, reason }
}
