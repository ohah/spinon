//! 플랫폼 API나 GPU 자원을 포함하지 않는 불변 렌더 입력 자료형입니다.

use std::{collections::BTreeSet, error::Error, fmt};

use spinon_core::{
    DocumentGeneration, DocumentRevision, EnvironmentRevision, NodeId, RenderTreeRevision,
    StyleRevision,
};

mod color_filter;
pub use color_filter::color_matrix;
pub use spinon_core::ColorFilter;
mod runtime;
pub use runtime::{
    CssAxisClip, CssClip, RuntimeBackgroundBitmap, RuntimeBackgroundBox, RuntimeBackgroundBrush,
    RuntimeBackgroundEdges, RuntimeBackgroundFill, RuntimeBackgroundImage, RuntimeBackgroundLayer,
    RuntimeBackgroundPaint, RuntimeBackgroundPlace, RuntimeBackgroundRepeat, RuntimeBackgroundTile,
    RuntimeBlankArea, RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle, RuntimeBoxShadow,
    RuntimeButtonClick, RuntimeButtonInputError, RuntimeButtonSession, RuntimeConfirmedFrame,
    RuntimeConfirmedFrameError, RuntimeConfirmedFrameRegistry, RuntimeCornerRadii, RuntimeCursor,
    RuntimeFrameId, RuntimeGestureAxes, RuntimeGlyphBitmap, RuntimeGradient,
    RuntimeGradientDirection, RuntimeGradientField, RuntimeGradientShape, RuntimeGradientStop,
    RuntimeImageObjectFit, RuntimeImageObjectPosition, RuntimeImageObjectStyle,
    RuntimeImageResourceKey, RuntimeImageSampling, RuntimeInk, RuntimeInkMask, RuntimeLength,
    RuntimeMaskedRect, RuntimeMover, RuntimeNativeButton, RuntimeOutline,
    RuntimeOverscrollBehavior, RuntimePage, RuntimePageScaleTransform, RuntimePaint,
    RuntimePaintCommand, RuntimePixelMap, RuntimePixelRect, RuntimePlacedGradient, RuntimePointer,
    RuntimePresentationToken, RuntimeRadialSize, RuntimeRenderBox, RuntimeRenderError,
    RuntimeRenderImage, RuntimeRenderKey, RuntimeRenderSnapshot, RuntimeRenderText,
    RuntimeRoundedClip, RuntimeRoundedMask, RuntimeScreenMask, RuntimeScrollBox,
    RuntimeScrollBoxes, RuntimeScrollClipLayer, RuntimeScrollContainer, RuntimeScrollDeltaChange,
    RuntimeScrollDeltaOutcome, RuntimeScrollGestureBegin, RuntimeScrollGestureBeginDisposition,
    RuntimeScrollGestureCancelReason, RuntimeScrollGestureError, RuntimeScrollGestureIdentity,
    RuntimeScrollGestureInputQueue, RuntimeScrollGestureOutcome, RuntimeScrollGesturePanSample,
    RuntimeScrollGestureSession, RuntimeScrollGestureState, RuntimeScrollGestureTerminal,
    RuntimeScrollGestureTerminalKind, RuntimeScrollInputPolicy, RuntimeScrollInputQueueAdmission,
    RuntimeScrollInputQueueDiagnostics, RuntimeScrollInputQueueError, RuntimeScrollInputQueueEvent,
    RuntimeScrollMomentumPhase, RuntimeScrollPlace, RuntimeScrollRenderMetadata,
    RuntimeScrollState, RuntimeScrollTarget, RuntimeScrollWheelSample, RuntimeScrollWheelSource,
    RuntimeScrollWheelUnit, RuntimeShadowBlur, RuntimeShadowPaint, RuntimeSrgbColor,
    RuntimeStickyBox, RuntimeSubpixel, RuntimeSurfaceGeneration, RuntimeTextBackground,
    RuntimeTextInk, RuntimeTextRect, RuntimeTextStep, RuntimeTouchAction, RuntimeTransformedBox,
    rounded_pixel_rects, snap_edges, snap_text_origin, snap_to_pixel,
};
#[cfg(feature = "c12-5-sticky-fixture-test")]
pub use runtime::{RuntimeStickyConstraint, RuntimeStickyEdge};

/// CSS px 좌표계의 양수 viewport 크기입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssSize {
    width: f32,
    height: f32,
}

impl CssSize {
    pub fn new(width: f32, height: f32) -> Result<Self, SnapshotError> {
        if !width.is_finite() || width <= 0.0 || !height.is_finite() || height <= 0.0 {
            return Err(SnapshotError::InvalidViewport);
        }
        Ok(Self { width, height })
    }

    pub const fn width(self) -> f32 {
        self.width
    }

    pub const fn height(self) -> f32 {
        self.height
    }
}

/// CSS px 좌표계의 절대 사각형입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CssRect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl CssRect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Result<Self, SnapshotError> {
        let right = x + width;
        let bottom = y + height;
        if !x.is_finite()
            || !y.is_finite()
            || !width.is_finite()
            || width < 0.0
            || !height.is_finite()
            || height < 0.0
            || !right.is_finite()
            || !bottom.is_finite()
        {
            return Err(SnapshotError::InvalidFrame);
        }
        Ok(Self {
            x,
            y,
            width,
            height,
        })
    }

    pub const fn x(self) -> f32 {
        self.x
    }

    pub const fn y(self) -> f32 {
        self.y
    }

    pub const fn width(self) -> f32 {
        self.width
    }

    pub const fn height(self) -> f32 {
        self.height
    }

    /// 기기 픽셀로 잰 왼쪽, 위, 오른쪽, 아래 끝입니다. `scale`은 CSS 1px이 차지하는 가로와 세로 픽셀 수입니다.
    pub fn edges_px(self, scale: [f64; 2]) -> [f64; 4] {
        let [left, top] = [self.x, self.y].map(f64::from);
        let [width, height] = [self.width, self.height].map(f64::from);
        let [across, down] = scale;
        [
            left * across,
            top * down,
            (left + width) * across,
            (top + height) * down,
        ]
    }
}

