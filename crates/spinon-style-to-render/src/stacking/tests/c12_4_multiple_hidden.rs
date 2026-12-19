use super::RuntimeInputs;
use super::c12_4_visibility_hidden::{
    HTML, has_draw_command, runtime_inputs, runtime_inputs_with_elements,
};
use crate::StyleRenderError;
use spinon_render::RuntimeRenderSnapshot;
use spinon_style::{CssOrigin, StylesheetSource};

const ROOT: &str = "display:block;position:relative;width:120px;height:100px";
const HIDDEN: &str = "display:block;width:20px;height:20px;visibility:hidden";

pub(super) fn render(input: &RuntimeInputs) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    super::super::build_runtime_render_snapshot(
        &input.document,
        input.root,
        &input.output,
        input.current,
    )
}

#[test]
fn hidden_siblings_keep_separate_block_and_flex_slots() {
    for (root, offsets) in [
        (ROOT, [[0., 0.], [0., 20.], [0., 35.]]),
        (
            "display:flex;position:relative;width:120px;height:100px",
            [[0., 0.], [20., 0.], [50., 0.]],
        ),
    ] {
        let (input, nodes) = runtime_inputs(
            &[
                root,
                HIDDEN,
                "width:30px;height:15px;--state:hidden;visibility:var(--state)",
                "width:50px;height:10px;background-color:#8040c0",
            ],
            &[None, Some(0), Some(0), Some(0)],
        );
        let snapshot = render(&input).unwrap();
        let sizes = [[20., 20.], [30., 15.], [50., 10.]];
        for (index, id) in nodes[1..].iter().enumerate() {
            let frame = input.output.layout.frames[id];
            assert_eq!([frame.x, frame.y], offsets[index]);
            assert_eq!([frame.width, frame.height], sizes[index]);
            assert_eq!(
                snapshot
                    .hit_test_css_point(frame.x + 1., frame.y + 1.)
                    .unwrap()
                    .node_id(),
                if index == 2 { nodes[3] } else { nodes[0] }
            );
        }
        assert_eq!(
            snapshot
                .boxes()
                .iter()
                .map(|b| (b.node_id(), b.paint_order()))
                .collect::<Vec<_>>(),
            [(nodes[0], 0), (nodes[3], 1)]
        );
    }
}

#[test]
fn overlapping_siblings_and_a_nested_leaf_skip_paint_and_hit_test_independently() {
    for (visibility, winner) in [("hidden", 2), ("visible", 6)] {
        let nested = format!(
            "position:absolute;left:10px;top:10px;width:110px;height:60px;visibility:{visibility};background-color:#ffcc00"
        );
        let (input, nodes) = runtime_inputs(
            &[
                "display:block;position:relative;width:320px;height:240px;background-color:#112233",
                "display:block;position:relative;left:10px;top:10px;width:235px;height:90px",
                "position:absolute;left:20px;top:20px;width:110px;height:60px;z-index:1;background-color:#8040c0",
                "position:absolute;left:20px;top:20px;width:110px;height:60px;z-index:2;visibility:hidden;background-color:#e5484d",
                "position:absolute;left:20px;top:20px;width:110px;height:60px;z-index:3;visibility:hidden;background-color:#2866f6",
                "position:absolute;left:10px;top:10px;width:1px;height:1px;z-index:4",
                &nested,
            ],
            &[None, Some(0), Some(1), Some(1), Some(1), Some(1), Some(5)],
        );
        let snapshot = render(&input).unwrap();
        for index in [2, 3, 4, 6] {
            let id = nodes[index];
            let frame = input.output.layout.frames[&id];
            assert_eq!(
                [frame.x, frame.y, frame.width, frame.height],
                [30., 30., 110., 60.]
            );
            let visible = index == 2 || index == winner;
            assert_eq!(has_draw_command(&snapshot, id), visible);
            assert_eq!(snapshot.boxes().iter().any(|b| b.node_id() == id), visible);
        }
        assert_eq!(
            snapshot.hit_test_css_point(75., 45.).unwrap().node_id(),
            nodes[winner]
        );
    }
}

#[test]
fn a_wide_set_of_hidden_children_leaves_only_the_root() {
    let mut styles = vec![HIDDEN; 129];
    let mut parents = vec![Some(0); 129];
    styles[0] = ROOT;
    parents[0] = None;
    let (input, nodes) = runtime_inputs(&styles, &parents);
    let snapshot = render(&input).unwrap();
    assert_eq!(input.output.layout.frames.len(), nodes.len());
    assert_eq!(input.output.layout.frames[&nodes[128]].y, 2540.);
    assert_eq!(snapshot.boxes().len(), 1);
    assert_eq!(snapshot.boxes()[0].node_id(), nodes[0]);
}

#[test]
fn a_later_invalid_leaf_reports_the_actual_offender() {
    for (last, tag) in [
        ("display:none;visibility:hidden", "span"),
        (HIDDEN, "span"),
        ("visibility:collapse", "div"),
    ] {
        let (input, nodes) = runtime_inputs_with_elements(
            &[ROOT, HIDDEN, HIDDEN, last],
            &[None, Some(0), Some(0), Some(0)],
            &["div", "div", "div", tag],
            &[HTML; 4],
            &[],
        );
        assert!(
            matches!(
                render(&input),
                Err(StyleRenderError::UnsupportedComputedValue { node, property: "visibility", .. })
                    if node == nodes[3]
            ),
            "{last} {tag}"
        );
    }
    for (parent, child, invalid) in [
        (HIDDEN, "visibility:collapse", 3),
        ("display:none", "visibility:collapse", 3),
    ] {
        let (input, nodes) = runtime_inputs(
            &[ROOT, HIDDEN, parent, child],
            &[None, Some(0), Some(0), Some(2)],
        );
        assert!(matches!(
            render(&input),
            Err(StyleRenderError::UnsupportedComputedValue { node, property: "visibility", .. })
                if node == nodes[invalid]
        ));
    }
}

#[test]
fn a_later_foreign_div_is_rejected_even_when_css_gives_it_a_box() {
    let stylesheet = StylesheetSource {
        id: "foreign-leaf".to_owned(),
        base_url: "https://spinon.invalid/visibility.css".to_owned(),
        origin: CssOrigin::Author,
        css: "* { display:block; visibility:hidden }".to_owned(),
    };
    let (input, nodes) = runtime_inputs_with_elements(
        &[
            "display:block;visibility:visible;width:120px;height:100px",
            HIDDEN,
            "",
        ],
        &[None, Some(0), Some(0)],
        &["div"; 3],
        &[HTML, HTML, "http://www.w3.org/2000/svg"],
        &[stylesheet],
    );
    assert!(matches!(
        render(&input),
        Err(StyleRenderError::UnsupportedComputedValue { node, property: "visibility", .. })
            if node == nodes[2]
    ));
}

#[test]
fn later_hidden_frames_still_require_valid_geometry() {
    let (mut input, nodes) = runtime_inputs(&[ROOT, HIDDEN, HIDDEN], &[None, Some(0), Some(0)]);
    let last = nodes[2];
    input.output.layout.frames.get_mut(&last).unwrap().width = -1.;
    assert!(matches!(render(&input), Err(StyleRenderError::InvalidFrame(node)) if node == last));
    input.output.layout.frames.remove(&last);
    assert!(
        matches!(render(&input), Err(StyleRenderError::MissingLayoutFrame(node)) if node == last)
    );
}
