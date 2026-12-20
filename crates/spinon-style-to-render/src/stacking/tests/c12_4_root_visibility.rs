use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{
    HTML, has_draw_command, runtime_inputs, runtime_inputs_in_viewport,
    runtime_inputs_with_elements, viewport,
};
use crate::StyleRenderError;

const ROOT: &str = "display:block;position:relative;box-sizing:border-box;width:260px;height:130px;background-color:#112233";
const CHILD: &str =
    "position:absolute;left:0;top:0;width:110px;height:60px;z-index:1;background-color:#cc3377";

#[test]
fn hidden_root_keeps_frames_and_only_the_revealed_child_can_receive_input() {
    for step in 0..3 {
        let root = if step == 0 {
            ROOT.to_owned()
        } else {
            format!("{ROOT};visibility:hidden")
        };
        let child = if step == 2 {
            format!("{CHILD};visibility:visible")
        } else {
            CHILD.to_owned()
        };
        let (input, nodes) = runtime_inputs_in_viewport(
            &[
                &root,
                "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
                &child,
                "position:absolute;left:0;top:0;width:110px;height:60px;z-index:2;background-color:#2866f6",
            ],
            &[None, Some(0), Some(1), Some(1)],
            &["div"; 4],
            &[HTML; 4],
            &[],
            spinon_style::CssViewport {
                width_css_px: 320.,
                height_css_px: 240.,
                ..viewport()
            },
        );
        let scene = render(&input).unwrap();
        let frame = scene.root_frame_css_px().unwrap();
        assert_eq!((frame.width(), frame.height()), (260., 130.));
        let order = match step {
            0 => nodes.clone(),
            1 => vec![],
            _ => vec![nodes[2]],
        };
        assert_eq!(
            scene
                .boxes()
                .iter()
                .map(|b| b.node_id())
                .collect::<Vec<_>>(),
            order
        );
        assert_eq!(scene.paint_commands().len(), order.len());
        for (index, id) in nodes.iter().enumerate() {
            let frame = input.output.layout.frames[id];
            let rect = match index {
                0 => [0., 0., 260., 130.],
                1 => [10., 10., 235., 90.],
                _ => [10., 10., 110., 60.],
            };
            assert_eq!([frame.x, frame.y, frame.width, frame.height], rect);
            assert_eq!(has_draw_command(&scene, *id), order.contains(id));
        }
        for (x, y, hit) in [
            (75., 45., order.last().copied()),
            (249., 120., (step == 0).then_some(nodes[0])),
            (295., 180., None),
        ] {
            assert_eq!(scene.hit_test_css_point(x, y).map(|b| b.node_id()), hit);
        }
    }
}

#[test]
fn negative_child_stays_behind_a_visible_flex_item_in_the_hidden_root() {
    let (input, nodes) = runtime_inputs(
        &[
            "display:flex;position:relative;width:120px;height:100px;visibility:hidden",
            "position:absolute;left:0;top:0;width:70px;height:30px;visibility:visible;z-index:-2",
            "width:30px;height:30px;visibility:visible;order:2",
            "width:20px;height:30px;visibility:visible;order:1",
        ],
        &[None, Some(0), Some(0), Some(0)],
    );
    let scene = render(&input).unwrap();
    assert_eq!(
        scene
            .boxes()
            .iter()
            .map(|b| b.node_id())
            .collect::<Vec<_>>(),
        [nodes[1], nodes[3], nodes[2]]
    );
    for (x, target) in [(5., 3), (25., 2), (60., 1)] {
        assert_eq!(
            scene.hit_test_css_point(x, 5.).unwrap().node_id(),
            nodes[target]
        );
    }
}

#[test]
fn zero_sized_root_allows_overflow_but_display_none_suppresses_it() {
    for display in ["block", "none"] {
        let (input, nodes) = runtime_inputs(
            &[
                &format!("display:{display};position:relative;width:0;height:0;visibility:hidden"),
                "position:absolute;left:0;top:0;width:20px;height:20px;visibility:visible",
            ],
            &[None, Some(0)],
        );
        let scene = render(&input).unwrap();
        let frame = scene.root_frame_css_px().unwrap();
        assert_eq!((frame.width(), frame.height()), (0., 0.));
        assert_eq!(
            scene.hit_test_css_point(5., 5.).map(|b| b.node_id()),
            (display == "block").then_some(nodes[1])
        );
    }
}

#[test]
fn invisible_root_rect_survives_derived_snapshots() {
    let (input, _) = runtime_inputs(
        &[
            &format!("{ROOT};visibility:hidden"),
            "visibility:visible;width:11px;height:20px",
        ],
        &[None, Some(0)],
    );
    let original = render(&input).unwrap();
    let key = original.key();
    let scene = original
        .with_document_snapshot_revision(&input.document)
        .unwrap()
        .with_scroll_state_revision(key.scroll_state_revision())
        .with_scroll_offsets(key.scroll_state_revision(), &[])
        .unwrap()
        .with_images(vec![])
        .unwrap()
        .with_page_scale_transform(2., 1.5)
        .unwrap()
        .with_texts_and_paint_commands(vec![], original.paint_commands().to_vec())
        .unwrap();
    assert_eq!(scene.root_frame_css_px(), original.root_frame_css_px());
    assert_eq!(scene.root_frame_css_px().unwrap().width(), 260.);
    assert_eq!(scene.boxes()[0].frame_css_px().width(), 11.);
}

#[test]
fn empty_hidden_root_keeps_frame_validation() {
    let (mut input, nodes) = runtime_inputs(&[&format!("{ROOT};visibility:hidden")], &[None]);
    let scene = render(&input).unwrap();
    assert!(scene.boxes().is_empty() && scene.paint_commands().is_empty());
    let id = nodes[0];
    input.output.layout.frames.get_mut(&id).unwrap().height = f32::NAN;
    assert!(matches!(render(&input), Err(StyleRenderError::InvalidFrame(node)) if node==id));
    input.output.layout.frames.remove(&id);
    assert!(matches!(render(&input), Err(StyleRenderError::MissingLayoutFrame(node)) if node==id));
}

#[test]
fn unsupported_root_is_still_rejected() {
    let (input, nodes) = runtime_inputs_with_elements(
        &[&format!("{ROOT};visibility:hidden")],
        &[None],
        &["span"],
        &[HTML],
        &[],
    );
    assert!(
        matches!(render(&input), Err(StyleRenderError::UnsupportedComputedValue{node, property:"visibility",..}) if node==nodes[0])
    );
}
