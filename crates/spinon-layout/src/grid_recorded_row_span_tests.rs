use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;
use spinon_core::{EnvironmentRevision, NodeId, Revision, StyleRevision};

use crate::{
    GridAutoFlow, GridAutoRows, GridContainerInput, GridItemInput, GridPlacementInput,
    GridPlacementMode, GridTrackLengthPercentage, GridTrackSize, LayoutAlignContent,
    LayoutBoxSizing, LayoutDimension, LayoutDisplay, LayoutEngine, LayoutInput,
    LayoutInputRevision, LayoutNode, LayoutSourceRevision, LayoutStyle, RootSizingPolicy,
    TaffyLayoutEngine, Viewport,
};

fn id(value: usize) -> NodeId {
    NodeId::new(value as u64).unwrap()
}

fn track(source: &str) -> GridTrackSize {
    match source {
        "min-content" => GridTrackSize::MinContent,
        "max-content" => GridTrackSize::MaxContent,
        "auto" => GridTrackSize::Auto,
        _ => {
            let cap = source
                .strip_prefix("fit-content(")
                .and_then(|cap| cap.strip_suffix(')'))
                .unwrap();
            GridTrackSize::FitContent(match cap.strip_suffix('%') {
                Some(value) => {
                    GridTrackLengthPercentage::Percentage(value.parse::<f32>().unwrap() / 100.0)
                }
                None => GridTrackLengthPercentage::LengthPx(
                    cap.strip_suffix("px").unwrap().parse().unwrap(),
                ),
            })
        }
    }
}

fn frame(value: &Value) -> [f32; 4] {
    std::array::from_fn(|index| value[index].as_f64().unwrap() as f32)
}

/// 글자는 줄 수가 이미 정해졌으므로 높이가 같은 상자로 바꾼다.
fn input(record: &Value) -> LayoutInput {
    let scene = &record["scene"];
    let items = record["items"].as_array().unwrap();
    let mut nodes = vec![LayoutNode {
        id: id(1),
        children: (0..items.len()).map(|index| id(index * 2 + 2)).collect(),
        style: LayoutStyle {
            display: LayoutDisplay::Grid,
            box_sizing: LayoutBoxSizing::BorderBox,
            width: LayoutDimension::Fixed(40.0),
            height: LayoutDimension::Fixed(220.0),
            align_content: Some(match scene["alignContent"].as_str().unwrap() {
                "stretch" => LayoutAlignContent::Stretch,
                _ => LayoutAlignContent::FlexStart,
            }),
            ..LayoutStyle::default()
        },
    }];
    let mut grid_items = BTreeMap::new();
    for (index, item) in items.iter().enumerate() {
        let (node, payload) = (id(index * 2 + 2), id(index * 2 + 3));
        let name = item["id"].as_str().unwrap();
        let (start, span) = scene["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|placement| placement[0] == name)
            .map_or((1, 1), |placement| {
                (
                    placement[1].as_i64().unwrap(),
                    placement[2].as_u64().unwrap(),
                )
            });
        grid_items.insert(
            node,
            GridItemInput {
                row_start: GridPlacementInput::Line(start as i32),
                row_end: GridPlacementInput::Span(span as u32),
                column_start: GridPlacementInput::Line(1),
                column_end: GridPlacementInput::Line(2),
            },
        );
        let height = if item["payloadFrame"].is_null() {
            10.0
        } else {
            frame(&item["payloadFrame"])[3]
        };
        nodes.push(LayoutNode {
            id: node,
            children: vec![payload],
            style: LayoutStyle {
                display: LayoutDisplay::Block,
                min_height: if item["minHeight"] == "auto" {
                    LayoutDimension::Auto
                } else {
                    LayoutDimension::Fixed(0.0)
                },
                ..LayoutStyle::default()
            },
        });
        nodes.push(LayoutNode {
            id: payload,
            children: Vec::new(),
            style: LayoutStyle {
                display: LayoutDisplay::Block,
                height: LayoutDimension::Fixed(height),
                ..LayoutStyle::default()
            },
        });
    }
    LayoutInput {
        root: id(1),
        revision: LayoutInputRevision::new(
            LayoutSourceRevision::Tree(Revision::default()),
            StyleRevision::default(),
            EnvironmentRevision::default(),
        ),
        viewport: Viewport {
            width: 40.0,
            height: 220.0,
        },
        root_sizing: RootSizingPolicy::Match,
        nodes,
        css_math: Vec::new(),
        positioning: BTreeMap::new(),
        grid_containers: BTreeMap::from([(
            id(1),
            GridContainerInput {
                columns: vec![GridTrackSize::LengthPx(40.0)],
                rows: vec![GridTrackSize::LengthPx(10.0)],
                auto_flow: GridAutoFlow::Row,
                auto_rows: GridAutoRows::TrackList(
                    scene["trackMembers"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|member| track(member.as_str().unwrap()))
                        .collect(),
                ),
                placement_mode: GridPlacementMode::Css,
                ..GridContainerInput::default()
            },
        )]),
        grid_items,
        text_paragraphs: BTreeMap::new(),
    }
}

fn records(path: &str) -> Vec<String> {
    let path = format!(
        "{}/../../spec/internal/evidence/c11-4-root-html-repeated-text-row-span-{path}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let source: Box<dyn Read> = if path.ends_with(".gz") {
        Box::new(flate2::read::GzDecoder::new(&bytes[..]))
    } else {
        Box::new(&bytes[..])
    };
    BufReader::new(source)
        .lines()
        .map(Result::unwrap)
        .filter(|line| line.contains("\"items\""))
        .collect()
}

/// 기록한 장면을 `step`개마다 하나씩 배치하고 항목의 세로 위치와 크기를 Chrome과 비교한다.
fn compare(path: &str, scenes: usize, step: usize) {
    let records = records(path);
    assert_eq!(records.len(), scenes, "{path}");
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |count| count.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(line) = records.get(next.fetch_add(step, Ordering::Relaxed)) {
                    compare_record(&serde_json::from_str(line).unwrap());
                }
            });
        }
    });
}

