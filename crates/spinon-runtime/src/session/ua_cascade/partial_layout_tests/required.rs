use super::*;
use spinon_core::HostNodeKind;

const PAGE: &str = r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body {margin:0}
input {display:block;width:60px;height:30px}
.marker {width:10px;height:10px}
input:optional ~ .marker {width:40px}
input:required ~ .marker {width:72px}
</style></head><body><input type="text"><div class="marker"></div></body></html>"#;

#[test]
fn required_updates_queries_and_sibling_width_after_attribute_changes() {
    let mut doc = HostDocumentBridge::new_with_parsed_root_html(
        crate::root_html::ParsedRootHtml::parse(PAGE).unwrap(),
        true,
    )
    .unwrap();
    let base = doc.snapshot();
    let node = (1..=doc.node_count() as i32)
        .find(|&id| {
            matches!(base.node(doc.handle(id).unwrap()).unwrap().kind(),
            HostNodeKind::Element(e) if e.local_name()=="input")
        })
        .unwrap();
    let sibling = doc.handle(divs(&doc)[0]).unwrap();
    let (warm, _stats) = worker(false);
    for (stage, value) in [None, Some("false"), None, Some(""), None]
        .into_iter()
        .enumerate()
    {
        if stage > 0 {
            let name = "required".into();
            let op = match value {
                Some(s) => DocumentBatchOperation::SetAttribute {
                    node,
                    name,
                    value: s.encode_utf16().collect(),
                },
                None => DocumentBatchOperation::RemoveAttribute { node, name },
            };
            // 문서 앱의 입력은 렌더러 소유다. 직접 쓰기는 실패하고 문서도 그대로여야 한다.
            let before = doc.snapshot();
            assert!(doc.commit(std::slice::from_ref(&op)).is_err());
            assert_eq!(doc.snapshot(), before);
            doc.commit_renderer(&[op]).unwrap();
        }
        for (selector, applies) in [
            ("input:required ~ .marker", value.is_some()),
            ("input:optional ~ .marker", value.is_none()),
        ] {
            let found = spinon_style::query_dom(
                doc.snapshot(),
                None,
                spinon_style::DomQuery::All,
                selector,
            )
            .unwrap();
            assert_eq!(
                found.as_slice(),
                applies.then_some(sibling).as_slice(),
                "{stage} {selector}"
            );
        }
        let result = publish(&warm, &doc, 320.);
        let (cold, _stats) = worker(true);
        assert_eq!(result.frames, publish(&cold, &doc, 320.).frames);
        let frame = result
            .frames
            .iter()
            .find(|f| f.node_id == sibling.id().get())
            .unwrap();
        assert_eq!(
            frame.width,
            if value.is_some() { 72. } else { 40. },
            "단계 {stage}"
        );
    }
}
