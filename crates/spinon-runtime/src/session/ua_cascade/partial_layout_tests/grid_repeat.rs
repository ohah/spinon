use super::*;

#[test]
fn repeated_fixed_tracks_match_flattened_grid_and_fresh_placement() {
    let mut doc = HostDocumentBridge::new_with_root_html(GRID_INPUT).unwrap();
    let ids = divs(&doc);
    let (warm, _seen) = worker(false);
    for (columns, rows, col, row, flat_columns, flat_rows, x, w, h) in [
        (
            "40px repeat(2,108px)",
            "repeat(2,100px)",
            "2/-1",
            "1/-1",
            "40px 108px 108px",
            "100px 100px",
            48.,
            192.,
            176.,
        ),
        (
            "80px repeat(2,88px)",
            "repeat(2,80px)",
            "-3/span 2",
            "span 2/-1",
            "80px 88px 88px",
            "80px 80px",
            88.,
            152.,
            136.,
        ),
        (
            "repeat(2,40px 84px)",
            "repeat(2,100px)",
            "-3/-1",
            "1/span 2",
            "40px 84px 40px 84px",
            "100px 100px",
            140.,
            100.,
            176.,
        ),
        (
            "repeat(2,40px) 84px repeat(2,38px)",
            "repeat(2,80px)",
            "3/-1",
            "1/-1",
            "40px 40px 84px 38px 38px",
            "80px 80px",
            96.,
            144.,
            136.,
        ),
        (
            "40px repeat(2,108px)",
            "repeat(2,100px)",
            "2/-1",
            "1/-1",
            "40px 108px 108px",
            "100px 100px",
            48.,
            192.,
            176.,
        ),
    ] {
        let grid = |a: &str, b: &str| format!("grid-template-columns:{a};grid-template-rows:{b}");
        change(&mut doc, ids[0], &grid(columns, rows));
        change(
            &mut doc,
            ids[2],
            &format!("grid-column:{col};grid-row:{row}"),
        );
        let layout = publish(&warm, &doc, 320.);
        let (cold, _control) = worker(true);
        let fresh = publish(&cold, &doc, 320.);
        change(&mut doc, ids[0], &grid(flat_columns, flat_rows));
        let flat = publish(&cold, &doc, 320.);
        for other in [fresh, flat] {
            assert_eq!(layout.frames, other.frames, "{columns} {rows}");
            assert_eq!(layout.used_box_edges, other.used_box_edges);
        }
        let rect = |index: usize| {
            let id = doc.handle(ids[index]).unwrap().id().get();
            let f = layout.frames.iter().find(|f| f.node_id == id).unwrap();
            (f.x, f.y, f.width, f.height)
        };
        assert_eq!(rect(2), (x, 0., w + 32., h + 32.));
        assert_eq!(rect(3), (x + 16., 16., w / 4., h));
        assert_eq!(rect(4), (x + 16., 16. + h, w / 4., h / 2.));
        assert_eq!(rect(5), (x + 16., 16. + 1.5 * h, 8., 220.));
        assert_eq!(rect(6).2, if w >= 160. && h >= 160. { 72. } else { 35. });
    }
}
