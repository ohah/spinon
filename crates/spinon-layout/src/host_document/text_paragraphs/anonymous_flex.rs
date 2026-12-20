use super::{
    HostNodeHandle, HostNodeKind, LayoutDisplay, LayoutError, ParagraphInput,
    ParagraphSourceCollector, ParagraphStyle, WhiteSpaceMode, collect_hidden_layout_nodes,
};

/// 보이는 요소 사이의 텍스트를 모은다. 원본 텍스트 노드를 그대로 두고,
/// 접히지 않는 첫 글자를 가진 노드의 ID를 배치와 그리기에서만 사용한다.
pub(super) fn collect(
    collector: &mut ParagraphSourceCollector<'_>,
    owner: HostNodeHandle,
    style: &ParagraphStyle,
) -> Result<Vec<ParagraphInput>, LayoutError> {
    if !matches!(
        style.white_space,
        WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap
    ) {
        return Err(LayoutError::UnsupportedTextParagraph {
            node: owner.id(),
            reason: "익명 Flex 텍스트는 접히는 공백만 지원합니다",
        });
    }
    let snapshot = collector.snapshot;
    let children = snapshot
        .children(owner)
        .ok_or(LayoutError::InvalidHostDocumentRoot(owner.id()))?;
    let mut items = Vec::new();
    let mut sources = Vec::new();
    let mut anchor = None;
    for child in children.map(Some).chain([None]) {
        if let Some(child) = child {
            let node = snapshot
                .node(child)
                .ok_or(LayoutError::InvalidHostDocumentRoot(child.id()))?;
            if let HostNodeKind::Text(text) = node.kind() {
                if !text.is_only_collapsible_html_whitespace() {
                    anchor.get_or_insert(child.id());
                }
                collector.push_text(child, Vec::new(), &mut sources)?;
                continue;
            }
            let child_style = collector
                .styles
                .get(&child.id())
                .ok_or(LayoutError::MissingStyle(child.id()))?;
            if child_style.display == LayoutDisplay::None {
                collect_hidden_layout_nodes(
                    snapshot,
                    child,
                    collector.styles,
                    collector.excluded_layout_nodes,
                )?;
                continue;
            }
        }
        if let Some(node) = anchor.take() {
            items.push(ParagraphInput {
                node,
                sources: std::mem::take(&mut sources),
                style: style.clone(),
                inline_styles: Default::default(),
                inline_run_styles: Default::default(),
            });
        } else {
            sources.clear();
        }
    }
    Ok(items)
}
