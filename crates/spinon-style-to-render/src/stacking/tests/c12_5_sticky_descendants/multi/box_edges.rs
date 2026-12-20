use super::*;

const REFERENCE: &str =
    include_str!("../../../../../../../tests/fixtures/css/references/c12-5-sticky-box-edges.json");
const BOX: &str = "top:8px;bottom:12px;left:8px;right:8px;margin-left:auto;margin-right:auto;\
                   width:120px;height:48px;padding:4px 6px 10px 8px;\
                   border:2px solid #6234b6;border-width:2px 4px 4px 2px";

#[test]
fn box_edges_move_with_sticky_content_and_keep_each_paint_side() {
    check_four_edges(BOX, REFERENCE);
    let (tree, nodes) = multi_input(BOX, &[]);
    let scene = render(&tree).unwrap();
    let expected =
        spinon_render::RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(98, 52, 182));
    for (s, t) in [(0., 0.), (241., 163.), (356., 246.), (0., 0.)] {
        let moved = scene
            .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], s, t)])
            .unwrap();
        let b = moved
            .boxes()
            .iter()
            .find(|b| b.node_id() == nodes[10])
            .unwrap()
            .border();
        for (side, width) in [
            (b.top(), 2.),
            (b.right(), 4.),
            (b.bottom(), 4.),
            (b.left(), 2.),
        ] {
            assert_eq!((side.width_css_px(), side.paint()), (width, expected));
        }
    }
}

#[test]
fn box_edges_match_chrome_for_both_sizing_modes_and_percentage_padding() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let variants = reference["variants"].as_array().unwrap();
    assert_eq!(variants.len(), 10);
    let scroll = [
        (0., 0.),
        (160., 107.),
        (241., 163.),
        (327., 211.),
        (356., 300.),
    ];
    for v in variants {
        let sizing = v["sizing"].as_str().unwrap();
        let padding = v["padding"].as_str().unwrap();
        let widths = v["border"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| format!("{n}px"))
            .collect::<Vec<_>>()
            .join(" ");
        let css = format!(
            "{EDGES};box-sizing:{sizing};width:{}px;height:{}px;padding:{padding};border:2px solid #6234b6;border-width:{widths}",
            v["width"], v["height"]
        );
        let (tree, nodes) = multi_input(&css, &[]);
        let mut scene = render(&tree).unwrap();
        let results = v["results"].as_array().unwrap();
        assert_eq!(results.len(), scroll.len());
        let tolerance = if padding.contains('%') { 2. / 64. } else { 0. };
        for ((x, y), pair) in scroll.into_iter().zip(results) {
            scene = scene
                .with_scroll_offsets(scene.key().scroll_state_revision(), &[(nodes[5], x, y)])
                .unwrap();
            let port = scene
                .scroll_containers()
                .iter()
                .find(|c| c.owner() == nodes[5])
                .unwrap();
            assert_eq!((port.offset_x_css_px(), port.offset_y_css_px()), (x, y));
            for (i, node) in [nodes[10], nodes[11]].into_iter().enumerate() {
                let f = scene
                    .boxes()
                    .iter()
                    .find(|b| b.node_id() == node)
                    .unwrap()
                    .frame_css_px();
                for (k, actual) in [f.x(), f.y(), f.width(), f.height()]
                    .into_iter()
                    .enumerate()
                {
                    assert!(
                        (actual - px(&pair[i][k])).abs() <= tolerance,
                        "{css} 스크롤 ({x}, {y}) 대상 {i} 예상 {} 실제 {f:?}",
                        pair[i]
                    );
                }
            }
        }
    }
}

#[test]
fn box_edges_reject_corrupt_used_geometry_and_missing_paint() {
    for case in [
        "없음",
        "음수",
        "비유한",
        "너비 초과",
        "높이 초과",
        "두께 불일치",
        "패딩 불일치",
        "색 누락",
        "계산값 음수",
    ] {
        let (mut tree, nodes) = multi_input(BOX, &[]);
        let target = nodes[10];
        let edges = &mut tree.output.layout.used_box_edges;
        let style = std::sync::Arc::make_mut(&mut tree.output.computed_styles.elements)
            .iter_mut()
            .find(|s| s.node_id == target)
            .unwrap();
        match case {
            "없음" => {
                edges.remove(&target);
            }
            "음수" => edges.get_mut(&target).unwrap().padding.left = -1.,
            "비유한" => edges.get_mut(&target).unwrap().padding.right = f32::NAN,
            "너비 초과" => edges.get_mut(&target).unwrap().padding.right = 120.,
            "높이 초과" => edges.get_mut(&target).unwrap().padding.top = 48.,
            "두께 불일치" => edges.get_mut(&target).unwrap().border.bottom = 5.,
            "패딩 불일치" => edges.get_mut(&target).unwrap().padding.left += 1.,
            "색 누락" => style.layout_border_paint = None,
            "계산값 음수" => {
                style.layout_spacing.padding.left =
                    spinon_style::ComputedCssSpacingValue::LengthPx(-1.)
            }
            _ => unreachable!(),
        }
        assert!(render(&tree).is_err(), "{case}");
    }
}
