use std::sync::Arc;

use spinon_core::{
    DocumentGeneration, DocumentRevision, IntrinsicSizeRevision, NodeId, RenderTreeRevision,
    StyleRevision,
};

use super::{CssRect, RuntimeRenderError, RuntimeRenderKey};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeImageObjectFit {
    Fill,
    Contain,
    Cover,
    None,
    ScaleDown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeImageObjectPosition {
    x_percent: f32,
    y_percent: f32,
    resolved: Option<ResolvedPosition>,
}

/// 남는 공간이 바뀌면 같은 스타일 식도 새로 풀어야 한다.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ResolvedPosition {
    space: [f32; 2],
    offset: [f32; 2],
}

impl RuntimeImageObjectPosition {
    pub fn new(x_percent: f32, y_percent: f32) -> Result<Self, String> {
        if !x_percent.is_finite() || !y_percent.is_finite() {
            return Err("object-position percentage는 유한한 수여야 합니다".to_owned());
        }
        Ok(Self {
            x_percent,
            y_percent,
            resolved: None,
        })
    }

    /// 레이아웃에서 확정한 콘텐츠 원점 기준 이동량입니다.
    pub fn offset_css_px(self) -> Option<[f32; 2]> {
        self.resolved.map(|value| value.offset)
    }

    /// 길이로 확정한 위치에는 추가로 적용할 백분율이 없습니다.
    pub const fn x_percent(self) -> f32 {
        self.x_percent
    }

