use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_core::HostNodeKind;
use spinon_layout::LayoutOutput;
use spinon_style::{ComputedElementStyle, ComputedStyleProfile};
use spinon_style_to_layout::StyleLayoutOutput;

/// 기본 HTML 화면에서 한 번에 그리는 부분입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootHtmlPaintStep {
    /// 상자의 배경과 테두리. 글자를 감싼 이름 없는 상자는 첫 텍스트 노드가 가리킵니다.
    Box(NodeId),
    /// 요소에 직접 놓인 글자나 이미지. 블록과 섞인 글자는 첫 텍스트 노드가 가리킵니다.
    Content(NodeId),
}

/// 배경과 내용을 그리는 순서를 구합니다.
///
/// [CSS 2 부록 E](https://www.w3.org/TR/CSS2/zindex.html#painting-order)에 따라 블록의 배경을
/// 모두 그린 뒤 글자와 이미지를 그립니다. Flex와 Grid의 항목은 이 내용 단계에서
/// 자손까지 한꺼번에 그립니다. 이 화면은 `position`과 `float`를 받지 않습니다.
pub fn root_html_paint_steps(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
) -> Result<Vec<RootHtmlPaintStep>, StyleRenderError> {
    if output.computed_styles.profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Err(StyleRenderError::UnsupportedRuntimeProfile);
    }
    let styles = crate::adapter::indexed_styles(&output.computed_styles)?;
    from_styles(document, root, &styles, &output.layout)
}

enum Pending {
    Content(NodeId),
    /// 자손의 배경과 내용을 다른 상자와 섞지 않는 항목
    Item(HostNodeHandle),
}

pub(super) fn from_styles(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    layout: &LayoutOutput,
) -> Result<Vec<RootHtmlPaintStep>, StyleRenderError> {
    let text_blocks = super::text_block_frames(layout);
    let mut steps = Vec::new();
    let mut pending = vec![Pending::Item(root)];
    while let Some(next) = pending.pop() {
        let item = match next {
            Pending::Content(node) => {
                steps.push(RootHtmlPaintStep::Content(node));
                continue;
            }
            Pending::Item(item) => item,
        };
        let mut contents = Vec::new();
        let mut flow = vec![item];
        while let Some(handle) = flow.pop() {
            let id = handle.id();
            let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
            if matches!(node.kind(), HostNodeKind::Text(_)) {
                if handle == item || text_blocks.contains_key(&id) {
                    steps.push(RootHtmlPaintStep::Box(id));
                }
                contents.push(Pending::Content(id));
                continue;
            }
            let display = styles
                .get(&id)
                .ok_or(StyleRenderError::MissingComputedStyle(id))?
                .properties
                .get("display")
                .map(String::as_str);
            if display == Some("none") {
                continue;
            }
            if matches!(display, Some("block" | "flex" | "grid")) {
                steps.push(RootHtmlPaintStep::Box(id));
            }
            contents.push(Pending::Content(id));
            let is_element = |child: &HostNodeHandle| {
                document
                    .node(*child)
                    .is_some_and(|node| matches!(node.kind(), HostNodeKind::Element(_)))
            };
            let mut children: Vec<_> = document.children(handle).into_iter().flatten().collect();
            match display {
                Some("flex") => {
                    // 배치하지 않은 공백 텍스트에는 순서가 없다.
                    children.retain(|child| layout.flex_paint_order.contains_key(&child.id()));
                    children.sort_by_key(|child| layout.flex_paint_order[&child.id()]);
                    contents.extend(children.into_iter().map(Pending::Item));
                }
                Some("grid") => {
                    children.retain(is_element);
                    contents.extend(children.into_iter().map(Pending::Item));
                }
                _ => flow.extend(children.into_iter().rev()),
            }
        }
        pending.extend(contents.into_iter().rev());
    }
    Ok(steps)
}
