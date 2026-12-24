use super::{
    HostNodeHandle, HostNodeKind, LayoutDisplay, LayoutError, ParagraphInput,
    ParagraphSourceCollector, ParagraphStyle, collect_hidden_layout_nodes,
};

/// 보이는 요소 사이의 텍스트와 `br`을 모은다. 원본 텍스트 노드를 그대로 두고,
/// 접히지 않는 첫 글자를 가진 노드의 ID를 배치와 그리기에서만 사용한다.
pub(super) fn collect(
    collector: &mut ParagraphSourceCollector<'_>,
    owner: HostNodeHandle,
    style: &ParagraphStyle,
) -> Result<Vec<ParagraphInput>, LayoutError> {
    let snapshot = collector.snapshot;
    let children = snapshot
        .children(owner)
        .ok_or(LayoutError::InvalidHostDocumentRoot(owner.id()))?;
    let mut items = Vec::new();
    let mut sources = Vec::new();
    let mut anchor = None;
    let mut line_break = None;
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
            let is_line_break = matches!(node.kind(), HostNodeKind::Element(element)
                if collector.is_line_break(element));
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
            if is_line_break {
                // 줄바꿈은 글자처럼 앞뒤의 글자와 한 상자에 들어간다. 글자가 없으면 상자를 대표한다.
                line_break.get_or_insert(child.id());
                collector.push_line_break(child.id(), Vec::new(), &mut sources);
                continue;
            }
        }
        if let Some(node) = anchor.take().or(line_break.take()) {
            line_break = None;
            items.push(ParagraphInput {
                node,
                sources: std::mem::take(&mut sources),
                style: style.clone(),
                boxes: Default::default(),
                vertical_aligns: Default::default(),
                inline_styles: Default::default(),
                inline_run_styles: Default::default(),
            });
        } else {
            sources.clear();
        }
    }
    Ok(items)
}
