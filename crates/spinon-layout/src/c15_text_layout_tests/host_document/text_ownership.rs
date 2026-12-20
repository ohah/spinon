use super::*;
use crate::{LayoutError, TextFlowItem, TextParagraphInput};

fn collect_paragraph(
    snapshot: &spinon_core::HostDocumentSnapshot,
    root: HostNodeHandle,
    paragraph: HostNodeHandle,
    span: HostNodeHandle,
    hidden: HostNodeHandle,
    display: LayoutDisplay,
) -> Result<LayoutInput, LayoutError> {
    let (mut styles, paragraph_styles) = text_styles(root, paragraph, span, hidden);
    styles.get_mut(&span.id()).unwrap().display = display;

    LayoutInput::from_host_document_with_text_paragraphs(
        snapshot,
        root,
        Viewport {
            width: 100.,
            height: 80.,
        },
        &styles,
        &paragraph_styles,
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    )
}

#[test]
fn unsupported_direct_children_report_the_paragraph_owner() {
    let (document, root, paragraph, span, hidden, _) = host_text_fixture();
    let snapshot = document.snapshot();
    for display in [LayoutDisplay::Flex, LayoutDisplay::FlowRoot] {
        let result = collect_paragraph(&snapshot, root, paragraph, span, hidden, display);
        assert!(
            matches!(result,Err(LayoutError::UnsupportedTextParagraph {node,..}) if node == paragraph.id()),
            "{display:?}"
        );
    }
}

#[test]
fn direct_block_and_grid_children_keep_their_own_text_out_of_the_parent() {
    for display in [LayoutDisplay::Block, LayoutDisplay::Grid] {
        let (mut document, root, paragraph, span, hidden, before) = host_text_fixture();
        let collect = |snapshot: &spinon_core::HostDocumentSnapshot| {
            collect_paragraph(snapshot, root, paragraph, span, hidden, display)
        };
        let original = document.snapshot();
        let text = original.children(span).unwrap().next().unwrap();
        let after = original.next_sibling(span).unwrap();
        assert_eq!(
            collect(&original).unwrap_err(),
            LayoutError::UnsupportedTextNode(text.id()),
            "{display:?}"
        );

        // 자식의 텍스트만 분리하면 앞뒤 단락과 독립된 레이아웃 자식이 남는다.
        let mut batch =
            DocumentChangeBatch::new(OwnerId::new(1).unwrap(), document.document_revision());
        batch.push(DocumentOperation::RemoveChild {
            parent: HostParent::Node(span),
            node: text,
        });
        document.commit(batch).unwrap();
        let updated = document.snapshot();
        assert!(!updated.is_connected(text));
        assert!(original.is_connected(text));
        let input = collect(&updated).unwrap();
        let owner = input
            .nodes()
            .iter()
            .find(|n| n.id == paragraph.id())
            .unwrap();
        assert_eq!(owner.children, [span.id()]);
        let TextParagraphInput::Flow(flow) = &input.text_paragraphs[&paragraph.id()] else {
            panic!("{display:?} 자식 앞뒤의 단락이 분리되어야 합니다");
        };
        assert_eq!(flow.owner, paragraph.id());
        let [
            TextFlowItem::Paragraph(left),
            TextFlowItem::Block(child),
            TextFlowItem::Paragraph(right),
        ] = flow.items.as_slice()
        else {
            panic!("{display:?} 자식이 두 단락 사이에 한 번 있어야 합니다");
        };
        assert_eq!(*child, span.id());
        for (part, source) in [(left, before), (right, after)] {
            assert_eq!(part.node, paragraph.id());
            assert_eq!(part.sources.len(), 1);
            assert_eq!(part.sources[0].node, source.id());
            assert_eq!(part.sources[0].text, "X");
            assert!(part.sources[0].inline_ancestors.is_empty());
        }
        assert_eq!(
            collect(&original).unwrap_err(),
            LayoutError::UnsupportedTextNode(text.id())
        );
    }
}
