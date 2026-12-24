use std::collections::BTreeMap;

use spinon_core::NodeId;

use super::{
    GRID_MAX_TRACKS, GridAutoTrackSize, GridContainerInput, GridTrackLengthPercentage,
    GridTrackMaxSizingFunction, GridTrackMinSizingFunction, GridTrackSize,
};
use crate::{
    GridAutoFlow, GridItemInput, GridPlacementInput, LayoutError, LayoutInput, LayoutNode,
    LayoutPosition,
};

/// 일반 Grid에서 엔진에 넘길 수 없는 입력만 거부합니다. 배치와 크기는 엔진이 CSS 규칙대로 정합니다.
pub(super) fn validate(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    node: &LayoutNode,
    container: &GridContainerInput,
    hidden: &BTreeMap<NodeId, bool>,
    accepts_positioned: bool,
) -> Result<(), LayoutError> {
    for (property, tracks) in [
        ("grid-template-columns", container.columns.as_slice()),
        ("grid-template-rows", container.rows.as_slice()),
        ("grid-auto-columns", auto_tracks(&container.auto_columns)),
        ("grid-auto-rows", auto_tracks(&container.auto_rows)),
    ] {
        if !tracks.iter().all(is_finite) {
            return Err(LayoutError::InvalidGridTrackList {
                node: node.id,
                property,
            });
        }
        limit_tracks(node.id, property, tracks.len())?;
    }
    super::validate_auto_repeat_line_metadata_budget(node.id, container, input, index)?;

    // 엔진은 줄 번호를 정해진 범위로 잘라 내므로, 범위를 넘을 수 있는 Grid는 미리 거부한다.
    let areas = container.template_areas.as_ref();
    let area_columns = areas.map_or(0, |areas| usize::from(areas.columns));
    let area_rows = areas.map_or(0, |areas| usize::from(areas.rows));
    let mut columns = Extent::new(container.columns.len().max(area_columns));
    let mut rows = Extent::new(container.rows.len().max(area_rows));
    let mut automatic = 0_usize;
    let mut automatic_span = (1, 1);
    let column_flow = matches!(
        container.auto_flow,
        GridAutoFlow::Column | GridAutoFlow::ColumnDense
    );
    for child in node.children.iter().filter(|child| !hidden[child]) {
        let position = input.positioning.get(child).map(|item| item.position);
        if matches!(
            position,
            Some(LayoutPosition::Absolute | LayoutPosition::Fixed)
        ) {
            if !accepts_positioned {
                return Err(LayoutError::UnsupportedGridPositionedItem(*child));
            }
            // 흐름을 벗어난 상자는 칸을 차지하지 않으므로 트랙을 늘리지 않는다.
            continue;
        }
        let auto = GridItemInput::default();
        let item = input.grid_items.get(child).unwrap_or(&auto);
        let column = columns.include(&item.column_start, &item.column_end);
        let row = rows.include(&item.row_start, &item.row_end);
        let (flow, cross) = if column_flow {
            (column, row)
        } else {
            (row, column)
        };
        match (flow.placed, cross.placed) {
            (true, true) => {}
            // 한 축의 위치만 정한 항목은 앞 항목을 피해 다른 축으로 한 칸씩 밀릴 수 있다.
            (true, false) => {
                let extent = if column_flow { &mut rows } else { &mut columns };
                extent.stacked = extent.stacked.saturating_add(cross.span);
            }
            (false, true) => {
                let extent = if column_flow { &mut columns } else { &mut rows };
                extent.stacked = extent.stacked.saturating_add(flow.span);
            }
            (false, false) => {
                automatic += 1;
                automatic_span = (
                    automatic_span.0.max(flow.span),
                    automatic_span.1.max(cross.span),
                );
            }
        }
    }
    let (flow, cross) = if column_flow {
        (&mut columns, rows.explicit)
    } else {
        (&mut rows, columns.explicit)
    };
    let per_line = (cross / automatic_span.1).max(1);
    flow.stacked = flow.stacked.saturating_add(
        automatic
            .div_ceil(per_line)
            .saturating_mul(automatic_span.0),
    );
    // `auto-fill`과 `auto-fit`의 반복 횟수는 배치할 때 정해지므로 배치한 뒤에 검사한다.
    if !repeats_automatically(container) {
        limit_tracks(node.id, "grid-auto-columns", columns.total())?;
        limit_tracks(node.id, "grid-auto-rows", rows.total())?;
    }
    if node.children.len() > usize::from(u16::MAX) {
        return Err(LayoutError::GridTrackExpansionOverflow(node.id));
    }
    Ok(())
}

