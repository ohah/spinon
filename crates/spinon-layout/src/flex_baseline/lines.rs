use std::collections::BTreeMap;

use spinon_core::NodeId;

use crate::{LayoutInput, LayoutLengthPercentage, LayoutStyle, calc_tree::CalcLayoutTree};

use super::FlexLine;

/// 레이아웃이 정한 줄 번호로 항목을 묶는다. 넘치거나 음수 여백이 있으면 좌표로는 줄을 알 수 없다.
pub(super) fn collect(
    parent: NodeId,
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    tree: &CalcLayoutTree,
) -> Vec<FlexLine> {
    let mut children = input.nodes[index[&parent]]
        .children
        .iter()
        .copied()
        .filter(|child| tree.is_in_flow(*child))
        .collect::<Vec<_>>();
    children.sort_by_key(|child| input.nodes[index[child]].style.order);
    children
        .chunk_by(|left, right| tree.flex_line(*left) == tree.flex_line(*right))
        .map(|items| FlexLine {
            items: items.to_vec(),
        })
        .collect()
}

pub(super) fn has_cross_axis_auto_margin(style: LayoutStyle) -> bool {
    matches!(style.margin.top, LayoutLengthPercentage::Auto)
        || matches!(style.margin.bottom, LayoutLengthPercentage::Auto)
}
