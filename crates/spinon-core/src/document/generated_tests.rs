use super::*;

const HTML: &str = "http://www.w3.org/1999/xhtml";

/// `main` 안에 글과 `b`가 있는 문서입니다.
fn document() -> (HostDocumentSnapshot, [HostNodeHandle; 3]) {
    let mut document = HostDocument::new().unwrap();
    let nodes = [(); 3].map(|()| document.reserve_node_handle().unwrap());
    let [main, text, bold] = nodes;
    let element = |node, name: &str| DocumentOperation::CreateElement {
        node,
        namespace: HTML.to_owned(),
        local_name: name.to_owned(),
    };
    let insert = |parent, node| DocumentOperation::InsertBefore {
        parent,
        node,
        before: None,
    };
    let owner = OwnerId::new(1).unwrap();
    let mut batch = DocumentChangeBatch::new(owner, document.document_revision());
    batch.push(element(main, "main"));
    batch.push(element(bold, "b"));
    let data = DomString::from("글");
    batch.push(DocumentOperation::CreateText { node: text, data });
    batch.push(insert(HostParent::Root, main));
    batch.push(insert(HostParent::Node(main), text));
    batch.push(insert(HostParent::Node(main), bold));
    document.commit(batch).unwrap();
    (document.snapshot(), nodes)
}

#[test]
fn boxes_are_added_around_the_children() {
    let (snapshot, [main, text, bold]) = document();
    let item = |element: HostNodeHandle, place, text| GeneratedBox {
        element: element.id(),
        place,
        text,
        wraps_text: false,
    };
    let copy = snapshot.with_generated_boxes([
        item(main, GeneratedPlace::Before, "앞"),
        item(main, GeneratedPlace::After, ""),
        item(bold, GeneratedPlace::After, "뒤"),
    ]);
    let children = |node| copy.children(node).unwrap().collect::<Vec<_>>();
    let [before, first, second, after] = children(main)[..] else {
        panic!("자식이 넷이어야 한다");
    };
    assert_eq!([first, second], [text, bold]);
    assert_eq!(copy.text_content(main).unwrap(), DomString::from("앞글뒤"));
    assert_eq!(children(after), []);
    for (node, place) in [
        (before, GeneratedPlace::Before),
        (children(before)[0], GeneratedPlace::Before),
        (after, GeneratedPlace::After),
    ] {
        assert_eq!(GeneratedPlace::of(node.id()), Some(place));
        assert_eq!(node.id().originating_element(), main.id());
        assert!(snapshot.node(node).is_none());
        assert!(copy.is_connected(node));
    }
    assert_eq!(GeneratedPlace::of(main.id()), None);
    assert_eq!(main.id().originating_element(), main.id());
    // 원래 문서는 그대로이고 리비전도 같다.
    assert_eq!(snapshot.node_count(), 3);
    assert_eq!(copy.document_revision(), snapshot.document_revision());
    assert_eq!(copy.render_tree_revision(), snapshot.render_tree_revision());
}

#[test]
fn text_can_be_wrapped_in_an_item() {
    let (snapshot, [main, ..]) = document();
    for (place, text) in [(GeneratedPlace::Before, ""), (GeneratedPlace::After, " ")] {
        let copy = snapshot.with_generated_boxes([GeneratedBox {
            element: main.id(),
            place,
            text,
            wraps_text: true,
        }]);
        let only_child = |node| {
            let mut children = copy.children(node).unwrap();
            let first = children.next();
            assert_eq!(children.next(), None);
            first
        };
        let mut around = copy.children(main).unwrap();
        let outer = match place {
            GeneratedPlace::Before => around.next(),
            GeneratedPlace::After => around.last(),
        };
        let item = only_child(outer.unwrap()).unwrap();
        assert_eq!(Some(item.id()), place.item_id(main.id()));
        assert_eq!(GeneratedPlace::of(item.id()), Some(place));
        assert_eq!(item.id().originating_element(), main.id());
        assert_eq!(only_child(item).is_some(), !text.is_empty());
        assert_eq!(copy.text_content(item).unwrap(), DomString::from(text));
    }
}

/// 문서에 없는 요소나 번호가 너무 큰 요소에는 덧붙이지 않는다.
#[test]
fn unknown_elements_get_no_boxes() {
    let (snapshot, _) = document();
    for id in [99, 1 << 60] {
        let copy = snapshot.with_generated_boxes([GeneratedBox {
            element: NodeId::new(id).unwrap(),
            place: GeneratedPlace::Before,
            text: "글",
            wraps_text: false,
        }]);
        assert_eq!(copy, snapshot);
    }
    assert_eq!(
        GeneratedPlace::After.node_id(NodeId::new(1 << 60).unwrap()),
        None
    );
}