fn compare_record(record: &Value) {
    let output = TaffyLayoutEngine.compute(&input(record)).unwrap();
    // 한 자료는 Grid에 1px 테두리를 두고 기록했다.
    let [left, top, width, _] = frame(&record["gridFrame"]);
    let border = (width - 40.0) / 2.0;
    let (left, top) = (left + border, top + border);
    for (index, item) in record["items"].as_array().unwrap().iter().enumerate() {
        let actual = &output.frames[&id(index * 2 + 2)];
        let [x, y, width, height] = frame(&item["frame"]);
        assert_eq!(
            [actual.x, actual.y, actual.width, actual.height],
            [x - left, y - top, width, height],
            "{} {}: {}",
            record["index"],
            record["scene"],
            item["id"]
        );
    }
}

const UNIFORM: [(&str, usize); 7] = [
    (
        "one-fit-auto-minimum-precomparison-2026-11-10/chrome157-observation.ndjson",
        5_760,
    ),
    (
        "two-fit-content-precomparison-2026-11-09/chrome-observation.ndjson",
        3_840,
    ),
    (
        "three-fit-auto-minimum-precomparison-2026-11-10/chrome157-observation.ndjson",
        11_520,
    ),
    (
        "four-fit-auto-minimum-precomparison-2026-11-11/chrome157-observation.ndjson",
        11_520,
    ),
    (
        "five-fit-auto-minimum-precomparison-2026-11-11/chrome157-observation.ndjson.gz",
        34_560,
    ),
    (
        "six-fit-auto-minimum-precomparison-2026-11-12/chrome157-observation.ndjson.gz",
        11_520,
    ),
    (
        "positions-4-6-auto-minimum-precomparison-2026-11-10/chrome157-observation.ndjson",
        8_640,
    ),
];

const MIXED: [(&str, usize); 6] = [
    (
        "one-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome157-one-fit-mixed-observation.ndjson.gz",
        120_960,
    ),
    (
        "two-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome-observation.ndjson.gz",
        92_160,
    ),
    (
        "three-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome157-three-fit-mixed-observation.ndjson.gz",
        138_240,
    ),
    (
        "four-fit-mixed-auto-minimum-precomparison-2026-11-12/chrome157-four-fit-mixed-observation.ndjson.gz",
        138_240,
    ),
    (
        "five-fit-mixed-auto-minimum-precomparison-2026-11-12/chrome157-five-fit-mixed-observation.ndjson.gz",
        414_720,
    ),
    (
        "mixed-auto-minimum-precomparison-2026-11-12/chrome157-mixed-minimum-observation.ndjson.gz",
        138_240,
    ),
];

#[test]
fn intrinsic_rows_spanned_by_text_match_recorded_chrome_scenes() {
    for (path, scenes) in UNIFORM {
        compare(path, scenes, 7);
    }
    let (path, scenes) = MIXED[1];
    compare(path, scenes, 31);
}

#[test]
#[ignore = "기록한 장면 1,129,920개를 모두 비교한다"]
fn every_recorded_chrome_scene_matches() {
    for (path, scenes) in UNIFORM.into_iter().chain(MIXED) {
        compare(path, scenes, 1);
    }
}
