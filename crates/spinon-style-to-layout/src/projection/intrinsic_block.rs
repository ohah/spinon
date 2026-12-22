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
        || !matches!(style.display, LayoutDisplay::Block | LayoutDisplay::Flex)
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
        _ if matches!(style.height, MinContent | MaxContent | FitContent) => style.width,
        _ => return None,
    };
    content_is_measurable(snapshot, (handle, style.display), styles).then_some(width)
}

/// 보이는 자손의 너비를 모두 잴 수 있는지 확인한다. 태그 종류와 인라인 중첩 깊이는
/// 문단 수집기가 따로 검사한다.
fn content_is_measurable(
    snapshot: &HostDocumentSnapshot,
    owner: (HostNodeHandle, LayoutDisplay),
    styles: &BTreeMap<NodeId, LayoutStyle>,
) -> bool {
    let mut pending = vec![owner];
    while let Some((parent, parent_display)) = pending.pop() {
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
                // Grid 항목은 부모에 더하는 너비와 줄어들 수 있는 최소 너비가 다르다.
                if !matches!(parent_display, LayoutDisplay::Block | LayoutDisplay::Flex)
                    && [style.width, style.min_width, style.max_width]
                        .into_iter()
                        .any(depends_on_percentage)
                {
                    return false;
                }
                continue;
            }
            pending.push((child, style.display));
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

fn depends_on_percentage(value: LayoutDimension) -> bool {
    matches!(
        value,
        LayoutDimension::Percent(_) | LayoutDimension::Calc(_)
    )
}
