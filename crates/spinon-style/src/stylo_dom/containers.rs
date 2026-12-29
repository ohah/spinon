//! 일반 블록의 계산값과 같은 문서의 Flex·Grid 배치에서 얻은 내용 크기로만 기준 상자를 등록한다.

use app_units::Au;
use euclid::default::Size2D;
use style::{
    properties::{ComputedValues, longhands::box_sizing::computed_value::T as BoxSizing},
    servo_arc::Arc,
    values::computed::{ContainerType, Display, GridLine, GridTemplateAreas},
};

use super::{
    StyloElement,
    cascade::{
        ComputedBlockKind, ComputedCssDimension as Dimension, ComputedCssMaxSize as MaxSize,
        ComputedCssPosition, ComputedCssSpacingValue as Space, ComputedElementStyle,
        CssCascadeError,
    },
};

pub(super) type QuerySize = Size2D<Option<Au>>;

#[derive(Default)]
pub(super) struct Containers<'a> {
    active: Vec<StyloElement<'a>>,
}

fn percentage(fraction: f32, basis: Option<f32>) -> Option<f32> {
    if fraction == 0. {
        Some(0.)
    } else {
        Some(fraction * basis?)
    }
}

fn space(value: Space, width: Option<f32>) -> Option<f32> {
    match value {
        Space::LengthPx(px) => Some(px),
        Space::Percentage(fraction) => percentage(fraction, width),
        Space::Auto => Some(0.),
        _ => None,
    }
}

fn length(value: Dimension, basis: Option<f32>) -> Option<f32> {
    match value {
        Dimension::LengthPx(px) => Some(px),
        Dimension::Percentage(fraction) => percentage(fraction, basis),
        _ => None,
    }
}

fn content_size(
    output: &ComputedElementStyle,
    parent: QuerySize,
    border_box: bool,
    horizontal: bool,
) -> Option<Au> {
    let sizes = output.layout_dimensions;
    let padding = output.layout_spacing.padding;
    let border = output.layout_border;
    let width = parent.width.map(Au::to_f32_px);
    let (size, min, max, basis, start, end, lines) = if horizontal {
        (
            sizes.width,
            sizes.min_width,
            sizes.max_width,
            width,
            padding.left,
            padding.right,
            border.left + border.right,
        )
    } else {
        (
            sizes.height,
            sizes.min_height,
            sizes.max_height,
            parent.height.map(Au::to_f32_px),
            padding.top,
            padding.bottom,
            border.top + border.bottom,
        )
    };
    // 위아래 패딩의 비율도 가로 내용 길이에 상대적이다.
    let edges = if border_box || size == Dimension::Auto {
        space(start, width)? + space(end, width)? + lines
    } else {
        0.
    };
    let preferred = if size == Dimension::Auto {
        if !horizontal
            || output.layout_aspect_ratio.is_some()
            || !matches!(
                output.layout_position,
                ComputedCssPosition::Static | ComputedCssPosition::Relative
            )
        {
            return None;
        }
        let margin = output.layout_spacing.margin;
        let available = width? - space(margin.left, width)? - space(margin.right, width)?;
        if border_box {
            available
        } else {
            available - edges
        }
    } else {
        length(size, basis)?
    };
    let lower = if min == Dimension::Auto {
        0.
    } else {
        length(min, basis)?
    };
    let upper = match max {
        MaxSize::None => f32::INFINITY,
        MaxSize::LengthPx(px) => px,
        MaxSize::Percentage(fraction) => percentage(fraction, basis)?,
        _ => return None,
    };
    // 최대를 먼저 적용한다. 충돌할 때 최소 크기가 우선한다.
    let limited = preferred.min(upper).max(lower);
    let px = if border_box {
        (limited - edges).max(0.)
    } else {
        limited
    };
    (px.is_finite() && (0.0..=1_000_000.).contains(&px)).then(|| Au::from_f32_px(px))
}

