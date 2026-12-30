use std::sync::Arc;

use spinon_core::{
    DocumentGeneration, DocumentRevision, EnvironmentRevision, IntrinsicSizeRevision, NodeId,
    RenderTreeRevision, ScrollStateRevision, StyleRevision,
};

use super::{CssRect, CssSize};

mod background;
mod border;
mod dashes;
mod error;
mod gradient;
mod image;
mod ink;
mod native_button;
mod outline;
mod page;
mod paint;
mod pixel_map;
mod pointer;
mod presented_frame_registry;
mod rounded;
mod scroll;
mod scroll_boxes;
mod scroll_gesture;
mod scroll_gesture_session;
mod scroll_input_queue;
mod scroll_place;
mod shadow;
mod snapshot;
mod sticky_box;
mod text;
mod transformed_box;
mod turned;
mod viewport;

pub use background::{
    RuntimeBackgroundBitmap, RuntimeBackgroundBox, RuntimeBackgroundBrush, RuntimeBackgroundEdges,
    RuntimeBackgroundFill, RuntimeBackgroundImage, RuntimeBackgroundLayer, RuntimeBackgroundPaint,
    RuntimeBackgroundPlace, RuntimeBackgroundRepeat, RuntimeBackgroundTile,
};
pub use border::{
    RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle, RuntimePixelRect, snap_edges,
    snap_to_pixel,
};
pub use error::RuntimeRenderError;
pub use gradient::{
    RuntimeGradient, RuntimeGradientDirection, RuntimeGradientField, RuntimeGradientShape,
    RuntimeGradientStop, RuntimeLength, RuntimePlacedGradient, RuntimeRadialSize,
};
pub use image::RuntimeImageResourceKey;
pub use image::{
    RuntimeImageObjectFit, RuntimeImageObjectPosition, RuntimeImageObjectStyle,
    RuntimeImageSampling, RuntimeRenderImage,
};
pub use ink::{RuntimeInk, RuntimeInkMask, RuntimeTextInk};
pub use native_button::RuntimeNativeButton;
pub use outline::RuntimeOutline;
pub use page::RuntimePage;
pub use paint::{RuntimePaint, RuntimeSrgbColor};
pub use pixel_map::RuntimePixelMap;
pub use pointer::{RuntimeCursor, RuntimePointer};
pub use presented_frame_registry::{
    RuntimeButtonClick, RuntimeButtonInputError, RuntimeButtonSession, RuntimeConfirmedFrame,
    RuntimeConfirmedFrameError, RuntimeConfirmedFrameRegistry, RuntimeFrameId,
    RuntimePresentationToken, RuntimeSurfaceGeneration,
};

pub use rounded::{
    RuntimeCornerRadii, RuntimeMaskedRect, RuntimeRoundedClip, RuntimeRoundedMask,
    rounded_pixel_rects,
};
pub use scroll::{
    RuntimeOverscrollBehavior, RuntimeScrollClipLayer, RuntimeScrollContainer,
    RuntimeScrollInputPolicy, RuntimeScrollRenderMetadata,
};
#[cfg(feature = "c12-5-sticky-fixture-test")]
pub use scroll::{RuntimeStickyConstraint, RuntimeStickyEdge};
pub use scroll_boxes::{
    RuntimeMover, RuntimeScrollBox, RuntimeScrollBoxes, RuntimeScrollState, RuntimeScrollTarget,
};
pub use scroll_gesture::{RuntimeScrollDeltaChange, RuntimeScrollDeltaOutcome};
pub use scroll_gesture_session::{
    RuntimeGestureAxes, RuntimeScrollGestureBegin, RuntimeScrollGestureCancelReason,
    RuntimeScrollGestureError, RuntimeScrollGestureOutcome, RuntimeScrollGesturePanSample,
    RuntimeScrollGestureSession, RuntimeScrollGestureState, RuntimeScrollGestureTerminal,
    RuntimeTouchAction,
};
pub use scroll_input_queue::{
    RuntimeScrollGestureBeginDisposition, RuntimeScrollGestureIdentity,
    RuntimeScrollGestureInputQueue, RuntimeScrollGestureTerminalKind,
    RuntimeScrollInputQueueAdmission, RuntimeScrollInputQueueDiagnostics,
    RuntimeScrollInputQueueError, RuntimeScrollInputQueueEvent, RuntimeScrollMomentumPhase,
    RuntimeScrollWheelSample, RuntimeScrollWheelSource, RuntimeScrollWheelUnit,
};
pub use scroll_place::{RuntimeScrollPlace, RuntimeSubpixel};
pub use shadow::{RuntimeBoxShadow, RuntimeShadowBlur, RuntimeShadowPaint};
pub use sticky_box::RuntimeStickyBox;
pub use text::{
    RuntimeBlankArea, RuntimeGlyphBitmap, RuntimeRenderText, RuntimeTextBackground,
    RuntimeTextRect, RuntimeTextStep, snap_text_origin,
};
pub use transformed_box::{RuntimeScreenMask, RuntimeTransformedBox};
pub use viewport::RuntimePageScaleTransform;