/// Alpha가 255인 encoded sRGB 8-bit CSS 색입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpaqueCssSrgb {
    red: u8,
    green: u8,
    blue: u8,
}

impl OpaqueCssSrgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    pub const fn red(self) -> u8 {
        self.red
    }

    pub const fn green(self) -> u8 {
        self.green
    }

    pub const fn blue(self) -> u8 {
        self.blue
    }
}

/// S04 고정 입력을 계산한 Stylo 스타일 종류입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComputedStyleProfileId {
    S04FlexPaintV1,
}

/// 레이아웃 엔진에 전달한 제한 속성 집합입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutProjectionId {
    TaffyFlexSubsetV1,
}

/// 장면에 전달한 페인트 속성 집합입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaintProfileId {
    OpaqueBackgroundColorV1,
}

/// 고정 fixture와 Chromium oracle을 추적하기 위한 출처입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticRenderSource {
    pub document_generation: DocumentGeneration,
    pub document_revision: DocumentRevision,
    pub render_tree_revision: RenderTreeRevision,
    pub style_revision: StyleRevision,
    pub environment_revision: EnvironmentRevision,
    pub intrinsic_size_revision: spinon_core::IntrinsicSizeRevision,
    pub computed_style_profile: ComputedStyleProfileId,
    pub layout_projection: LayoutProjectionId,
    pub paint_profile: PaintProfileId,
    pub fixture_id: String,
    pub fixture_sha256: [u8; 32],
    pub stylesheet_sha256: [u8; 32],
    pub chromium_reference_id: String,
    pub chromium_reference_sha256: [u8; 32],
}

/// 한 노드의 프레임, 단색 페인트 및 전역 순서입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticRenderBox {
    node_id: NodeId,
    frame_css_px: CssRect,
    paint: OpaqueCssSrgb,
    paint_order: u32,
}

impl StaticRenderBox {
    pub const fn new(
        node_id: NodeId,
        frame_css_px: CssRect,
        paint: OpaqueCssSrgb,
        paint_order: u32,
    ) -> Self {
        Self {
            node_id,
            frame_css_px,
            paint,
            paint_order,
        }
    }

    pub const fn node_id(self) -> NodeId {
        self.node_id
    }

    pub const fn frame_css_px(self) -> CssRect {
        self.frame_css_px
    }

    pub const fn paint(self) -> OpaqueCssSrgb {
        self.paint
    }

    pub const fn paint_order(self) -> u32 {
        self.paint_order
    }
}

/// GPU 표면으로 변환하기 전의 불변 전체 장면입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticRenderSnapshot {
    source: StaticRenderSource,
    viewport_css_px: CssSize,
    boxes: Vec<StaticRenderBox>,
}

impl StaticRenderSnapshot {
    pub fn new(
        source: StaticRenderSource,
        viewport_css_px: CssSize,
        boxes: Vec<StaticRenderBox>,
    ) -> Result<Self, SnapshotError> {
        let mut node_ids = BTreeSet::new();
        for (index, render_box) in boxes.iter().enumerate() {
            if !node_ids.insert(render_box.node_id) {
                return Err(SnapshotError::DuplicateNode(render_box.node_id));
            }
            if usize::try_from(render_box.paint_order).ok() != Some(index) {
                return Err(SnapshotError::InvalidPaintOrder);
            }
        }
        if boxes.is_empty() {
            return Err(SnapshotError::EmptyScene);
        }
        Ok(Self {
            source,
            viewport_css_px,
            boxes,
        })
    }

    pub const fn source(&self) -> &StaticRenderSource {
        &self.source
    }

    pub const fn viewport_css_px(&self) -> CssSize {
        self.viewport_css_px
    }

    pub fn boxes(&self) -> &[StaticRenderBox] {
        &self.boxes
    }

    /// CSS px 점을 포함하는 box 중 가장 큰 `paint_order`를 반환합니다.
    ///
    /// 불변 fixture snapshot에 기록된 순서만 따릅니다. CSS 쌓임 맥락·clip·transform이나
    /// 실제 표시 frame의 이벤트 target 규칙은 구현하지 않습니다.
    pub fn hit_test_css_point(&self, x: f32, y: f32) -> Option<&StaticRenderBox> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }

        self.boxes.iter().rev().find(|render_box| {
            let frame = render_box.frame_css_px();
            x >= frame.x()
                && x < frame.x() + frame.width()
                && y >= frame.y()
                && y < frame.y() + frame.height()
        })
    }
}

/// 불완전하거나 모순된 snapshot을 만든 이유입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotError {
    InvalidViewport,
    InvalidFrame,
    DuplicateNode(NodeId),
    InvalidPaintOrder,
    EmptyScene,
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidViewport => formatter.write_str("렌더 viewport는 유한한 양수여야 합니다"),
            Self::InvalidFrame => {
                formatter.write_str("렌더 프레임은 유한하고 크기가 음수가 아니어야 합니다")
            }
            Self::DuplicateNode(node) => write!(formatter, "렌더 노드 {node}가 중복됩니다"),
            Self::InvalidPaintOrder => formatter.write_str("paint_order가 0부터 연속이어야 합니다"),
            Self::EmptyScene => formatter.write_str("렌더 장면에 노드가 없습니다"),
        }
    }
}

impl Error for SnapshotError {}

#[cfg(test)]
mod tests;
