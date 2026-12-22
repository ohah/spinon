use super::{
    BTreeMap, HTML_NAMESPACE, HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent,
    LayoutDisplay, LayoutStyle, NodeId,
};
use spinon_layout::LayoutDimension;

/// 한 문단의 내재 크기를 지원할 때 레이아웃에 넘길 너비를 반환한다.
/// 높이 키워드는 그대로 둔다. 자동 높이로 바꾸면 Flex의 늘림 정렬이 적용된다.
pub(super) fn paragraph_width_for_intrinsic_size(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    style: LayoutStyle,
    styles: &BTreeMap<NodeId, LayoutStyle>,
) -> Option<LayoutDimension> {
    use LayoutDimension::{Auto, FitContent, MaxContent, MinContent};
    let HostNodeKind::Element(element) = snapshot.node(handle)?.kind() else {
        return None;
    };
    if element.namespace() != HTML_NAMESPACE || style.display != LayoutDisplay::Block {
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
        _ if matches!(style.height, MinContent | MaxContent | FitContent) => style.width,
        _ => return None,
    };
    single_text_flow(snapshot, handle, styles).then_some(width)
}

/// 태그 종류와 중첩 깊이는 문단 수집기가 검사한다. 여기서는 보이는 블록 자식과
/// 접히는 공백만 있는 문단을 제외한다. 인라인 경계가 줄바꿈 기회를 추가하지 않는다.
fn single_text_flow(
    snapshot: &HostDocumentSnapshot,
    owner: HostNodeHandle,
    styles: &BTreeMap<NodeId, LayoutStyle>,
) -> bool {
    let mut pending = Vec::new();
    let mut visible = false;
    let mut current = owner;
    loop {
        let Some(children) = snapshot.children(current) else {
            return false;
        };
        for child in children {
            match snapshot.node(child).map(|n| n.kind()) {
                Some(HostNodeKind::Text(text)) => {
                    visible |= !text.is_only_collapsible_html_whitespace();
                }
                Some(HostNodeKind::Element(_)) => {
                    match styles.get(&child.id()).map(|s| s.display) {
                        Some(LayoutDisplay::Inline) => pending.push(child),
                        Some(LayoutDisplay::None) => {}
                        _ => return false,
                    }
                }
                None => return false,
            }
        }
        let Some(next) = pending.pop() else {
            return visible;
        };
        current = next;
    }
}