/// 트랙의 수가 컨테이너의 크기에 따라 달라지는 Grid인지 돌려준다.
pub(crate) fn repeats_automatically(container: &GridContainerInput) -> bool {
    container.placement_mode == super::GridPlacementMode::Css
        && (container.columns_auto_repeat.is_some() || container.rows_auto_repeat.is_some())
}

fn limit_tracks(node: NodeId, property: &'static str, count: usize) -> Result<(), LayoutError> {
    if count > GRID_MAX_TRACKS {
        return Err(LayoutError::GridTrackLimitExceeded {
            node,
            property,
            count,
            maximum: GRID_MAX_TRACKS,
        });
    }
    Ok(())
}

/// 한 축에 필요한 트랙 수를 넉넉하게 센다.
struct Extent {
    explicit: usize,
    /// 첫 줄 앞에 생길 수 있는 트랙 수
    before: usize,
    /// 첫 줄부터 마지막 항목까지의 트랙 수
    after: usize,
    /// 자동 배치로 쌓일 수 있는 트랙 수
    stacked: usize,
    /// 줄을 지정한 항목이 있는지
    placed: bool,
}

struct AxisPlacement {
    placed: bool,
    span: usize,
}

impl Extent {
    fn new(explicit: usize) -> Self {
        Self {
            explicit,
            before: 0,
            after: explicit,
            stacked: 0,
            placed: false,
        }
    }

    fn include(&mut self, start: &GridPlacementInput, end: &GridPlacementInput) -> AxisPlacement {
        let span = [start, end]
            .into_iter()
            .map(|placement| match placement {
                GridPlacementInput::Span(count) => *count as usize,
                // 없는 이름은 명시한 줄 바깥에서 센다.
                GridPlacementInput::SpanNamed { count, .. } => {
                    self.explicit.saturating_add(*count as usize)
                }
                _ => 1,
            })
            .max()
            .unwrap_or(1);
        let mut placed = false;
        for placement in [start, end] {
            let line = match placement {
                GridPlacementInput::Line(line) => i64::from(*line),
                GridPlacementInput::NamedLine { occurrence, .. } => {
                    let outside = i64::try_from(self.explicit).unwrap_or(i64::MAX);
                    i64::from(*occurrence).saturating_add(outside * i64::from(occurrence.signum()))
                }
                _ => continue,
            };
            placed = true;
            let distance = usize::try_from(line.unsigned_abs()).unwrap_or(usize::MAX);
            let reach = distance.saturating_add(span - 1);
            if line < 0 {
                self.before = self.before.max(reach.saturating_sub(self.explicit));
            } else {
                self.after = self.after.max(reach);
                self.before = self.before.max(span - 1);
            }
        }
        self.placed |= placed;
        if !placed {
            self.after = self.after.max(span);
        }
        AxisPlacement { placed, span }
    }

    fn total(&self) -> usize {
        if !self.placed {
            // 자동 항목은 첫 줄부터 채우므로 명시한 트랙과 겹친다.
            return self.after.max(self.stacked);
        }
        self.after
            .saturating_add(self.before)
            .saturating_add(self.stacked)
    }
}

fn auto_tracks(tracks: &GridAutoTrackSize) -> &[GridTrackSize] {
    match tracks {
        GridAutoTrackSize::TrackList(tracks) => tracks,
        GridAutoTrackSize::Auto | GridAutoTrackSize::LengthPx(_) => &[],
    }
}

fn is_finite(track: &GridTrackSize) -> bool {
    let valid = |value: f32| value.is_finite() && value >= 0.;
    match track {
        GridTrackSize::LengthPx(value)
        | GridTrackSize::Percentage(value)
        | GridTrackSize::Fraction(value)
        | GridTrackSize::FitContent(
            GridTrackLengthPercentage::LengthPx(value)
            | GridTrackLengthPercentage::Percentage(value),
        ) => valid(*value),
        GridTrackSize::MinMax { min, max } => {
            (match min {
                GridTrackMinSizingFunction::LengthPx(value)
                | GridTrackMinSizingFunction::Percentage(value) => valid(*value),
                _ => true,
            }) && (match max {
                GridTrackMaxSizingFunction::LengthPx(value)
                | GridTrackMaxSizingFunction::Percentage(value)
                | GridTrackMaxSizingFunction::Fraction(value) => valid(*value),
                _ => true,
            })
        }
        _ => true,
    }
}
