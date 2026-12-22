use super::{RuntimeLayoutState, SOURCE, measure};

#[test]
fn direct_korean_text_paints_instead_of_rejecting_the_document() {
    let snapshot =
        measure(&SOURCE.replace("<body>", r#"<body><div style="display:flex">한글</div>"#));
    assert_eq!(
        snapshot.state,
        RuntimeLayoutState::Ready,
        "{:?}",
        snapshot.error
    );
    let layout = snapshot.completed.unwrap();
    let scene = layout.render_snapshot.as_ref().unwrap();
    assert_eq!(scene.texts().len(), 3);
    assert_eq!(scene.texts()[0].glyphs().len(), 2);
}

const HTML: &str =
    include_str!("../../../../../../tests/fixtures/css/c10/flex-anonymous-text.html");

#[test]
fn anonymous_items_keep_source_order_baselines_inherited_color_and_hit_targets() {
    use super::{Duration, RuntimePaint, RuntimeSession};
    use spinon_render::RuntimeSrgbColor;
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(HTML).unwrap();
    let color = RuntimeSrgbColor::new(36. / 255., 72. / 255., 120. / 255., 1.).unwrap();
    let mut initial = None;
    for scale in [1., 2.625, 3., 1.] {
        session
            .set_root_html_environment(
                360. * scale,
                400. * scale,
                scale,
                spinon_style::CssMediaEnvironment::MOBILE,
            )
            .unwrap();
        let snapshot = session.wait_for_layout_snapshot(Duration::from_secs(5));
        assert_eq!(
            snapshot.state,
            RuntimeLayoutState::Ready,
            "{:?}",
            snapshot.error
        );
        let layout = snapshot.completed.unwrap();
        let scene = layout.render_snapshot.as_ref().unwrap();
        // 장면에는 그리는 순서로 들어 있으므로 문서 순서로 다시 늘어놓는다.
        let mut boxes = scene.boxes().to_vec();
        boxes.sort_by_key(|item| item.node_id());
        assert_eq!(boxes.len(), 20);
        let texts = scene.texts();
        assert_eq!(texts.len(), 8);
        assert_eq!(texts[0].glyphs().len(), 2);
        for (idx, parent, t) in [
            (3, 2, 0),
            (5, 2, 1),
            (9, 8, 2),
            (11, 8, 4),
            (13, 12, 5),
            (17, 15, 6),
        ] {
            let item = boxes[idx];
            assert_eq!(item.paint(), RuntimePaint::None);
            assert_eq!(item.anonymous_text_owner(), Some(boxes[parent].node_id()));
            assert_eq!(texts[t].node_id(), item.node_id());
            assert_eq!(texts[t].color(), color);
            assert!(texts[t].glyph_colors().unwrap().iter().all(|c| *c == color));
            let r = item.frame_css_px();
            assert_eq!(
                scene
                    .hit_test_css_point(r.x() + 2., r.y() + 2.)
                    .unwrap_or_else(|| panic!("{scale} {r:?} {:?}", scene.viewport_css_px()))
                    .node_id(),
                boxes[parent].node_id()
            );
        }
        let baseline = |i: usize| {
            texts[i].origin_y_css_px() * scale + texts[i].glyphs()[0].baseline_y_px() as f32
        };
        for i in [2, 4] {
            assert!((baseline(i) - baseline(3)).abs() <= 1.);
        }
        if scale == 1. {
            let frames = boxes.iter().map(|b| b.frame_css_px()).collect::<Vec<_>>();
            assert_eq!(initial.get_or_insert_with(|| frames.clone()), &frames);
        }
    }
}

#[test]
fn collapsed_whitespace_does_not_create_an_item_but_no_break_space_does() {
    for (value, expected) in [("  \t\n ", 0), ("\u{a0}", 1), (" 한글 ", 1)] {
        let html = SOURCE.replace(
            "<body>",
            &format!(
                r#"<body><div style="display:flex;gap:8px"><div></div>{value}<div></div></div>"#
            ),
        );
        let snapshot = measure(&html);
        assert_eq!(
            snapshot.state,
            RuntimeLayoutState::Ready,
            "{:?}",
            snapshot.error
        );
        let layout = snapshot.completed.unwrap();
        let scene = layout.render_snapshot.as_ref().unwrap();
        assert_eq!(
            scene
                .boxes()
                .iter()
                .filter(|b| b.anonymous_text_owner().is_some())
                .count(),
            expected
        );
    }
}
