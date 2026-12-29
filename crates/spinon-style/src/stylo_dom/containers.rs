//! 일반 블록의 계산값과 같은 문서의 Flex 배치에서 얻은 내용 크기로만 기준 상자를 등록한다.

use app_units::Au;
use euclid::default::Size2D;
use style::{
    properties::{ComputedValues, longhands::box_sizing::computed_value::T as BoxSizing},
    servo_arc::Arc,
    values::computed::{ContainerType, Display},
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
        let flex_item = parent.is_some_and(|p| p.clone_display() == Display::Flex)
            && kind != ContainerType::NORMAL;
        if style.writing_mode.is_vertical()
            || style.clone_display() != Display::Block
            || !flex_item && parent.is_some_and(|p| p.clone_display() != Display::Block)
            || element.is_html_image()
            || style.get_box().clone_float().is_floating()
        {
            return if kind == ContainerType::NORMAL {
                Ok(QuerySize::default())
            } else {
                Err(invalid())
            };
        }
        if flex_item {
            use style::properties::longhands::flex_direction::computed_value::T as Direction;
            let sizes = element.view.flex_sizes.as_ref().ok_or_else(invalid)?;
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
            let column = matches!(
                parent.clone_flex_direction(),
                Direction::Column | Direction::ColumnReverse
            );
            output.block_kind = match (column, kind) {
                (true, ContainerType::SIZE) => ComputedBlockKind::FlexColumnSize,
                (true, ContainerType::INLINE_SIZE) => ComputedBlockKind::FlexColumnInlineSize,
                (false, ContainerType::INLINE_SIZE) => ComputedBlockKind::FlexInlineSize,
                (false, ContainerType::SIZE)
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
                || output.block_kind == ComputedBlockKind::FlexColumnSize)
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
