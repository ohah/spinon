use super::{
    BTreeMap, HTML_NAMESPACE, HostDocumentSnapshot, HostNodeHandle, HostNodeKind, HostParent,
    LayoutDisplay, LayoutStyle, NodeId,
};
use spinon_layout::LayoutDimension;

/// 내용으로 블록 상자의 크기를 정할 수 있을 때 레이아웃에 넘길 너비를 반환한다.
/// 높이 키워드는 그대로 둔다. 자동 높이로 바꾸면 Flex의 늘림 정렬이 적용된다.
pub(super) fn width_for_intrinsic_size(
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
        || has_own_intrinsic_size(element.local_name())
        || !lays_out_boxes(style.display)
    {
        return None;
    }
    let display_of_parent = |handle| {
        let HostParent::Node(parent) = snapshot.parent(handle)? else {
            return None;
        };
        Some((parent, styles.get(&parent.id())?.display))
    };
    let (mut owner, parent_display) = display_of_parent(handle)?;
    let mut display = parent_display;
    // 인라인 요소에 담긴 상자는 그 요소를 담은 블록에 놓인다.
    while display == LayoutDisplay::Inline {
        (owner, display) = display_of_parent(owner)?;
    }
    if !lays_out_boxes(display) {
        return None;
    }
    let width = match style.width {
        Auto if element.local_name() == "button" && parent_display == LayoutDisplay::Block => {
            FitContent
        }
        MinContent | MaxContent | FitContent => style.width,
        _ if matches!(style.height, MinContent | MaxContent | FitContent) => style.width,
        _ => return None,
    };
    content_is_measurable(snapshot, handle, styles).then_some(width)
}

fn lays_out_boxes(display: LayoutDisplay) -> bool {
    matches!(
        display,
        LayoutDisplay::Block | LayoutDisplay::Flex | LayoutDisplay::Grid
    )
}

/// 보이는 자손의 너비를 모두 잴 수 있는지 확인한다. 태그 종류와 인라인 중첩 깊이는
/// 문단 수집기가 따로 검사한다.
fn content_is_measurable(
    snapshot: &HostDocumentSnapshot,
    owner: HostNodeHandle,
    styles: &BTreeMap<NodeId, LayoutStyle>,
) -> bool {
    let mut pending = vec![owner];
    while let Some(parent) = pending.pop() {
        let Some(children) = snapshot.children(parent) else {
            return false;
        };
        for child in children {
            let Some(node) = snapshot.node(child) else {
                return false;
            };
            let HostNodeKind::Element(element) = node.kind() else {
                continue;
            };
            let Some(style) = styles.get(&child.id()) else {
                return false;
            };
            if style.display == LayoutDisplay::None {
                continue;
            }
            if element.namespace() != HTML_NAMESPACE || has_own_intrinsic_size(element.local_name())
            {
                return false;
            }
            if element.local_name() == "img" {
                continue;
            }
            pending.push(child);
        }
    }
    true
}

/// 내용을 배치하지 않고 자체 크기를 가지는 요소다.
fn has_own_intrinsic_size(local_name: &str) -> bool {
    matches!(
        local_name,
        "audio"
            | "canvas"
            | "embed"
            | "iframe"
            | "input"
            | "meter"
            | "object"
            | "progress"
            | "select"
            | "textarea"
            | "video"
    )
}
