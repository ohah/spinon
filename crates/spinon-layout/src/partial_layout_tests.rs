use super::*;
use spinon_core::{EnvironmentRevision, HostDocument, StyleRevision};

fn id(n: u64) -> NodeId {
    NodeId::new(n).unwrap()
}

fn initial() -> LayoutInput {
    let doc = HostDocument::new().unwrap();
    let make = |n, children: &[u64], width, height| LayoutNode {
        id: id(n),
        children: children.iter().copied().map(id).collect(),
        style: LayoutStyle {
            width: LayoutDimension::Fixed(width),
            height: LayoutDimension::Fixed(height),
            flex_direction: FlexDirection::Row,
            ..LayoutStyle::default()
        },
    };
    LayoutInput {
        root: id(1),
        revision: LayoutInputRevision::new(
            LayoutSourceRevision::HostDocument {
                generation: doc.generation(),
                document: doc.document_revision(),
                render_tree: doc.render_tree_revision(),
            },
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        ),
        viewport: Viewport {
            width: 320.,
            height: 160.,
        },
        root_sizing: RootSizingPolicy::Match,
        nodes: vec![
            make(1, &[2, 3], 320., 160.),
            make(2, &[4, 5], 100., 80.),
            make(3, &[6], 100., 80.),
            make(4, &[], 10., 10.),
            make(5, &[], 25., 25.),
            make(6, &[7], 40., 40.),
            make(7, &[], 12., 15.),
        ],
        css_math: vec![],
        positioning: BTreeMap::new(),
        grid_containers: BTreeMap::new(),
        grid_items: BTreeMap::new(),
        text_paragraphs: BTreeMap::new(),
    }
}

#[derive(Default)]
struct Compare {
    cache: PartialLayout,
}

impl Compare {
    fn check(&mut self, input: &LayoutInput) -> Result<LayoutOutput, LayoutError> {
        let text = TextLayoutEngine::new_without_system_fonts();
        let actual =
            TaffyLayoutEngine.compute_root_html_partial(input, None, &text, &mut self.cache);
        let expected = TaffyLayoutEngine.compute_root_html(input, None, &text);
        assert_eq!(actual, expected);
        actual
    }

    fn cold(&mut self, input: &LayoutInput) {
        self.check(input).unwrap();
        assert_eq!(self.cache.stats(), PartialLayoutStats::default());
    }
}

#[test]
fn partial_layout_updates_dirty_paths_and_translates_reused_children() {
    let mut c = Compare::default();
    let mut input = initial();
    c.cold(&input);
    let before = c.check(&input).unwrap();
    assert_eq!(
        c.cache.stats(),
        PartialLayoutStats {
            reused_layouts: 2,
            reused_frames: 4
        }
    );
    input.nodes[6].style.width = LayoutDimension::Fixed(16.);
    c.check(&input).unwrap();
    assert_eq!(
        c.cache.stats(),
        PartialLayoutStats {
            reused_layouts: 1,
            reused_frames: 2
        }
    );
    input.nodes[1].style.width = LayoutDimension::Fixed(145.);
    let moved = c.check(&input).unwrap();
    assert_eq!(c.cache.stats().reused_frames, 0);
    assert!(c.cache.stats().reused_layouts > 0);
    assert_eq!(before.frames[&id(7)].x, 100.);
    assert_eq!(moved.frames[&id(7)].x, 145.);
    assert_eq!(moved.frames[&id(7)].width, 16.);
    input.nodes[0].children.swap(0, 1);
    let reordered = c.check(&input).unwrap();
    assert_eq!(reordered.frames[&id(7)].x, 0.);
    assert_eq!(c.cache.stats().reused_frames, 0);
    input.nodes[1].children.pop();
    input.nodes[2].children.insert(0, id(5));
    c.check(&input).unwrap();
    input.nodes[5].children.clear();
    input.nodes.pop();
    let removed = c.check(&input).unwrap();
    assert!(!removed.frames.contains_key(&id(7)));
}