#[cfg(test)]
#[path = "runtime/scroll_gesture_session_tests.rs"]
mod scroll_gesture_session_tests;

#[cfg(test)]
#[path = "runtime/scroll_input_queue_tests.rs"]
mod scroll_input_queue_tests;

#[cfg(test)]
#[path = "runtime/presented_frame_registry_tests.rs"]
mod presented_frame_registry_tests;

#[cfg(test)]
#[path = "runtime/text_tests.rs"]
mod text_tests;

/// 한 CSS 좌표축에서 허용되는 반열린 clipping interval입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssAxisClip {
    min: f32,
    max: f32,
}

impl CssAxisClip {
    pub fn new(min: f32, max: f32) -> Result<Self, RuntimeRenderError> {
        if !min.is_finite() || !max.is_finite() || max < min {
            return Err(RuntimeRenderError::InvalidClip);
        }
        Ok(Self { min, max })
    }

    pub const fn min(self) -> f32 {
        self.min
    }

    pub const fn max(self) -> f32 {
        self.max
    }

    pub fn intersect(self, other: Self) -> Self {
        Self {
            min: self.min.max(other.min),
            max: self.max.min(other.max).max(self.min.max(other.min)),
        }
    }

    fn contains(self, value: f32) -> bool {
        value >= self.min && value < self.max
    }
}

/// 오른쪽과 아래로 옮긴 사각형입니다.
fn moved_rect(rect: CssRect, [across, down]: [f32; 2]) -> CssRect {
    let moved = CssRect::new(
        rect.x() + across,
        rect.y() + down,
        rect.width(),
        rect.height(),
    );
    moved.unwrap_or(rect)
}

/// 누적한 CSS overflow clipping bounds입니다. 생략된 축은 제한하지 않습니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CssClip {
    x: Option<CssAxisClip>,
    y: Option<CssAxisClip>,
}

impl CssClip {
    pub const fn unconstrained() -> Self {
        Self { x: None, y: None }
    }

    /// 아무 점도 들어 있지 않은 범위입니다.
    pub const fn empty() -> Self {
        let nowhere = Some(CssAxisClip { min: 0.0, max: 0.0 });
        Self {
            x: nowhere,
            y: nowhere,
        }
    }

    pub const fn x(self) -> Option<CssAxisClip> {
        self.x
    }

    pub const fn y(self) -> Option<CssAxisClip> {
        self.y
    }

    pub fn with_x(mut self, clip: CssAxisClip) -> Self {
        self.x = Some(self.x.map_or(clip, |current| current.intersect(clip)));
        self
    }

    pub fn with_y(mut self, clip: CssAxisClip) -> Self {
        self.y = Some(self.y.map_or(clip, |current| current.intersect(clip)));
        self
    }

