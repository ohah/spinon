use std::collections::BTreeMap;

use super::{
    ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle, NodeId, StyleRenderError,
    unsupported,
};

/// 문서 순회 중 표시되는 요소만 등록합니다. 다른 분기의 상자는 이동하지 않습니다.
#[derive(Default)]
pub(in crate::stacking) struct StickySubtree {
    // 고정 블록은 자신을, 그 아래 요소는 가장 가까운 고정 블록을 가리킵니다.
    roots: BTreeMap<NodeId, NodeId>,
}

impl StickySubtree {
    pub(in crate::stacking) fn visit(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
        style: &ComputedElementStyle,
        styles: &super::BTreeMap<NodeId, &ComputedElementStyle>,
        output: &super::StyleLayoutOutput,
    ) -> Result<(), StyleRenderError> {
        let ancestor = parent.and_then(|id| self.roots.get(&id).copied());
        let is_sticky = style.layout_position == ComputedCssPosition::Sticky;
        let Some(root) = ancestor else {
            if is_sticky {
                self.roots.insert(node, node);
            }
            return Ok(());
        };
        if parent == Some(root) {
            let root_style = styles
                .get(&root)
                .ok_or(StyleRenderError::MissingComputedStyle(root))?;
            validate_block(root, root_style)?;
            let frame = output
                .layout
                .frames
                .get(&root)
                .ok_or(StyleRenderError::MissingLayoutFrame(root))?;
            if frame.width <= 0.0 || frame.height <= 0.0 {
                return Err(StyleRenderError::InvalidFrame(root));
            }
        }
        if !matches!(
            style.layout_position,
            ComputedCssPosition::Static
                | ComputedCssPosition::Relative
                | ComputedCssPosition::Sticky
        ) {
            return Err(unsupported(
                node,
                "position",
                "sticky 자손은 static, relative 또는 sticky만 허용합니다",
            ));
        }
        validate_block(node, style)?;
        self.roots.insert(node, if is_sticky { node } else { root });
        Ok(())
    }

    pub(in crate::stacking) fn root(&self, node: NodeId) -> Option<NodeId> {
        self.roots.get(&node).copied()
    }
}

fn validate_block(node: NodeId, style: &ComputedElementStyle) -> Result<(), StyleRenderError> {
    if !matches!(
        style.properties.get("display").map(String::as_str),
        Some("block" | "flow-root")
    ) {
        return Err(unsupported(
            node,
            "display",
            "sticky 하위 트리에는 블록만 허용합니다",
        ));
    }
    for (property, value) in [
        ("overflow-x", style.layout_overflow_x),
        ("overflow-y", style.layout_overflow_y),
    ] {
        let scrollable = style.layout_position != ComputedCssPosition::Sticky
            && matches!(
                value,
                Some(ComputedCssOverflow::Auto | ComputedCssOverflow::Scroll)
            );
        if !scrollable
            && !matches!(
                value,
                Some(ComputedCssOverflow::Visible | ComputedCssOverflow::Clip)
            )
        {
            return Err(unsupported(
                node,
                property,
                "고정 블록 자체의 스크롤과 하위 트리의 hidden은 지원하지 않습니다",
            ));
        }
    }
    Ok(())
}
