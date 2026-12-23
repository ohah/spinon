use std::collections::BTreeMap;

use spinon_core::{EnvironmentRevision, NodeId, Revision, StyleRevision};

use crate::{
    GridAutoFlow, GridAutoRows, GridContainerInput, GridItemInput, GridPlacementMode,
    GridTrackLengthPercentage, GridTrackSize, LayoutAlignContent, LayoutBoxSizing, LayoutDimension,
    LayoutDisplay, LayoutEngine, LayoutGap, LayoutGridTrackSizingAxis, LayoutInput,
    LayoutInputRevision, LayoutJustifyContent, LayoutLengthPercentage, LayoutNode,
    LayoutSourceRevision, LayoutStyle, RootSizingPolicy, TaffyLayoutEngine, Viewport,
};

const EPSILON: f32 = 1.0e-4;

fn id(value: u64) -> NodeId {
    NodeId::new(value).unwrap()
}

fn input(cap: f32, min_height: f32) -> LayoutInput {
    input_with_cap(GridTrackLengthPercentage::LengthPx(cap), min_height)
}

fn input_with_cap(cap: GridTrackLengthPercentage, min_height: f32) -> LayoutInput {
    let root = id(1);
    let first = id(2);
    let middle = id(3);
    let probe = id(4);
    let payload = id(5);
    let root_style = LayoutStyle {
        display: LayoutDisplay::Grid,
        box_sizing: LayoutBoxSizing::BorderBox,
        width: LayoutDimension::Fixed(40.0),
        height: LayoutDimension::Fixed(100.0),
        align_content: Some(LayoutAlignContent::FlexStart),
        justify_content: LayoutJustifyContent::FlexStart,
        gap: LayoutGap {
            row: LayoutLengthPercentage::ZERO,
            column: LayoutLengthPercentage::ZERO,
        },
        ..LayoutStyle::default()
    };
    LayoutInput {
        root,
        revision: LayoutInputRevision::new(
            LayoutSourceRevision::Tree(Revision::default()),
            StyleRevision::default(),
            EnvironmentRevision::default(),
        ),
        viewport: Viewport {
            width: 40.0,
            height: 100.0,
        },
        root_sizing: RootSizingPolicy::Match,
        nodes: vec![
            LayoutNode {
                id: root,
                children: vec![first, middle, probe],
                style: root_style,
            },
            LayoutNode {
                id: first,
                children: Vec::new(),
                style: LayoutStyle {
                    display: LayoutDisplay::Block,
                    width: LayoutDimension::Auto,
                    height: LayoutDimension::Fixed(10.0),
                    ..LayoutStyle::default()
                },
            },
            LayoutNode {
                id: middle,
                children: vec![payload],
                style: LayoutStyle {
                    display: LayoutDisplay::Block,
                    width: LayoutDimension::Auto,
                    height: LayoutDimension::Auto,
                    min_height: LayoutDimension::Fixed(min_height),
                    ..LayoutStyle::default()
                },
            },
            LayoutNode {
                id: probe,
                children: Vec::new(),
                style: LayoutStyle {
                    display: LayoutDisplay::Block,
                    width: LayoutDimension::Auto,
                    height: LayoutDimension::Fixed(6.0),
                    ..LayoutStyle::default()
                },
            },
            LayoutNode {
                id: payload,
                children: Vec::new(),
                style: LayoutStyle {
                    display: LayoutDisplay::Block,
                    width: LayoutDimension::Auto,
                    height: LayoutDimension::Fixed(34.0),
                    ..LayoutStyle::default()
                },
            },
        ],
        css_math: Vec::new(),
        positioning: BTreeMap::new(),
        grid_containers: BTreeMap::from([(
            root,
            GridContainerInput {
                columns: vec![GridTrackSize::LengthPx(40.0)],
                rows: vec![GridTrackSize::LengthPx(10.0)],
                auto_flow: GridAutoFlow::Row,
                auto_rows: GridAutoRows::TrackList(vec![GridTrackSize::FitContent(cap)]),
                placement_mode: GridPlacementMode::Css,
                track_sizing_trace_enabled: true,
                ..GridContainerInput::default()
            },
        )]),
        grid_items: BTreeMap::from([
            (first, GridItemInput::default()),
            (middle, GridItemInput::default()),
            (probe, GridItemInput::default()),
        ]),
        text_paragraphs: BTreeMap::new(),
    }
}