    /// 기기 픽셀로 잰 왼쪽, 위, 오른쪽, 아래 끝입니다. 제한하지 않는 축은 아주 멀리까지 엽니다. 두 축을 모두 제한하지 않으면
    /// 없습니다.
    fn edges_px(self, scale: [f64; 2]) -> Option<[f64; 4]> {
        const FAR: f64 = (1 << 24) as f64;
        if self == Self::unconstrained() {
            return None;
        }
        let ends = |axis: Option<CssAxisClip>, scale: f64| {
            axis.map_or([-FAR, FAR], |axis| {
                [axis.min, axis.max].map(|edge| f64::from(edge) * scale)
            })
        };
        let ([left, right], [top, bottom]) = (ends(self.x, scale[0]), ends(self.y, scale[1]));
        Some([left, top, right, bottom])
    }

    pub fn contains(self, x: f32, y: f32) -> bool {
        self.x.is_none_or(|clip| clip.contains(x)) && self.y.is_none_or(|clip| clip.contains(y))
    }

    pub fn intersect(self, other: Self) -> Self {
        let x = match (self.x, other.x) {
            (Some(left), Some(right)) => Some(left.intersect(right)),
            (Some(clip), None) | (None, Some(clip)) => Some(clip),
            (None, None) => None,
        };
        let y = match (self.y, other.y) {
            (Some(left), Some(right)) => Some(left.intersect(right)),
            (Some(clip), None) | (None, Some(clip)) => Some(clip),
            (None, None) => None,
        };
        Self { x, y }
    }

    /// 오른쪽과 아래로 옮긴 범위입니다.
    fn moved_by(self, [across, down]: [f32; 2]) -> Self {
        self.translated(across, down).unwrap_or(self)
    }

    pub fn translated(self, x_css_px: f32, y_css_px: f32) -> Result<Self, RuntimeRenderError> {
        if !x_css_px.is_finite() || !y_css_px.is_finite() {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        let x = self
            .x
            .map(|clip| CssAxisClip::new(clip.min() + x_css_px, clip.max() + x_css_px))
            .transpose()?;
        let y = self
            .y
            .map(|clip| CssAxisClip::new(clip.min() + y_css_px, clip.max() + y_css_px))
            .transpose()?;
        Ok(Self { x, y })
    }
}

/// 한 runtime 장면이 사용한 문서·스타일·환경 입력 revision입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeRenderKey {
    generation: DocumentGeneration,
    document_revision: DocumentRevision,
    render_tree_revision: RenderTreeRevision,
    style_revision: StyleRevision,
    environment_revision: EnvironmentRevision,
    intrinsic_size_revision: IntrinsicSizeRevision,
    scroll_state_revision: ScrollStateRevision,
}

impl RuntimeRenderKey {
    pub const fn new(
        generation: DocumentGeneration,
        document_revision: DocumentRevision,
        render_tree_revision: RenderTreeRevision,
        style_revision: StyleRevision,
        environment_revision: EnvironmentRevision,
    ) -> Self {
        Self {
            generation,
            document_revision,
            render_tree_revision,
            style_revision,
            environment_revision,
            intrinsic_size_revision: IntrinsicSizeRevision::INITIAL,
            scroll_state_revision: ScrollStateRevision::INITIAL,
        }
    }

    pub const fn with_intrinsic_size_revision(mut self, revision: IntrinsicSizeRevision) -> Self {
        self.intrinsic_size_revision = revision;
        self
    }

    pub const fn with_scroll_state_revision(mut self, revision: ScrollStateRevision) -> Self {
        self.scroll_state_revision = revision;
        self
    }

    pub const fn generation(self) -> DocumentGeneration {
        self.generation
    }

    pub const fn document_revision(self) -> DocumentRevision {
        self.document_revision
    }

    pub const fn render_tree_revision(self) -> RenderTreeRevision {
        self.render_tree_revision
    }

    pub const fn style_revision(self) -> StyleRevision {
        self.style_revision
    }

    pub const fn environment_revision(self) -> EnvironmentRevision {
        self.environment_revision
    }

    pub const fn intrinsic_size_revision(self) -> IntrinsicSizeRevision {
        self.intrinsic_size_revision
    }

    pub const fn scroll_state_revision(self) -> ScrollStateRevision {
        self.scroll_state_revision
    }

    pub(crate) fn matches_text_source(self, other: Self) -> bool {
        self.generation == other.generation
            && self.document_revision == other.document_revision
            && self.render_tree_revision == other.render_tree_revision
            && self.style_revision == other.style_revision
            && self.environment_revision == other.environment_revision
            && self.intrinsic_size_revision == other.intrinsic_size_revision
    }
}

