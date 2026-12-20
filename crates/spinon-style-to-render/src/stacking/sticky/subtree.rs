use std::collections::BTreeSet;

use super::{
    ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle, NodeId, StyleRenderError,
    unsupported,
};

/// 문서 순회 중 표시되는 요소만 등록합니다. 다른 분기의 상자는 이동하지 않습니다.
#[derive(Default)]
pub(in crate::stacking) struct StickySubtree {
    root: Option<NodeId>,
    descendants: BTreeSet<NodeId>,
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
        if style.layout_position == ComputedCssPosition::Sticky {
            if self.root.is_some() {
                return Err(unsupported(
                    node,
                    "position",
                    "multiple sticky boxes are outside C12.5",
                ));
            }
            self.root = Some(node);
            return Ok(());
        }
        let (Some(root), Some(parent)) = (self.root, parent) else {
            return Ok(());
        };
        if parent != root && !self.descendants.contains(&parent) {
            return Ok(());
        }
        if self.descendants.is_empty() {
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
            ComputedCssPosition::Static | ComputedCssPosition::Relative
        ) {
            return Err(unsupported(
                node,
                "position",
                "sticky 자손은 static 또는 relative만 허용합니다",
            ));
        }
        validate_block(node, style)?;
        self.descendants.insert(node);
        Ok(())
    }

    pub(in crate::stacking) fn ancestor(&self, node: NodeId) -> Option<NodeId> {
        self.root.filter(|_| self.descendants.contains(&node))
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
        if !matches!(
            value,
            Some(ComputedCssOverflow::Visible | ComputedCssOverflow::Clip)
        ) {
            return Err(unsupported(
                node,
                property,
                "sticky 하위 트리에서 별도 스크롤은 지원하지 않습니다",
            ));
        }
    }
    Ok(())
}
