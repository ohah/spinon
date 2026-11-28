use crate::{
    ContentAlignmentPosition, GridAutoFlow, GridAutoRows, GridContainerInput, GridItemInput,
    GridPlacementInput, GridPlacementMode, GridTrackLengthPercentage, GridTrackSize,
    LayoutAlignContent, LayoutBorder, LayoutDimension, LayoutDisplay, LayoutGridTrackSizingAxis,
    LayoutGridTrackSizingContributionKind, LayoutGridTrackSizingMinimumContributionSource,
    LayoutInput, LayoutNode, LayoutStyle, ParagraphInput, ParagraphStyle, RootSizingPolicy,
    TaffyLayoutEngine, TextLayoutEngine, TextSource, Viewport, WhiteSpaceMode, WordBreakMode,
};
use spinon_core::NodeId;
use spinon_text_layout::{FontStyleMode, OverflowWrapMode, TextDirection, TextTransformMode};
use std::collections::BTreeMap;

pub(super) const CHROME_ORACLE_SAMPLE_INDEX: usize = 76;
// Chrome 157 oracle의
// `spec/internal/evidence/c11-4-root-html-repeated-text-row-span-three-fit-mixed-auto-minimum-precomparison-2026-11-14/runtime-matrix-6912.ndjson.gz`
// index 76은
// [10, 0, 10, 30, 13.3281, 13.3438, 13.3438] CSS px를 기록한다. 소수 행은
// 1/64px LayoutUnit인 [853, 854, 854]의 CSSOM 직렬화이므로 기대 벡터를 정수
// 단위로 독립 전사하며 아래 rounding helper로 계산하지 않는다.
pub(super) const EXPECTED_ROW_UNITS: [i64; 7] = [640, 0, 640, 1_920, 853, 854, 854];
const ITEMS: [(&str, u64, u64, &str); 4] = [
    ("A", 2, 2, "AAAA BBBB CCCC DDDD EEEE FFFF"),
    ("B", 3, 2, "AAAAAA BBBBB CCCC DDD"),
    ("C", 4, 3, "AAAAA BBBB CCC DDDD"),
    ("D", 5, 3, "AAAA BBB CCCCC DDDD"),
];

#[derive(Clone, Copy)]
pub(super) enum MinimumProfile {
    ChromeMaskTwelve,
    AllAuto,
}

#[derive(Clone, Copy)]
pub(super) enum HiddenChildPosition {
    None,
    BeforeControl,
    AfterControl,
}

pub(super) struct LayoutCase {
    pub(super) input: LayoutInput,
    pub(super) container: GridContainerInput,
    pub(super) output: crate::LayoutOutput,
    pub(super) grid: NodeId,
}

pub(super) fn id(value: u64) -> NodeId {
    NodeId::new(value).expect("test node ID is non-zero")
}

fn minimum_style(profile: MinimumProfile, item_id: &str) -> LayoutDimension {
    match profile {
        MinimumProfile::AllAuto => LayoutDimension::Auto,
        MinimumProfile::ChromeMaskTwelve if matches!(item_id, "C" | "D") => LayoutDimension::Auto,
        MinimumProfile::ChromeMaskTwelve => LayoutDimension::Fixed(0.0),
    }
}

fn paragraph(owner: NodeId, source: NodeId, text: &str) -> ParagraphInput {
    ParagraphInput {
        node: owner,
        sources: vec![TextSource {
            node: source,
            inline_ancestors: Vec::new(),
            text: text.to_owned(),
        }],
        style: ParagraphStyle {
            font_family: "monospace".to_owned(),
            font_size: 10.0,
            line_height: 10.0,
            line_height_is_normal: false,
            font_weight: 400.0,
            font_style: FontStyleMode::Normal,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            white_space: WhiteSpaceMode::Normal,
            word_break: WordBreakMode::Normal,
            overflow_wrap: OverflowWrapMode::Normal,
            direction: TextDirection::Ltr,
            text_transform: TextTransformMode::None,
            ..ParagraphStyle::default()
        },
        inline_styles: BTreeMap::new(),
        inline_run_styles: BTreeMap::new(),
    }
}