/// DOM 요소 또는 익명 텍스트 항목 하나의 불변 배치와 그리기 정보입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeRenderBox {
    anonymous_text_owner: Option<NodeId>,
    node_id: NodeId,
    frame_css_px: CssRect,
    paint: RuntimePaint,
    border: RuntimeBorder,
    corner_radii: RuntimeCornerRadii,
    native_button: Option<RuntimeNativeButton>,
    rounded_clip: Option<u32>,
    /// 장면의 그림자 목록에서 이 상자의 것이 놓인 자리
    shadows: [u32; 2],
    /// 장면의 배경 목록에서 이 상자의 것이 놓인 자리
    backgrounds: [u32; 2],
    paint_order: u32,
    hit_test_order: u32,
    paint_clip_css_px: CssClip,
    hit_test_clip_css_px: CssClip,
}

impl RuntimeRenderBox {
    pub const fn new(
        node_id: NodeId,
        frame_css_px: CssRect,
        paint: RuntimePaint,
        paint_order: u32,
    ) -> Self {
        Self {
            node_id,
            frame_css_px,
            paint,
            anonymous_text_owner: None,
            border: RuntimeBorder::none(),
            corner_radii: RuntimeCornerRadii::NONE,
            native_button: None,
            rounded_clip: None,
            shadows: [0; 2],
            backgrounds: [0; 2],
            paint_order,
            hit_test_order: paint_order,
            paint_clip_css_px: CssClip::unconstrained(),
            hit_test_clip_css_px: CssClip::unconstrained(),
        }
    }

    /// 익명 텍스트 항목은 자신의 위치에 그리되 입력은 소유 요소에 전달합니다.
    pub const fn anonymous_text(
        node_id: NodeId,
        owner: NodeId,
        frame: CssRect,
        paint_order: u32,
    ) -> Self {
        let mut item = Self::new(node_id, frame, RuntimePaint::None, paint_order);
        item.anonymous_text_owner = Some(owner);
        item
    }

    pub const fn anonymous_text_owner(self) -> Option<NodeId> {
        self.anonymous_text_owner
    }

    /// Paint 순서와 독립된 CSS hit-test 우선순위를 지정합니다.
    pub const fn with_hit_test_order(mut self, order: u32) -> Self {
        self.hit_test_order = order;
        self
    }

    pub const fn with_border(mut self, border: RuntimeBorder) -> Self {
        self.border = border;
        self
    }

    /// 배경과 테두리, 입력 영역의 모서리를 둥글게 합니다.
    pub const fn with_corner_radii(mut self, radii: RuntimeCornerRadii) -> Self {
        self.corner_radii = radii;
        self
    }

    /// 배경과 테두리 대신 단추의 모양을 그립니다. 그림자와 입력 영역은 그대로 상자를 따릅니다.
    pub const fn with_native_button(mut self, button: Option<RuntimeNativeButton>) -> Self {
        self.native_button = button;
        self
    }

    pub const fn with_clip(mut self, clip_css_px: CssClip) -> Self {
        self.paint_clip_css_px = clip_css_px;
        self.hit_test_clip_css_px = clip_css_px;
        self
    }

    pub const fn with_hit_test_clip(mut self, clip_css_px: CssClip) -> Self {
        self.hit_test_clip_css_px = clip_css_px;
        self
    }

    /// 상자와 자르는 범위를 오른쪽과 아래로 옮깁니다.
    fn moved_by(self, by: [f32; 2]) -> Self {
        Self {
            frame_css_px: moved_rect(self.frame_css_px, by),
            paint_clip_css_px: self.paint_clip_css_px.moved_by(by),
            hit_test_clip_css_px: self.hit_test_clip_css_px.moved_by(by),
            ..self
        }
    }

    pub const fn with_frame_css_px(mut self, frame_css_px: CssRect) -> Self {
        self.frame_css_px = frame_css_px;
        self
    }

    pub const fn node_id(self) -> NodeId {
        self.node_id
    }

