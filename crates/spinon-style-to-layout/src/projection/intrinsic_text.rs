use super::{
    BTreeMap, HTML_NAMESPACE, HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent,
    LayoutDisplay, LayoutStyle, NodeId,
};
use spinon_layout::LayoutDimension;

/// 기본 HTML의 직접 텍스트만 측정한다. 복합 내용은 아직 한 문단으로 취급할 수 없다.
pub(super) fn project_width(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    style: LayoutStyle,
    styles: &BTreeMap<NodeId, LayoutStyle>,
) -> Option<LayoutDimension> {
    use LayoutDimension::{Auto, FitContent, MaxContent, MinContent};
    let HostNodeKind::Element(element) = snapshot.node(handle)?.kind() else {
        return None;
    };
    if element.namespace() != HTML_NAMESPACE
        || style.display != LayoutDisplay::Block
        || matches!(style.height, MinContent | MaxContent | FitContent)
    {
        return None;
    }
    let HostParent::Node(parent) = snapshot.parent(handle)? else {
        return None;
    };
    let owner = styles.get(&parent.id())?.display;
    if !matches!(owner, LayoutDisplay::Block | LayoutDisplay::Flex) {
        return None;
    }
    let width = match style.width {
        Auto if element.local_name() == "button" && owner == LayoutDisplay::Block => FitContent,
        MinContent | MaxContent | FitContent => style.width,
        _ => return None,
    };
    let mut visible = false;
    for child in snapshot.children(handle)? {
        let HostNodeKind::Text(text) = snapshot.node(child)?.kind() else {
            return None;
        };
        visible |= !text.is_only_collapsible_html_whitespace();
    }
    visible.then_some(width)
}