pub(super) fn layout_case(
    profile: MinimumProfile,
    hidden_position: HiddenChildPosition,
    text_engine: &TextLayoutEngine,
) -> LayoutCase {
    let grid = id(1);
    let control = id(2);
    let hidden = id(3);
    let mut children = Vec::with_capacity(6);
    if matches!(hidden_position, HiddenChildPosition::BeforeControl) {
        children.push(hidden);
    }
    children.push(control);
    if matches!(hidden_position, HiddenChildPosition::AfterControl) {
        children.push(hidden);
    }
    children.extend(ITEMS.iter().map(|(name, ..)| item_node_id(name)));

    let mut nodes = vec![LayoutNode {
        id: grid,
        children,
        style: LayoutStyle {
            display: LayoutDisplay::Grid,
            width: LayoutDimension::Fixed(42.0),
            height: LayoutDimension::Fixed(222.0),
            border: LayoutBorder {
                top: 1.0,
                right: 1.0,
                bottom: 1.0,
                left: 1.0,
            },
            align_content: Some(LayoutAlignContent::Position {
                position: ContentAlignmentPosition::Start,
                safety: None,
            }),
            ..LayoutStyle::default()
        },
    }];
    if !matches!(hidden_position, HiddenChildPosition::None) {
        nodes.push(LayoutNode {
            id: hidden,
            children: Vec::new(),
            style: LayoutStyle {
                display: LayoutDisplay::None,
                min_height: LayoutDimension::Fixed(0.0),
                ..LayoutStyle::default()
            },
        });
    }
    nodes.push(LayoutNode {
        id: control,
        children: Vec::new(),
        style: LayoutStyle {
            display: LayoutDisplay::Block,
            height: LayoutDimension::Fixed(10.0),
            min_height: LayoutDimension::Fixed(0.0),
            ..LayoutStyle::default()
        },
    });

    let mut grid_items = BTreeMap::from([(
        control,
        GridItemInput {
            row_start: GridPlacementInput::Line(1),
            row_end: GridPlacementInput::Line(2),
            column_start: GridPlacementInput::Line(1),
            column_end: GridPlacementInput::Line(2),
        },
    )]);
    let mut paragraphs = Vec::with_capacity(ITEMS.len());
    for (ordinal, (name, row, span, text)) in ITEMS.iter().enumerate() {
        let item = item_node_id(name);
        let payload = payload_node_id(name);
        nodes.push(LayoutNode {
            id: item,
            children: vec![payload],
            style: LayoutStyle {
                display: LayoutDisplay::Block,
                min_height: minimum_style(profile, name),
                ..LayoutStyle::default()
            },
        });
        nodes.push(LayoutNode {
            id: payload,
            children: Vec::new(),
            style: LayoutStyle {
                display: LayoutDisplay::Block,
                ..LayoutStyle::default()
            },
        });
        grid_items.insert(
            item,
            GridItemInput {
                row_start: GridPlacementInput::Line(
                    i32::try_from(*row).expect("fixture row fits a signed grid line"),
                ),
                row_end: GridPlacementInput::Span(
                    u32::try_from(*span).expect("fixture span fits an unsigned grid span"),
                ),
                column_start: GridPlacementInput::Line(1),
                column_end: GridPlacementInput::Line(2),
            },
        );
        paragraphs.push(paragraph(
            payload,
            id(100 + u64::try_from(ordinal).expect("fixture ordinal fits a node ID")),
            text,
        ));
    }

    let container = GridContainerInput {
        columns: vec![GridTrackSize::LengthPx(40.0)],
        rows: vec![GridTrackSize::LengthPx(10.0)],
        auto_flow: GridAutoFlow::Row,
        auto_rows: GridAutoRows::TrackList(vec![
            GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(0.0)),
            GridTrackSize::FitContent(GridTrackLengthPercentage::LengthPx(10.0)),
            GridTrackSize::FitContent(GridTrackLengthPercentage::Percentage(0.2)),
            GridTrackSize::MinContent,
            GridTrackSize::MaxContent,
            GridTrackSize::Auto,
        ]),
        placement_mode: GridPlacementMode::RootHtmlFitContentAutoRowsV1,
        track_sizing_trace_enabled: true,
        ..GridContainerInput::default()
    };
    let input = LayoutInput {
        root: grid,
        revision: Default::default(),
        viewport: Viewport {
            width: 42.0,
            height: 222.0,
        },
        root_sizing: RootSizingPolicy::Match,
        nodes,
        css_math: Vec::new(),
        positioning: BTreeMap::new(),
        grid_containers: BTreeMap::from([(grid, container.clone())]),
        grid_items,
        text_paragraphs: BTreeMap::new(),
    }
    .with_text_paragraphs(paragraphs)
    .expect("each payload has one paragraph input");
    let output = TaffyLayoutEngine
        .compute_with_text_layout_engine(&input, text_engine)
        .expect("C11.4 three-fit scene produces a Taffy LayoutOutput");

    LayoutCase {
        input,
        container,
        output,
        grid,
    }
}