// 음수 선은 명시한 영역이 추가한 칸까지 포함해 끝에서 센다.
// 실제 배치에는 원래의 선을 넘기고 여기서는 고정 트랙 안에 있는지만 확인한다.
fn covered_tracks(
    start: GridLine,
    end: GridLine,
    tracks: usize,
    areas: usize,
    implicit: bool,
) -> bool {
    if !start.ident.0.as_str().is_empty() || !end.ident.0.as_str().is_empty() {
        return false;
    }
    let Ok(count) = i32::try_from(tracks.max(areas)) else {
        return false;
    };
    let line = |edge: &GridLine| {
        if edge.is_auto() || edge.is_span {
            return None;
        }
        let n = i64::from(edge.line_num);
        Some(if n < 0 { i64::from(count) + 2 + n } else { n })
    };
    let span = |edge: &GridLine| {
        if edge.is_auto() {
            1
        } else {
            i64::from(edge.line_num)
        }
    };
    let (first, last) = match (line(&start), line(&end)) {
        (Some(a), Some(b)) => (a, b),
        (Some(a), None) => (a, a + span(&end)),
        (None, Some(b)) => (b - span(&start), b),
        // 양쪽에 기준 선이 없으면 배치가 어느 칸을 골라도 길이가 고정돼야 한다.
        (None, None) => {
            return implicit
                && !(start.is_span && end.is_span)
                && usize::try_from(span(&start).max(span(&end)))
                    .is_ok_and(|n| n <= super::cascade::MAX_COMPUTED_GRID_TRACKS);
        }
    };
    if first >= last {
        return false;
    }
    if implicit {
        // 양 끝에서 추가하는 암시 트랙도 기존 축별 상한에 포함한다.
        let extent = last.max(i64::from(count) + 1) - first.min(1);
        return usize::try_from(extent)
            .is_ok_and(|n| n <= super::cascade::MAX_COMPUTED_GRID_TRACKS);
    }
    first >= 1 && usize::try_from(last - 1).is_ok_and(|n| n <= tracks)
}

// 어느 칸에 놓일지 예측하지 않고, 그 축에서 선택할 수 있는 트랙 길이를 확인한다.
fn fixed_axis(
    tracks: style::values::computed::GridTemplateComponent,
    automatic: style::values::computed::ImplicitGridTracks,
    start: GridLine,
    end: GridLine,
    areas: usize,
) -> bool {
    use style::values::{
        computed::{GridTemplateComponent, TrackBreadth, TrackSize, length_percentage::Unpacked},
        generics::grid::{RepeatCount, TrackListValue},
    };
    let fixed = |size: &TrackSize| {
        matches!(
            size,
            TrackSize::Breadth(TrackBreadth::Breadth(value))
                if matches!(value.unpack(), Unpacked::Length(_))
        )
    };
    let implicit = !automatic.0.is_empty() && automatic.0.iter().all(fixed);
    let list = match tracks {
        GridTemplateComponent::None => return covered_tracks(start, end, 0, areas, implicit),
        GridTemplateComponent::TrackList(list) => list,
        _ => return false,
    };
    // 반복 본문만 확인하고 실제 칸 수를 센다. 트랙 전개는 원래의 배치 경로에 맡긴다.
    let tracks = list.values.iter().try_fold(0_usize, |total, entry| {
        let n = match entry {
            TrackListValue::TrackSize(size) if fixed(size) => 1,
            TrackListValue::TrackRepeat(repeat) => {
                let RepeatCount::Number(n) = repeat.count else {
                    return None;
                };
                if n <= 0 || repeat.track_sizes.is_empty() || !repeat.track_sizes.iter().all(fixed)
                {
                    return None;
                }
                repeat
                    .track_sizes
                    .len()
                    .checked_mul(usize::try_from(n).ok()?)?
            }
            _ => return None,
        };
        total
            .checked_add(n)
            .filter(|v| *v <= super::cascade::MAX_COMPUTED_GRID_TRACKS)
    });
    tracks.is_some_and(|count| covered_tracks(start, end, count, areas, implicit))
}

