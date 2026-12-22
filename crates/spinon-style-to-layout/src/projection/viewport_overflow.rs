use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId};
use spinon_style::{ComputedCssOverflow, ComputedElementStyle};

use super::HTML_NAMESPACE;

/// `html`의 overflow와, `html`이 `visible`일 때 `body`의 overflow는 화면에 적용된다.
/// 이 요소들은 자기 상자에서 내용을 자르지 않고, 크기와 여백 겹침도 `visible`처럼 계산한다.
/// <https://drafts.csswg.org/css-overflow-3/#overflow-propagation>
pub fn overflow_applies_to_viewport(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    root_style: &ComputedElementStyle,
    node: NodeId,
) -> bool {
    let named = |handle: HostNodeHandle, name: &str| {
        document.node(handle).is_some_and(|node| {
            matches!(node.kind(), HostNodeKind::Element(element)
                if element.namespace() == HTML_NAMESPACE && element.local_name() == name)
        })
    };
    if !named(root, "html") {
        return false;
    }
    if node == root.id() {
        return true;
    }
    [root_style.layout_overflow_x, root_style.layout_overflow_y]
        .iter()
        .all(|overflow| *overflow == Some(ComputedCssOverflow::Visible))
        && document
            .children(root)
            .into_iter()
            .flatten()
            .find(|child| named(*child, "body"))
            .is_some_and(|body| body.id() == node)
}
