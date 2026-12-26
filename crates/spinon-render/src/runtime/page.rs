use std::collections::BTreeSet;

use spinon_core::NodeId;

use super::{RuntimePointer, RuntimeRenderError, RuntimeScrollBoxes};

/// 화면보다 큰 문서를 스크롤하는 데 필요한 값입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimePage {
    extent: [f32; 2],
    is_scrollable: [bool; 2],
    fixed: BTreeSet<NodeId>,
    scroll_boxes: RuntimeScrollBoxes,
    pointer: RuntimePointer,
}

impl RuntimePage {
    /// `extent`는 끝까지 스크롤했을 때 보이는 오른쪽 끝과 아래 끝(CSS px)이고, `is_scrollable`은 손가락으로
    /// 움직일 수 있는 축입니다. `fixed`는 스크롤해도 화면에 붙어 있는 상자입니다.
    pub fn new(
        extent: [f32; 2],
        is_scrollable: [bool; 2],
        fixed: BTreeSet<NodeId>,
    ) -> Result<Self, RuntimeRenderError> {
        if !extent.iter().all(|edge| edge.is_finite() && *edge >= 0.0) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            extent,
            is_scrollable,
            fixed,
            scroll_boxes: RuntimeScrollBoxes::default(),
            pointer: RuntimePointer::default(),
        })
    }

    /// 문서 안에서 내용을 스크롤하는 상자를 정합니다.
    pub fn with_scroll_boxes(mut self, boxes: RuntimeScrollBoxes) -> Self {
        self.scroll_boxes = boxes;
        self
    }

    pub const fn scroll_boxes(&self) -> &RuntimeScrollBoxes {
        &self.scroll_boxes
    }

    /// 요소마다 마우스 포인터의 모양과 입력을 받는지 여부를 정합니다.
    pub fn with_pointer(mut self, pointer: RuntimePointer) -> Self {
        self.pointer = pointer;
        self
    }

    pub const fn pointer(&self) -> &RuntimePointer {
        &self.pointer
    }

    pub const fn extent_css_px(&self) -> [f32; 2] {
        self.extent
    }

    pub const fn is_scrollable(&self) -> [bool; 2] {
        self.is_scrollable
    }

    pub fn is_fixed(&self, node: NodeId) -> bool {
        self.fixed.contains(&node)
    }
}