fn fixed_grid(parent: &ComputedValues, item: &ComputedValues) -> bool {
    let (columns, rows) = match parent.clone_grid_template_areas() {
        GridTemplateAreas::Areas(value) => (value.0.width as usize, value.0.strings.len()),
        GridTemplateAreas::None => (0, 0),
    };
    fixed_axis(
        parent.clone_grid_template_columns(),
        parent.clone_grid_auto_columns(),
        item.clone_grid_column_start(),
        item.clone_grid_column_end(),
        columns,
    ) && fixed_axis(
        parent.clone_grid_template_rows(),
        parent.clone_grid_auto_rows(),
        item.clone_grid_row_start(),
        item.clone_grid_row_end(),
        rows,
    )
}

fn grid_item_kind(
    parent: &ComputedValues,
    item: &ComputedValues,
    output: &ComputedElementStyle,
    both_axes: bool,
) -> ComputedBlockKind {
    use style::values::specified::align::AlignFlags;
    let empty = |dimension, first, last, own: AlignFlags, inherited: AlignFlags| {
        if dimension != Dimension::Auto {
            return false;
        }
        let align = if own.value() == AlignFlags::AUTO {
            inherited.value()
        } else {
            own.value()
        };
        first == Space::Auto
            || last == Space::Auto
            || !matches!(align, AlignFlags::NORMAL | AlignFlags::STRETCH)
    };
    let margin = output.layout_spacing.margin;
    let justify = parent.clone_justify_items().computed.0;
    ComputedBlockKind::GridContainerItem {
        both_axes,
        empty_width: empty(
            output.layout_dimensions.width,
            margin.left,
            margin.right,
            item.clone_justify_self().0,
            justify.0,
        ),
        empty_height: both_axes
            && empty(
                output.layout_dimensions.height,
                margin.top,
                margin.bottom,
                item.clone_align_self().0,
                parent.clone_align_items().0,
            ),
    }
}