#[test]
fn partial_layout_drops_failures_and_changes_of_context() {
    let mut c = Compare::default();
    let mut input = initial();
    c.cold(&input);
    c.cold(&initial());
    c.cold(&input);
    input.revision = LayoutInputRevision::new(
        input.source_revision(),
        input.revision.style(),
        EnvironmentRevision::INITIAL.checked_next().unwrap(),
    );
    c.cold(&input);
    input.viewport.width += 40.;
    input.nodes[0].style.width = LayoutDimension::Fixed(360.);
    c.cold(&input);
    input.nodes[1].style.display = LayoutDisplay::None;
    c.cold(&input);
    input.nodes[1].style.display = LayoutDisplay::Flex;
    c.cold(&input);
    input.nodes[2].children.push(id(99));
    assert!(c.check(&input).is_err());
    input.nodes[2].children.pop();
    c.cold(&input);
    input.positioning.insert(
        id(2),
        LayoutPositioning {
            position: LayoutPosition::Relative,
            ..Default::default()
        },
    );
    c.cold(&input);
    input.positioning.clear();
    c.cold(&input);
}

#[test]
fn partial_layout_matches_fresh_runs_for_changing_constraints() {
    let mut c = Compare::default();
    let mut input = initial();
    input.nodes[5].style.width = LayoutDimension::Percent(0.6);
    input.nodes[6].style.width = LayoutDimension::Percent(0.5);
    input.nodes[2].style.flex_shrink = 1.;
    let mut saved = 0;
    let mut frames = 0;
    for step in 0..512 {
        let width = 45. + (step * 53 % 257) as f32;
        input.nodes[1].style.width = LayoutDimension::Fixed(width);
        input.nodes[0].style.flex_wrap =
            [FlexWrap::NoWrap, FlexWrap::Wrap, FlexWrap::WrapReverse][step / 19 % 3];
        input.nodes[0].style.flex_direction = if step % 7 == 0 {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        };
        input.nodes[1].style.order = ((step / 13) % 3) as i32 - 1;
        input.nodes[3].style.margin.left = LayoutLengthPercentage::LengthPx((step % 6) as f32 - 3.);
        input.nodes[5].style.padding.left =
            LayoutLengthPercentage::Percentage((step / 23 % 4) as f32 * 0.05);
        if step % 31 == 0 {
            input.nodes[1].children.reverse();
        }
        c.check(&input).unwrap();
        saved += c.cache.stats().reused_layouts;
        frames += c.cache.stats().reused_frames;
    }
    eprintln!("matched 512, reused {saved} layouts and {frames} frames");
    assert!(saved > 0 && frames > 0);
}

#[test]
fn partial_layout_remeasures_images_and_keeps_clean_siblings() {
    let mut input = initial();
    input.nodes[6].style = LayoutStyle {
        display: LayoutDisplay::Block,
        align_self: LayoutAlignSelf::FlexStart,
        ..LayoutStyle::default()
    };
    let text = TextLayoutEngine::new_without_system_fonts();
    let mut cache = PartialLayout::default();
    let mut revision = spinon_core::IntrinsicSizeRevision::INITIAL;
    for width in [12., 23., 8.] {
        revision = revision.checked_next().unwrap();
        let snapshot = LayoutIntrinsicSizeSnapshot::new(
            input.source_revision(),
            revision,
            [(id(7), LayoutIntrinsicSize::new(width, 10.))],
        )
        .unwrap();
        let actual = TaffyLayoutEngine
            .compute_root_html_partial(&input, Some(&snapshot), &text, &mut cache)
            .unwrap();
        let fresh = TaffyLayoutEngine
            .compute_root_html(&input, Some(&snapshot), &text)
            .unwrap();
        assert_eq!(actual, fresh);
        assert_eq!(actual.revision.intrinsic_size(), revision);
        assert_eq!(actual.frames[&id(7)].width, width);
        if width != 12. {
            assert_eq!(
                cache.stats(),
                PartialLayoutStats {
                    reused_layouts: 1,
                    reused_frames: 2
                }
            );
        }
    }
}

#[test]
fn partial_layout_limits_are_fallbacks_not_document_limits() {
    let mut input = initial();
    let mut c = Compare::default();
    c.cold(&input);
    for n in 8..=4096 {
        let mut leaf = input.nodes[3].clone();
        leaf.id = id(n);
        input.nodes[0].children.push(leaf.id);
        input.nodes.push(leaf);
    }
    c.check(&input).unwrap();
    assert_eq!(c.cache.stats().reused_frames, 4);
    input.nodes[0].children.push(id(4097));
    input.nodes.push(LayoutNode {
        id: id(4097),
        ..input.nodes[3].clone()
    });
    c.cold(&input);
    c.cold(&input);
    input.nodes.pop();
    input.nodes[0].children.pop();
    c.cold(&input);
}
