use super::*;

#[test]
fn fixed_implicit_tracks_match_explicit_cells_after_reflow() {
    let mut doc = HostDocumentBridge::new_with_root_html(GRID_INPUT).unwrap();
    let ids = divs(&doc);
    let (warm, _seen) = worker(false);
    for (grid, col, row, x, y, w, h) in [
        (
            "grid-auto-flow:column;grid-auto-columns:40px 224px;grid-auto-rows:208px",
            "auto",
            "auto",
            48.,
            0.,
            192.,
            176.,
        ),
        (
            "grid-template-columns:80px 184px;grid-auto-columns:120px;grid-auto-rows:168px",
            "auto",
            "auto",
            88.,
            0.,
            152.,
            136.,
        ),
        (
            "grid-template-columns:40px 224px;grid-auto-rows:40px 208px",
            "2",
            "2",
            48.,
            48.,
            192.,
            176.,
        ),
        (
            "grid-template-columns:40px;grid-template-rows:208px;grid-auto-columns:224px",
            "2/3",
            "1",
            48.,
            0.,
            192.,
            176.,
        ),
        (
            "grid-template-columns:40px 224px;grid-template-rows:208px;grid-auto-columns:88px 184px",
            "-4/-3",
            "1",
            0.,
            0.,
            152.,
            176.,
        ),
        (
            "grid-template-columns:40px 108px 108px;grid-auto-columns:20px;grid-auto-rows:208px",
            "span 2",
            "auto",
            48.,
            0.,
            192.,
            176.,
        ),
        (
            "grid-template-columns:224px;grid-auto-columns:30px;grid-auto-rows:40px 208px",
            "auto",
            "auto",
            0.,
            48.,
            192.,
            176.,
        ),
        (
            "grid-template-columns:40px 224px;grid-template-rows:208px;grid-auto-rows:auto;grid-auto-columns:1fr",
            "2",
            "1",
            48.,
            0.,
            192.,
            176.,
        ),
        (
            "grid-auto-flow:column;grid-auto-columns:40px 224px;grid-auto-rows:208px",
            "auto",
            "auto",
            48.,
            0.,
            192.,
            176.,
        ),
    ] {
        change(
            &mut doc,
            ids[0],
            &format!("grid-template-columns:none;grid-template-rows:none;{grid}"),
        );
        change(
            &mut doc,
            ids[2],
            &format!("grid-column:{col};grid-row:{row}"),
        );
        let layout = publish(&warm, &doc, 320.);
        let (cold, _control) = worker(true);
        let fresh = publish(&cold, &doc, 320.);
        assert_eq!(layout.frames, fresh.frames, "{grid}");
        assert_eq!(layout.used_box_edges, fresh.used_box_edges);
        let rect = |index: usize| {
            let id = doc.handle(ids[index]).unwrap().id().get();
            let f = layout.frames.iter().find(|f| f.node_id == id).unwrap();
            (f.x, f.y, f.width, f.height)
        };
        assert_eq!(rect(2), (x, y, w + 32., h + 32.), "{grid}");
        assert_eq!(rect(3), (x + 16., y + 16., w / 4., h));
        assert_eq!(rect(4), (x + 16., y + 16. + h, w / 4., h / 2.));
        assert_eq!(rect(5), (x + 16., y + 16. + 1.5 * h, 8., 220.));
        assert_eq!(rect(6).2, if w >= 160. && h >= 160. { 72. } else { 35. });
    }
}

#[test]
fn implicit_grid_keeps_unresolved_axes_out_of_queries() {
    for (columns, rows, col, row) in [
        ("auto", "208px", "auto", "auto"),
        ("80px", "auto", "auto", "auto"),
        ("80px 1fr", "208px", "auto", "auto"),
        ("80px 50%", "208px", "auto", "auto"),
        ("80px", "40px max-content", "auto", "auto"),
        ("80px", "208px", "3/1", "1"),
        ("80px", "208px", "-2/2", "1"),
        ("80px", "208px", "start/3", "1"),
        ("80px", "208px", "span start/3", "1"),
        ("80px", "208px", "span 2/span 1", "1"),
        ("80px", "208px", "span 10001", "1"),
        ("80px", "208px", "-10002/1", "1"),
        ("80px", "208px", "10001", "1"),
        ("80px", "208px", "1/span 2147483647", "1"),
    ] {
        let mut doc = HostDocumentBridge::new_with_root_html(GRID_INPUT).unwrap();
        let ids = divs(&doc);
        change(
            &mut doc,
            ids[0],
            &format!("grid-auto-columns:{columns};grid-auto-rows:{rows}"),
        );
        change(
            &mut doc,
            ids[2],
            &format!("grid-column:{col};grid-row:{row}"),
        );
        let (warm, _seen) = worker(false);
        let handle = warm.handle();
        handle
            .set_environment(320., 480., 1., CssMediaEnvironment::MOBILE)
            .unwrap();
        handle
            .register_document_snapshot(Arc::new(doc.snapshot()))
            .unwrap();
        let result = handle.wait_for_layout_snapshot(Duration::from_secs(8));
        assert!(result.completed.is_none(), "{columns} {rows} {col} {row}");
        let failure = result.error.unwrap();
        assert_eq!(failure.code, "unsupported_computed_value");
        assert!(
            failure
                .property
                .as_deref()
                .is_some_and(|m| m.starts_with("container-type:")),
            "{columns} {rows} {col} {row} {failure:?}"
        );
    }
}