fn close(actual: f32, expected: f32, label: &str) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= EPSILON,
        "{label}: expected {expected}, got {actual}"
    );
}

fn final_rows(output: &crate::LayoutOutput) -> Vec<f32> {
    let trace = output
        .grid_track_sizing_traces
        .iter()
        .find(|trace| trace.node == id(1))
        .expect("the Root HTML Grid trace should be recorded");
    let pass = trace
        .passes
        .iter()
        .find(|pass| pass.axis == LayoutGridTrackSizingAxis::Rows)
        .expect("the row track sizing pass should be recorded");
    pass.stages
        .last()
        .expect("the row track sizing should produce a final stage")
        .tracks
        .iter()
        .filter(|track| !track.is_gutter && !track.is_collapsed)
        .map(|track| track.base_size)
        .collect()
}

/// 숨긴 형제가 앞에 있어도 가운데 항목에만 허용하는 최소 높이 규칙을 유지합니다.
#[test]
fn hidden_siblings_do_not_shift_fit_content_minimum_checks() {
    let mut scene = input(24.0, 28.0);
    for (raw_position, value) in [(0, 6), (2, 7), (5, 8)] {
        let hidden = id(value);
        scene.nodes.push(LayoutNode {
            id: hidden,
            children: Vec::new(),
            style: LayoutStyle {
                display: LayoutDisplay::None,
                min_height: LayoutDimension::Fixed(99.0),
                ..LayoutStyle::default()
            },
        });
        scene.nodes[0].children.insert(raw_position, hidden);
        scene.grid_items.insert(hidden, GridItemInput::default());
    }
    let output = TaffyLayoutEngine.compute(&scene).unwrap();
    assert_eq!(final_rows(&output), [10.0, 28.0, 6.0]);
    for (node, top, height) in [(id(2), 0.0, 10.0), (id(3), 10.0, 28.0), (id(4), 38.0, 6.0)] {
        let frame = &output.frames[&node];
        assert_eq!((frame.y, frame.height), (top, height));
    }
    for node in [id(6), id(7), id(8)] {
        let frame = &output.frames[&node];
        assert_eq!((frame.width, frame.height), (0.0, 0.0));
    }
}

#[test]
fn root_html_fit_content_implicit_row_matches_cap_max_content_and_minimum_oracle() {
    for (cap, min_height, row_height, probe_y) in [
        (GridTrackLengthPercentage::LengthPx(0.0), 0.0, 0.0, 10.0),
        (GridTrackLengthPercentage::LengthPx(24.0), 0.0, 24.0, 34.0),
        (GridTrackLengthPercentage::LengthPx(40.0), 0.0, 34.0, 44.0),
        (GridTrackLengthPercentage::LengthPx(24.0), 28.0, 28.0, 38.0),
        (GridTrackLengthPercentage::Percentage(0.0), 0.0, 0.0, 10.0),
        (GridTrackLengthPercentage::Percentage(0.2), 0.0, 20.0, 30.0),
        (GridTrackLengthPercentage::Percentage(0.24), 0.0, 24.0, 34.0),
        (GridTrackLengthPercentage::Percentage(0.34), 0.0, 34.0, 44.0),
        (GridTrackLengthPercentage::Percentage(0.4), 0.0, 34.0, 44.0),
        (GridTrackLengthPercentage::Percentage(1.2), 0.0, 34.0, 44.0),
        (GridTrackLengthPercentage::Percentage(0.2), 28.0, 28.0, 38.0),
    ] {
        let input = input_with_cap(cap, min_height);
        let output = TaffyLayoutEngine
            .compute(&input)
            .expect("supported Root HTML fit-content scene should compute");
        assert_eq!(
            final_rows(&output),
            [10.0, row_height, 6.0],
            "cap={cap:?} min-height={min_height}"
        );

        for (node, expected_y, expected_height) in [
            (id(1), 0.0, 100.0),
            (id(2), 0.0, 10.0),
            (id(3), 10.0, row_height),
            (id(4), probe_y, 6.0),
            (id(5), 10.0, 34.0),
        ] {
            let frame = &output.frames[&node];
            close(frame.x, 0.0, "frame x");
            close(frame.y, expected_y, "frame y");
            close(frame.width, 40.0, "frame width");
            close(frame.height, expected_height, "frame height");
        }
    }
}

mod track_lists;