pub(super) fn item_node_id(name: &str) -> NodeId {
    match name {
        "A" => id(10),
        "B" => id(11),
        "C" => id(12),
        "D" => id(13),
        other => panic!("unknown sample item {other:?}"),
    }
}

fn payload_node_id(name: &str) -> NodeId {
    match name {
        "A" => id(20),
        "B" => id(21),
        "C" => id(22),
        "D" => id(23),
        other => panic!("unknown sample item {other:?}"),
    }
}

fn node_index(input: &LayoutInput) -> BTreeMap<NodeId, usize> {
    input
        .nodes()
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id, index))
        .collect()
}

fn content_frame(case: &LayoutCase) -> crate::LayoutFrame {
    let frame = case.output.frames[&case.grid];
    let grid = case
        .input
        .nodes()
        .iter()
        .find(|node| node.id == case.grid)
        .expect("Grid input node exists");
    crate::LayoutFrame {
        x: frame.x + grid.style.border.left,
        y: frame.y + grid.style.border.top,
        width: frame.width - grid.style.border.left - grid.style.border.right,
        height: frame.height - grid.style.border.top - grid.style.border.bottom,
    }
}

fn trace_stages(
    case: &LayoutCase,
    content: crate::LayoutFrame,
) -> super::super::super::RepeatedTextRowTrackStages {
    super::super::repeated_text_row_track_stages(
        &case.output,
        case.grid,
        7,
        content.height,
        &case.container,
    )
    .expect("actual Taffy trace contains the seven-row sizing stages")
}

pub(super) fn assert_spanning_auto_minimum_trace(case: &LayoutCase) {
    let traces = case
        .output
        .grid_track_sizing_traces
        .iter()
        .filter(|trace| trace.node == case.grid)
        .collect::<Vec<_>>();
    let [trace] = traces.as_slice() else {
        panic!("one Taffy track-sizing trace belongs to the Grid owner");
    };
    assert_eq!(trace.used_rows.explicit_track_count, 1);
    assert_eq!(trace.used_rows.negative_implicit_track_count, 0);
    assert_eq!(trace.used_rows.positive_implicit_track_count, 6);
    assert_eq!(
        trace.used_rows.used_track_list.split_whitespace().count(),
        7
    );
    let row_pass = trace
        .passes
        .iter()
        .filter(|pass| pass.axis == LayoutGridTrackSizingAxis::Rows)
        .max_by_key(|pass| pass.sequence)
        .expect("Taffy produced a row-sizing pass");
    assert!(
        row_pass
            .contributions
            .iter()
            .any(|contribution| contribution.span > 1),
        "Taffy trace records an actual spanning contribution"
    );
    assert!(
        row_pass.contributions.iter().any(|contribution| {
            contribution.item == item_node_id("D")
                && contribution.span == 3
                && contribution.kind == LayoutGridTrackSizingContributionKind::Minimum
                && matches!(
                    contribution.minimum_source,
                    Some(
                        LayoutGridTrackSizingMinimumContributionSource::AutomaticMinimum {
                            spans_auto_min_track: true,
                            spans_multiple_tracks: true,
                            spans_flexible_max_track: false,
                            content_based: true,
                            ..
                        }
                    )
                )
        }),
        "D's auto minimum contributes across the auto tail"
    );
}

pub(super) fn generic_counterfactual_distribution(
    case: &LayoutCase,
    content: crate::LayoutFrame,
) -> Option<Vec<i64>> {
    let stages = trace_stages(case, content);
    let pre_alignment_sizes = stages
        .pre_alignment_tracks
        .iter()
        .map(|track| track.base_size)
        .collect::<Vec<_>>();
    super::super::blink_layout_unit_distribute_rows_from_stages(
        &case.container,
        content,
        &pre_alignment_sizes,
        &stages.intrinsic_tracks,
        &stages.pre_alignment_tracks,
        super::super::ResidualRounding::UpLaterTrack,
    )
}

pub(super) fn assert_seven_row_trace(
    case: &LayoutCase,
) -> (BTreeMap<NodeId, usize>, Vec<f32>, crate::LayoutFrame) {
    let content = content_frame(case);
    let stages = trace_stages(case, content);
    assert_eq!(
        stages
            .final_tracks
            .iter()
            .filter(|track| !track.is_gutter)
            .count(),
        7
    );
    assert!(stages.has_spanning_item);
    assert!(stages.has_span_auto_minimum);
    let raw_rows = super::super::super::repeated_text_final_row_track_sizes(
        &case.output,
        case.grid,
        7,
        content.height,
        &case.container,
    )
    .expect("final Taffy track sizes are available");
    (node_index(&case.input), raw_rows, content)
}
