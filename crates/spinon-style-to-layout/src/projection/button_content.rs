use spinon_layout::{AlignmentSafety, ContentAlignmentPosition, LayoutAlignContent};

use super::{HTML_NAMESPACE, HostNodeKind, LayoutDisplay, LayoutStyle};

/// 블록으로 배치한 버튼은 내용이 더 낮을 때 안쪽을 세로 가운데에 놓는다. 내용이 넘치면
/// 위에서 시작한다. Flex와 Grid 버튼은 컨테이너에 지정한 정렬을 따른다.
/// <https://html.spec.whatwg.org/multipage/rendering.html#form-controls>
pub(super) fn alignment(node: &HostNodeKind, style: LayoutStyle) -> Option<LayoutAlignContent> {
    let HostNodeKind::Element(element) = node else {
        return None;
    };
    (element.namespace() == HTML_NAMESPACE
        && element.local_name() == "button"
        && style.display == LayoutDisplay::Block)
        .then_some(LayoutAlignContent::Position {
            position: ContentAlignmentPosition::Center,
            safety: Some(AlignmentSafety::Safe),
        })
}