    pub const fn frame_css_px(self) -> CssRect {
        self.frame_css_px
    }

    pub const fn paint(self) -> RuntimePaint {
        self.paint
    }

    pub const fn border(self) -> RuntimeBorder {
        self.border
    }

    pub const fn native_button(self) -> Option<RuntimeNativeButton> {
        self.native_button
    }

    pub const fn corner_radii(self) -> RuntimeCornerRadii {
        self.corner_radii
    }

    /// 상자를 둥글게 자르는 영역의 번호를 정합니다.
    pub const fn with_rounded_clip(mut self, clip: Option<u32>) -> Self {
        self.rounded_clip = clip;
        self
    }

    pub const fn rounded_clip(self) -> Option<u32> {
        self.rounded_clip
    }

    /// 장면의 그림자 목록에서 이 상자의 그림자가 놓인 자리를 정합니다.
    pub const fn with_shadows(mut self, shadows: std::ops::Range<u32>) -> Self {
        self.shadows = [shadows.start, shadows.end];
        self
    }

    /// 장면의 배경 목록에서 이 상자의 그러데이션이 놓인 자리를 정합니다.
    pub const fn with_backgrounds(mut self, layers: std::ops::Range<u32>) -> Self {
        self.backgrounds = [layers.start, layers.end];
        self
    }

    pub const fn has_backgrounds(self) -> bool {
        self.backgrounds[0] < self.backgrounds[1]
    }

    pub const fn paint_order(self) -> u32 {
        self.paint_order
    }

    pub const fn hit_test_order(self) -> u32 {
        self.hit_test_order
    }

    pub const fn clip_css_px(self) -> CssClip {
        self.paint_clip_css_px
    }

    pub const fn hit_test_clip_css_px(self) -> CssClip {
        self.hit_test_clip_css_px
    }
}

/// 한 element scroll owner의 client scrollport, scrollable extent와 CSS px offset입니다.
/// Fixture provenance를 요구하지 않는 동적 runtime 장면입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeRenderSnapshot {
    key: RuntimeRenderKey,
    root_frame_css_px: Option<CssRect>,
    page: Option<Arc<RuntimePage>>,
    scroll: scroll_boxes::ScrollPositions,
    page_background: Option<[u8; 4]>,
    rounded_clips: Arc<[RuntimeRoundedClip]>,
    box_shadows: Arc<[RuntimeBoxShadow]>,
    backgrounds: Arc<[RuntimeBackgroundLayer]>,
    outlines: Arc<[RuntimeOutline]>,
    viewport_css_px: CssSize,
    page_scale_transform: Option<RuntimePageScaleTransform>,
    boxes: Arc<[RuntimeRenderBox]>,
    base_boxes: Arc<[RuntimeRenderBox]>,
    scroll_containers: Arc<[RuntimeScrollContainer]>,
    scroll_metadata: Arc<[RuntimeScrollRenderMetadata]>,
    images: Arc<[RuntimeRenderImage]>,
    texts: Arc<[RuntimeRenderText]>,
    paint_commands: Arc<[RuntimePaintCommand]>,
}

/// Runtime box paint 순서에서 opacity group 경계를 보존하는 명령입니다.
///
/// 상자의 배경과 테두리, 이미지, 글자를 따로 그립니다. 앞 상자의 이미지와 글자를 뒤따르는
/// 상자의 배경보다 나중에 그릴 수 있습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimePaintCommand {
    BeginGroup {
        opacity: f32,
    },
    /// 묶음의 바닥 전체를 한 색으로 채웁니다. `BeginGroup` 바로 뒤에만 옵니다.
    FillGroup {
        color: RuntimeSrgbColor,
    },
    /// 묶음을 닫기 직전에 선언 순서대로 적용하는 색상 함수입니다.
    FilterGroup(spinon_core::ColorFilter),
    DrawBox {
        index: usize,
    },
    DrawImage {
        index: usize,
    },
    DrawText {
        index: usize,
    },
    DrawOutline {
        index: usize,
    },
    EndGroup,
}

#[cfg(test)]
#[path = "runtime/scroll_gesture_tests.rs"]
mod scroll_gesture_tests;
#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