impl<'a> Containers<'a> {
    pub(super) fn enter(
        &mut self,
        element: StyloElement<'a>,
        output: &mut ComputedElementStyle,
        style: &Arc<ComputedValues>,
        parent: Option<&ComputedValues>,
        containing_block: QuerySize,
    ) -> Result<QuerySize, CssCascadeError> {
        let kind = style.clone_container_type();
        let node = output.node_id;
        let invalid = || CssCascadeError::UnsupportedComputedProperty {
            node,
            property: "container-type",
            value: "기준 상자는 가로 쓰기의 일반 블록이며 조회 축의 내용 크기가 확정되어야 합니다"
                .into(),
        };
        let measured_item = parent
            .is_some_and(|p| matches!(p.clone_display(), Display::Flex | Display::Grid))
            && kind != ContainerType::NORMAL;
        if style.writing_mode.is_vertical()
            || style.clone_display() != Display::Block
            || !measured_item && parent.is_some_and(|p| p.clone_display() != Display::Block)
            || element.is_html_image()
            || style.get_box().clone_float().is_floating()
        {
            return if kind == ContainerType::NORMAL {
                Ok(QuerySize::default())
            } else {
                Err(invalid())
            };
        }
        if measured_item {
            use style::properties::longhands::flex_direction::computed_value::T as Direction;
            let sizes = element.view.container_sizes.as_ref().ok_or_else(invalid)?;
            let parent = parent.ok_or_else(invalid)?;
            if parent.writing_mode.is_vertical()
                || !matches!(
                    output.layout_position,
                    ComputedCssPosition::Static | ComputedCssPosition::Relative
                )
                || output.layout_aspect_ratio.is_some()
            {
                return Err(invalid());
            }
            let grid = parent.clone_display() == Display::Grid;
            if grid && !fixed_grid(parent, style) {
                return Err(invalid());
            }
            let column = matches!(
                parent.clone_flex_direction(),
                Direction::Column | Direction::ColumnReverse
            );
            output.block_kind = match (grid, column, kind) {
                (true, _, ContainerType::SIZE | ContainerType::INLINE_SIZE) => {
                    grid_item_kind(parent, style, output, kind == ContainerType::SIZE)
                }
                (false, true, ContainerType::SIZE) => ComputedBlockKind::FlexColumnSize,
                (false, true, ContainerType::INLINE_SIZE) => {
                    ComputedBlockKind::FlexColumnInlineSize
                }
                (false, false, ContainerType::INLINE_SIZE) => ComputedBlockKind::FlexInlineSize,
                (false, false, ContainerType::SIZE)
                    if output.layout_dimensions.height != Dimension::Auto =>
                {
                    ComputedBlockKind::FlexSize
                }
                _ => return Err(invalid()),
            };
            let Some(&[width, height]) = sizes.get(&node) else {
                // 측정 대기를 실제 0px로 등록하면 (width:0px) 조건이 잠깐 활성화된다.
                self.expose(element, style, QuerySize::default(), invalid)?;
                return Ok(QuerySize::new(Some(Au(0)), Some(Au(0))));
            };
            if ![width, height]
                .into_iter()
                .all(|px| (0.0..=1_000_000.).contains(&px))
            {
                return Err(invalid());
            }
            let height = (output.layout_dimensions.height != Dimension::Auto
                || matches!(
                    output.block_kind,
                    ComputedBlockKind::FlexColumnSize
                        | ComputedBlockKind::GridContainerItem {
                            both_axes: true,
                            ..
                        }
                ))
            .then(|| Au::from_f32_px(height));
            let size = QuerySize::new(Some(Au::from_f32_px(width)), height);
            return self.register(element, style, size, invalid);
        }
        // 절대·고정 위치의 포함 블록은 DOM 부모의 내용 영역과 다를 수 있다.
        let basis = match output.layout_position {
            ComputedCssPosition::Absolute | ComputedCssPosition::Fixed => QuerySize::default(),
            _ => containing_block,
        };
        let border_box = style.clone_box_sizing() == BoxSizing::BorderBox;
        // 비율의 기준은 바로 위 블록이다. Stylo가 조회하는 조상과 구별한다.
        let size = QuerySize::new(
            content_size(output, basis, border_box, true),
            content_size(output, basis, border_box, false),
        );
        if kind == ContainerType::NORMAL {
            return Ok(size);
        }
        if kind == ContainerType::SIZE
            && output.layout_dimensions.height == Dimension::Auto
            && output.layout_aspect_ratio.is_none()
            && matches!(
                output.layout_position,
                ComputedCssPosition::Static | ComputedCssPosition::Relative
            )
        {
            // 최소 높이가 적용돼도 자동 높이의 세로 조건은 0이고 비율 기준은 비어 있다.
            self.register(
                element,
                style,
                QuerySize::new(size.width, Some(Au(0))),
                invalid,
            )?;
            return Ok(size);
        }
        self.register(element, style, size, invalid)
    }

    fn register(
        &mut self,
        element: StyloElement<'a>,
        style: &Arc<ComputedValues>,
        size: QuerySize,
        invalid: impl Fn() -> CssCascadeError + Copy,
    ) -> Result<QuerySize, CssCascadeError> {
        let kind = style.clone_container_type();
        let width = size.width.ok_or_else(invalid)?;
        let height = if kind == ContainerType::SIZE {
            Some(size.height.ok_or_else(invalid)?)
        } else if kind == ContainerType::INLINE_SIZE {
            None
        } else {
            return Err(invalid());
        };
        self.expose(element, style, QuerySize::new(Some(width), height), invalid)?;
        Ok(size)
    }

    fn expose(
        &mut self,
        element: StyloElement<'a>,
        style: &Arc<ComputedValues>,
        query: QuerySize,
        invalid: impl FnOnce() -> CssCascadeError,
    ) -> Result<(), CssCascadeError> {
        let data = element.data();
        if data.data_present.get() {
            return Err(invalid());
        }
        self.active.push(element);
        data.style_data.borrow_mut().styles.primary = Some(style.clone());
        data.query_size.set(query);
        data.data_present.set(true);
        Ok(())
    }
}

impl Drop for Containers<'_> {
    fn drop(&mut self) {
        // 실패 경로도 포함한다. 다음 문서 변경에서 이전 크기나 규칙 트리를 참조하지 않는다.
        for element in &self.active {
            let data = element.data();
            data.data_present.set(false);
            data.query_size.set(Size2D::new(None, None));
            data.style_data.borrow_mut().styles.primary = None;
        }
    }
}
