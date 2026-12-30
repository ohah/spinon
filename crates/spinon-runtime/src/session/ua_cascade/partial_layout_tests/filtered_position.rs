use super::*;

const PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>
body { margin:0; font-family:Ahem }
div { display:block; width:40px; height:18px }
div:nth-child(2 of .pick, #absent) { width:72px }
#b, #c, #d { width:40px }
div:nth-last-child(2 of .pick) { height:28px }
div:nth-child(odd of :where(.pick)) { margin-left:6px }
</style></head><body><div id="a" class="pick"></div>text<span></span><div id="b"></div><div id="c" class="pick"></div><div id="d" class="pick"></div><div id="e" class="pick"></div></body></html>"#;

const AHEM: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/resources/c15/Ahem.ttf"
));

#[test]
fn filtered_child_positions_follow_sibling_changes_in_queries_and_layout() {
    let mut doc = HostDocumentBridge::new_with_root_html(PAGE).unwrap();
    let cells = divs(&doc);
    assert_eq!(cells.len(), 5);
    let (warm, _observed) = worker(false);
    warm.handle()
        .install_graph_font("Ahem".into(), AHEM.to_vec());
    let mut previous = "acde";
    for (picks, first, last, odd) in [
        ("acde", "c", "d", "ad"),
        ("abcde", "b", "d", "ace"),
        ("abcd", "b", "c", "ac"),
        ("", "", "", ""),
        ("acde", "c", "d", "ad"),
    ] {
        let changes: Vec<_> = ('a'..='e')
            .zip(&cells)
            .filter(|(id, _)| picks.contains(*id) != previous.contains(*id))
            .map(|(id, &node)| DocumentBatchOperation::SetAttribute {
                node,
                name: "class".into(),
                value: if picks.contains(id) { "pick" } else { "" }
                    .encode_utf16()
                    .collect(),
            })
            .collect();
        if !changes.is_empty() {
            doc.commit(&changes).unwrap();
        }
        previous = picks;
        let query = |selector| {
            let matches = spinon_style::query_dom(
                doc.snapshot(),
                None,
                spinon_style::DomQuery::All,
                selector,
            )
            .unwrap();
            matches
                .into_iter()
                .map(|handle| {
                    ('a'..='e')
                        .zip(&cells)
                        .find(|(_, node)| doc.handle(**node) == Some(handle))
                        .expect("검색 결과는 입력의 다섯 div 중 하나입니다")
                        .0
                })
                .collect::<String>()
        };
        assert_eq!(query("div:nth-child(2 of .pick, #absent)"), first);
        assert_eq!(query("div:nth-last-child(2 of .pick)"), last);
        assert_eq!(query("div:nth-child(odd of :where(.pick))"), odd);
        let result = publish(&warm, &doc, 320.);
        let (fresh, _stats) = worker(true);
        fresh
            .handle()
            .install_graph_font("Ahem".into(), AHEM.to_vec());
        assert_eq!(result.frames, publish(&fresh, &doc, 320.).frames);
        let boxes: Vec<_> = cells
            .iter()
            .map(|node| {
                let id = doc.handle(*node).unwrap().id().get();
                let frame = result.frames.iter().find(|f| f.node_id == id).unwrap();
                [frame.x, frame.width, frame.height]
            })
            .collect();
        eprintln!("picks={picks:?} first={first} last={last} odd={odd} boxes={boxes:?}");
        for (id, frame) in ('a'..='e').zip(boxes) {
            assert_eq!(
                frame,
                [
                    if odd.contains(id) { 6. } else { 0. },
                    if first.contains(id) { 72. } else { 40. },
                    if last.contains(id) { 28. } else { 18. },
                ],
                "picks={picks:?} id={id}"
            );
        }
    }
}