    /// 길이로 확정한 위치에는 추가로 적용할 백분율이 없습니다.
    pub const fn y_percent(self) -> f32 {
        self.y_percent
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeImageSampling {
    Nearest,
    Linear,
    /// CSS `image-rendering: auto` sampling used by the Chrome 155 profile.
    LinearEncoded,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeImageObjectStyle {
    fit: RuntimeImageObjectFit,
    position: RuntimeImageObjectPosition,
    sampling: RuntimeImageSampling,
}

impl RuntimeImageObjectStyle {
    pub fn parse(fit: &str, position: &str, rendering: &str) -> Result<Self, String> {
        let mut components = position.split_whitespace();
        let x_percent = parse_percentage(components.next(), position)?;
        let y_percent = parse_percentage(components.next(), position)?;
        if components.next().is_some() {
            return Err(format!(
                "object-position은 물리 축 percentage 두 개여야 합니다: {position}"
            ));
        }
        let position = RuntimeImageObjectPosition::new(x_percent, y_percent)?;
        // 전용 입력 계약은 두 백분율과 기본 보간만 받는다.
        if rendering != "auto" {
            return Err(format!(
                "지원하지 않는 image-rendering computed value: {rendering}"
            ));
        }
        Self::with_position(fit, position, rendering)
    }

    /// 검증한 위치와 맞춤 방식을 한 그림의 스타일로 묶습니다.
    pub fn with_position(
        fit: &str,
        position: RuntimeImageObjectPosition,
        rendering: &str,
    ) -> Result<Self, String> {
        let fit = match fit {
            "fill" => RuntimeImageObjectFit::Fill,
            "contain" => RuntimeImageObjectFit::Contain,
            "cover" => RuntimeImageObjectFit::Cover,
            "none" => RuntimeImageObjectFit::None,
            "scale-down" => RuntimeImageObjectFit::ScaleDown,
            _ => return Err(format!("지원하지 않는 object-fit computed value: {fit}")),
        };
        // Chrome에서 두 키워드는 소수 배율에서도 원본 픽셀을 섞지 않는다.
        let sampling = match rendering {
            "auto" => RuntimeImageSampling::LinearEncoded,
            "pixelated" | "crisp-edges" => RuntimeImageSampling::Nearest,
            _ => {
                return Err(format!(
                    "지원하지 않는 image-rendering computed value: {rendering}"
                ));
            }
        };
        Ok(Self {
            fit,
            position,
            sampling,
        })
    }

    pub const fn fit(self) -> RuntimeImageObjectFit {
        self.fit
    }

    pub const fn position(self) -> RuntimeImageObjectPosition {
        self.position
    }

    pub const fn sampling(self) -> RuntimeImageSampling {
        self.sampling
    }
}

fn parse_percentage(component: Option<&str>, value: &str) -> Result<f32, String> {
    let component = component
        .ok_or_else(|| format!("object-position은 물리 축 percentage 두 개여야 합니다: {value}"))?;
    let number = component
        .strip_suffix('%')
        .ok_or_else(|| format!("object-position은 percentage만 지원합니다: {value}"))?;
    let parsed = number
        .parse::<f32>()
        .map_err(|_| format!("object-position percentage가 유효하지 않습니다: {value}"))?;
    if !parsed.is_finite() {
        return Err(format!(
            "object-position percentage가 유한하지 않습니다: {value}"
        ));
    }
    Ok(parsed)
}

/// 디코드 이미지 자원을 요청한 문서·연결 트리·intrinsic-size revision입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeImageResourceKey {
    generation: DocumentGeneration,
    document_revision: DocumentRevision,
    render_tree_revision: RenderTreeRevision,
    intrinsic_size_revision: IntrinsicSizeRevision,
}

impl RuntimeImageResourceKey {
    pub const fn new(
        generation: DocumentGeneration,
        document_revision: DocumentRevision,
        render_tree_revision: RenderTreeRevision,
        intrinsic_size_revision: IntrinsicSizeRevision,
    ) -> Self {
        Self {
            generation,
            document_revision,
            render_tree_revision,
            intrinsic_size_revision,
        }
    }

    pub const fn matches(self, key: RuntimeRenderKey) -> bool {
        self.generation.get() == key.generation().get()
            && self.document_revision.get() == key.document_revision().get()
            && self.render_tree_revision.get() == key.render_tree_revision().get()
            && self.intrinsic_size_revision.get() == key.intrinsic_size_revision().get()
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

    pub const fn intrinsic_size_revision(self) -> IntrinsicSizeRevision {
        self.intrinsic_size_revision
    }
}

/// 자연 크기 RGBA8 픽셀을 source revision에 묶어 전달합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeRenderImage {
    node_id: NodeId,
    source: RuntimeImageResourceKey,
    width: u32,
    height: u32,
    rgba8: Arc<[u8]>,
    object_style: Option<RuntimeImageObjectStyle>,
    object_style_revision: Option<StyleRevision>,
    // 스크롤로 원점이 달라져도 테두리 상자를 기준으로 안쪽 영역을 복원합니다.
    content_insets: [f32; 4],
}

impl RuntimeRenderImage {
    pub fn new(
        node_id: NodeId,
        source: RuntimeImageResourceKey,
        width: u32,
        height: u32,
        rgba8: Arc<[u8]>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::new_with_optional_object_style(node_id, source, width, height, rgba8, None, None)
    }

    pub fn new_with_object_style(
        node_id: NodeId,
        source: RuntimeImageResourceKey,
        width: u32,
        height: u32,
        rgba8: Arc<[u8]>,
        object_style: RuntimeImageObjectStyle,
        style_revision: StyleRevision,
    ) -> Result<Self, RuntimeRenderError> {
        Self::new_with_optional_object_style(
            node_id,
            source,
            width,
            height,
            rgba8,
            Some(object_style),
            Some(style_revision),
        )
    }

    fn new_with_optional_object_style(
        node_id: NodeId,
        source: RuntimeImageResourceKey,
        width: u32,
        height: u32,
        rgba8: Arc<[u8]>,
        object_style: Option<RuntimeImageObjectStyle>,
        object_style_revision: Option<StyleRevision>,
    ) -> Result<Self, RuntimeRenderError> {
        let expected_bytes = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(4))
            .and_then(|bytes| usize::try_from(bytes).ok());
        if width == 0 || height == 0 || expected_bytes != Some(rgba8.len()) {
            return Err(RuntimeRenderError::InvalidImageBytes(node_id));
        }
        Ok(Self {
            node_id,
            source,
            width,
            height,
            rgba8,
            object_style,
            object_style_revision,
            content_insets: [0.; 4],
        })
    }

    pub const fn node_id(&self) -> NodeId {
        self.node_id
    }

    pub const fn source(&self) -> RuntimeImageResourceKey {
        self.source
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn rgba8(&self) -> &[u8] {
        &self.rgba8
    }

    pub const fn object_style(&self) -> Option<RuntimeImageObjectStyle> {
        self.object_style
    }

    pub const fn object_style_revision(&self) -> Option<StyleRevision> {
        self.object_style_revision
    }

    pub const fn sampling(&self) -> RuntimeImageSampling {
        match self.object_style {
            Some(style) => style.sampling(),
            None => RuntimeImageSampling::Nearest,
        }
    }

    /// 배치에서 사용한 테두리와 패딩의 합을 위·오른쪽·아래·왼쪽 순으로 받습니다.
    pub fn with_content_insets_css_px(
        mut self,
        top: f32,
        right: f32,
        bottom: f32,
        left: f32,
    ) -> Result<Self, RuntimeRenderError> {
        if self.object_style.is_none()
            || [top, right, bottom, left, left + right, top + bottom]
                .into_iter()
                .any(|v| !v.is_finite() || v < 0.)
        {
            return Err(RuntimeRenderError::InvalidImageGeometry(self.node_id));
        }
        self.content_insets = [top, right, bottom, left];
        Ok(self)
    }

    /// 테두리 상자에서 콘텐츠 상자까지 위, 오른쪽, 아래, 왼쪽으로 들어간 거리입니다.
    pub const fn content_insets_css_px(&self) -> [f32; 4] {
        self.content_insets
    }

    pub(super) fn validate_border(
        &self,
        border: super::RuntimeBorder,
    ) -> Result<(), RuntimeRenderError> {
        let sides = [border.top(), border.right(), border.bottom(), border.left()];
        for (side, inset) in sides.into_iter().zip(self.content_insets) {
            if side.width_css_px() > inset
                && (self.object_style.is_some() || side.paint() != super::RuntimePaint::None)
            {
                return Err(RuntimeRenderError::UnsupportedImageBorder(self.node_id));
            }
        }
        Ok(())
    }

    /// 비어 있는 콘텐츠도 배경과 테두리를 그릴 상자는 남습니다.
    pub fn content_rect_css_px(&self, frame: CssRect) -> Result<CssRect, RuntimeRenderError> {
        let [top, right, bottom, left] = self.content_insets;
        CssRect::new(
            frame.x() + left,
            frame.y() + top,
            (frame.width() - (left + right)).max(0.),
            (frame.height() - (top + bottom)).max(0.),
        )
        .map_err(|_| RuntimeRenderError::InvalidImageGeometry(self.node_id))
    }

    /// 입력은 배치된 테두리 상자이며 결과는 자르기 전 그림의 절대 좌표입니다.
    pub fn object_rect_css_px(&self, frame: CssRect) -> Result<CssRect, RuntimeRenderError> {
        self.object_for_content(self.content_rect_css_px(frame)?)
    }

    /// 배치가 끝난 뒤에만 계산식을 평가하고, 장면에는 상대 이동량만 보관합니다.
    pub fn with_resolved_object_position(
        mut self,
        frame: CssRect,
        resolve: impl FnOnce([f32; 2]) -> Option<[f32; 2]>,
    ) -> Result<Self, RuntimeRenderError> {
        let invalid = RuntimeRenderError::InvalidImageGeometry(self.node_id);
        let content = self.content_rect_css_px(frame)?;
        let Some(mut style) = self.object_style else {
            return Err(invalid);
        };
        if content.width() <= 0. || content.height() <= 0. {
            return Err(invalid);
        }
        let (_, space) = self.fitted_geometry(content, style.fit());
        if !space.into_iter().all(f32::is_finite) {
            return Err(invalid);
        }
        let Some(offset) = resolve(space) else {
            return Err(invalid);
        };
        if !offset.into_iter().all(f32::is_finite) {
            return Err(invalid);
        }
        style.position = RuntimeImageObjectPosition {
            x_percent: 0.,
            y_percent: 0.,
            resolved: Some(ResolvedPosition { space, offset }),
        };
        self.object_style = Some(style);
        Ok(self)
    }

    fn fitted_geometry(
        &self,
        content: CssRect,
        fit: RuntimeImageObjectFit,
    ) -> ([f64; 2], [f32; 2]) {
        let fw = f64::from(content.width());
        let fh = f64::from(content.height());
        let (width, height) = self.fitted_size(fw, fh, fit);
        ([width, height], [(fw - width) as f32, (fh - height) as f32])
    }

    fn fitted_size(&self, fw: f64, fh: f64, fit: RuntimeImageObjectFit) -> (f64, f64) {
        let nw = f64::from(self.width);
        let nh = f64::from(self.height);
        let contain_scale = (fw / nw).min(fh / nh);
        let cover_scale = (fw / nw).max(fh / nh);
        match fit {
            RuntimeImageObjectFit::Fill => (fw, fh),
            RuntimeImageObjectFit::Contain => (nw * contain_scale, nh * contain_scale),
            RuntimeImageObjectFit::Cover => (nw * cover_scale, nh * cover_scale),
            RuntimeImageObjectFit::None => (nw, nh),
            RuntimeImageObjectFit::ScaleDown if contain_scale < 1.0 => {
                (nw * contain_scale, nh * contain_scale)
            }
            RuntimeImageObjectFit::ScaleDown => (nw, nh),
        }
    }

    fn object_for_content(&self, frame: CssRect) -> Result<CssRect, RuntimeRenderError> {
        let fw = f64::from(frame.width());
        let fh = f64::from(frame.height());
        let fx = f64::from(frame.x());
        let fy = f64::from(frame.y());
        if !fw.is_finite() || fw <= 0.0 || !fh.is_finite() || fh <= 0.0 {
            return Err(RuntimeRenderError::InvalidImageGeometry(self.node_id));
        }
        let Some(style) = self.object_style else {
            if fw != f64::from(self.width) || fh != f64::from(self.height) {
                return Err(RuntimeRenderError::InvalidImageFrame(self.node_id));
            }
            return Ok(frame);
        };
        let ([width, height], space) = self.fitted_geometry(frame, style.fit());
        let position = style.position();
        let (x, y) = if let Some(resolved) = position.resolved {
            if resolved.space != space {
                return Err(RuntimeRenderError::InvalidImageGeometry(self.node_id));
            }
            (
                fx + f64::from(resolved.offset[0]),
                fy + f64::from(resolved.offset[1]),
            )
        } else {
            (
                fx + (fw - width) * f64::from(position.x_percent()) / 100.,
                fy + (fh - height) * f64::from(position.y_percent()) / 100.,
            )
        };
        let rect = CssRect::new(x as f32, y as f32, width as f32, height as f32)
            .map_err(|_| RuntimeRenderError::InvalidImageGeometry(self.node_id))?;
        if ![rect.x(), rect.y(), rect.width(), rect.height()]
            .into_iter()
            .all(f32::is_finite)
            || rect.width() <= 0.0
            || rect.height() <= 0.0
            || !(rect.x() + rect.width()).is_finite()
            || !(rect.y() + rect.height()).is_finite()
        {
            return Err(RuntimeRenderError::InvalidImageGeometry(self.node_id));
        }
        Ok(rect)
    }
}
