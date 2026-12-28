//! 현재 cascade에서 자식 배치와 무관하게 결정된 기준 상자만 노출한다.

use app_units::Au;
use euclid::default::Size2D;
use spinon_core::NodeId;
use style::{
    properties::{ComputedValues, longhands::box_sizing::computed_value::T as BoxSizing},
    servo_arc::Arc,
    values::computed::{ContainerType, Display, MaxSize, Size},
};

use super::{StyloElement, cascade::CssCascadeError};

pub(super) type QuerySize = Size2D<Option<Au>>;

#[derive(Default)]
pub(super) struct Containers<'a> {
    active: Vec<StyloElement<'a>>,
}

fn definite(size: Size, min: Size, max: MaxSize) -> Option<Au> {
    if !matches!(min, Size::Auto) || !matches!(max, MaxSize::None) {
        return None;
    }
    let Size::LengthPercentage(length) = size else {
        return None;
    };
    let px = length.0.to_length()?.px();
    (px.is_finite() && (0.0..=1_000_000.).contains(&px)).then(|| Au::from_f32_px(px))
}

impl<'a> Containers<'a> {
    pub(super) fn enter(
        &mut self,
        element: StyloElement<'a>,
        node: NodeId,
        style: &Arc<ComputedValues>,
        parent: Option<&ComputedValues>,
    ) -> Result<(), CssCascadeError> {
        let kind = style.clone_container_type();
        if kind == ContainerType::NORMAL || style.clone_display().is_none() {
            return Ok(());
        }
        let invalid = || CssCascadeError::UnsupportedComputedProperty {
            node,
            property: "container-type",
            value: "기준 상자는 가로 쓰기의 일반 블록이며 조회 축의 내용 크기가 확정되어야 합니다"
                .into(),
        };
        if !(kind == ContainerType::SIZE || kind == ContainerType::INLINE_SIZE)
            || style.writing_mode.is_vertical()
            || style.clone_display() != Display::Block
            || parent.is_some_and(|p| p.clone_display() != Display::Block)
            || style.clone_box_sizing() != BoxSizing::ContentBox
            || element.is_html_image()
        {
            return Err(invalid());
        }
        let width = definite(
            style.clone_width(),
            style.clone_min_width(),
            style.clone_max_width(),
        )
        .ok_or_else(invalid)?;
        let height = if kind == ContainerType::SIZE {
            Some(
                definite(
                    style.clone_height(),
                    style.clone_min_height(),
                    style.clone_max_height(),
                )
                .ok_or_else(invalid)?,
            )
        } else {
            None
        };
        let data = element.data();
        if data.data_present.get() {
            return Err(invalid());
        }
        self.active.push(element);
        data.style_data.borrow_mut().styles.primary = Some(style.clone());
        data.query_size.set(Size2D::new(Some(width), height));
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
