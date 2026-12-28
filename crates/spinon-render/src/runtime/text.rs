use std::sync::Arc;

use spinon_core::NodeId;

use super::{
    CssClip, CssRect, RuntimeBackgroundPaint, RuntimeCornerRadii, RuntimeRenderError,
    RuntimeRenderKey, RuntimeSrgbColor, RuntimeSubpixel, RuntimeTextInk,
};

/// WGPU가 한 글리프의 단색 마스크나 원래 색을 담은 그림으로 사용할 고정 raster bitmap입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeGlyphBitmap {
    width_px: u32,
    height_px: u32,
    origin_x_px: i32,
    baseline_y_px: i32,
    left_px: i32,
    top_px: i32,
    pixels: Arc<[u8]>,
    rgba: bool,
}

impl RuntimeGlyphBitmap {
    pub fn new(
        width_px: u32,
        height_px: u32,
        origin_x_px: i32,
        baseline_y_px: i32,
        left_px: i32,
        top_px: i32,
        pixels: Arc<[u8]>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::checked(
            [width_px, height_px],
            [origin_x_px, baseline_y_px],
            [left_px, top_px],
            pixels,
            false,
        )
    }

    /// 픽셀은 알파를 미리 곱하지 않은 sRGB 순서의 RGBA입니다.
    pub fn rgba(
        size: [u32; 2],
        origin: [i32; 2],
        offset: [i32; 2],
        pixels: Arc<[u8]>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::checked(size, origin, offset, pixels, true)
    }

    fn checked(
        [width_px, height_px]: [u32; 2],
        [origin_x_px, baseline_y_px]: [i32; 2],
        [left_px, top_px]: [i32; 2],
        pixels: Arc<[u8]>,
        rgba: bool,
    ) -> Result<Self, RuntimeRenderError> {
        let expected_bytes = u64::from(width_px)
            .checked_mul(u64::from(height_px))
            .and_then(|count| count.checked_mul(if rgba { 4 } else { 1 }))
            .and_then(|pixels| usize::try_from(pixels).ok());
        if width_px == 0
            || height_px == 0
            || expected_bytes != Some(pixels.len())
            || pixels.len() > MAX_RUNTIME_GLYPH_BITMAP_BYTES
        {
            return Err(RuntimeRenderError::InvalidTextBitmap);
        }
        Ok(Self {
            width_px,
            height_px,
            origin_x_px,
            baseline_y_px,
            left_px,
            top_px,
            pixels,
            rgba,
        })
    }

    pub const fn is_rgba(&self) -> bool {
        self.rgba
    }

    pub const fn width_px(&self) -> u32 {
        self.width_px
    }

    pub const fn height_px(&self) -> u32 {
        self.height_px
    }

    pub const fn origin_x_px(&self) -> i32 {
        self.origin_x_px
    }

    pub const fn baseline_y_px(&self) -> i32 {
        self.baseline_y_px
    }

    pub const fn left_px(&self) -> i32 {
        self.left_px
    }

    pub const fn top_px(&self) -> i32 {
        self.top_px
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

/// 글자의 원점을 표면의 픽셀 모서리에 맞춥니다. 결과의 단위는 CSS px입니다.
///
/// 픽셀의 가운데가 원점보다 앞서지 않는 첫 픽셀에서 시작합니다.
pub fn snap_text_origin(origin_css_px: f64, device_scale_factor: f64) -> f64 {
    // f32로 전달된 좌표와 화면 크기의 오차가 반 픽셀을 다음 픽셀로 넘기지 않게 한다.
    const HALF_PIXEL_SLACK: f64 = 1.0 / 256.0;
    (origin_css_px * device_scale_factor - 0.5 - HALF_PIXEL_SLACK).ceil() / device_scale_factor
}

/// 문단의 글자 사이에 그리는 단색 사각형입니다. 인라인 요소의 배경과 테두리, 글자에 긋는 선에
/// 씁니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeTextRect {
    /// 문단의 원점을 기준으로 한 자리
    rect: CssRect,
    color: RuntimeSrgbColor,
    before_glyph: usize,
}

impl RuntimeTextRect {
    /// `before_glyph`번째 글자를 그리기 직전에 그립니다. 글자 수와 같으면 마지막에 그립니다.
    pub const fn new(rect: CssRect, color: RuntimeSrgbColor, before_glyph: usize) -> Self {
        Self {
            rect,
            color,
            before_glyph,
        }
    }

    pub const fn rect_css_px(self) -> CssRect {
        self.rect
    }

    pub const fn color(self) -> RuntimeSrgbColor {
        self.color
    }

    pub const fn before_glyph(self) -> usize {
        self.before_glyph
    }
}

/// 문단의 글자 사이에 그리는 그러데이션입니다. 인라인 요소의 배경에 씁니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeTextBackground {
    /// 문단의 원점에서 잰 픽셀에 칠한다.
    pub paint: RuntimeBackgroundPaint,
    /// 먼저 그릴 사각형과 글자의 개수
    pub after_rects: usize,
    pub before_glyph: usize,
}

/// 문단에서 차례로 그리는 것의 번호입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeTextStep {
    Rect(usize),
    Background(usize),
    Glyph(usize),
}

/// 하나의 paragraph raster 결과를 revision·색·clip과 함께 paint snapshot에 보관합니다.
#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeRenderText {
    node_id: NodeId,
    source: RuntimeRenderKey,
    base_origin_x_css_px: f32,
    base_origin_y_css_px: f32,
    origin_x_css_px: f32,
    origin_y_css_px: f32,
    device_scale_factor: f32,
    color: RuntimeSrgbColor,
    glyph_colors: Option<Arc<[RuntimeSrgbColor]>>,
    base_clip_css_px: CssClip,
    clip_css_px: CssClip,
    rounded_clip: Option<u32>,
    /// 글을 담은 상자를 숨겨도 남는지 여부
    outlives_owner: bool,
    glyphs: Arc<[RuntimeGlyphBitmap]>,
    rects: Arc<[RuntimeTextRect]>,
    backgrounds: Arc<[RuntimeTextBackground]>,
    /// 배경을 글자로 오려 내는 요소마다, 이 문단에서 쓸 글자와 선
    inks: Arc<[RuntimeTextInk]>,
    /// origin을 기준으로 한 입력 영역과 그 자리의 가장 안쪽 요소. 위에 있는 것을 뒤에 놓는다.
    hit_areas: Arc<[(CssRect, NodeId)]>,
    /// origin을 기준으로 한, 글자가 없는 줄의 빈 곳
    blank_areas: Arc<[RuntimeBlankArea]>,
    /// 줄의 빈 곳이 글이 아니라 글을 담은 상자의 차례에 입력을 받는지 여부
    has_blanks_behind: bool,
    /// 1픽셀 미만으로 옮긴 자리에 맞춰 그려 둔 글
    elsewhere: Arc<Vec<(RuntimeSubpixel, Self)>>,
}

/// 글자가 없어도 입력을 받는 줄의 빈 곳입니다.
///
/// Chrome처럼 줄의 영역과, 글을 담은 상자를 줄이 시작하는 자리로 옮긴 영역이 겹치는 곳에서 입력을 받습니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeBlankArea {
    pub line: CssRect,
    /// 글을 담은 상자의 모서리를 줄의 크기에 맞춘 것
    pub line_radii: RuntimeCornerRadii,
    pub container: CssRect,
    pub container_radii: RuntimeCornerRadii,
}

impl RuntimeRenderText {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        node_id: NodeId,
        source: RuntimeRenderKey,
        origin_x_css_px: f32,
        origin_y_css_px: f32,
        device_scale_factor: f32,
        color: RuntimeSrgbColor,
        clip_css_px: CssClip,
        glyphs: Vec<RuntimeGlyphBitmap>,
    ) -> Result<Self, RuntimeRenderError> {
        Self::new_inner(
            node_id,
            source,
            origin_x_css_px,
            origin_y_css_px,
            device_scale_factor,
            color,
            None,
            clip_css_px,
            glyphs,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_glyph_colors(
        node_id: NodeId,
        source: RuntimeRenderKey,
        origin_x_css_px: f32,
        origin_y_css_px: f32,
        device_scale_factor: f32,
        fallback_color: RuntimeSrgbColor,
        glyph_colors: Vec<RuntimeSrgbColor>,
        clip_css_px: CssClip,
        glyphs: Vec<RuntimeGlyphBitmap>,
    ) -> Result<Self, RuntimeRenderError> {
        if glyph_colors.len() != glyphs.len() {
            return Err(RuntimeRenderError::InvalidTextBitmap);
        }
        Self::new_inner(
            node_id,
            source,
            origin_x_css_px,
            origin_y_css_px,
            device_scale_factor,
            fallback_color,
            Some(glyph_colors.into()),
            clip_css_px,
            glyphs,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new_inner(
        node_id: NodeId,
        source: RuntimeRenderKey,
        origin_x_css_px: f32,
        origin_y_css_px: f32,
        device_scale_factor: f32,
        color: RuntimeSrgbColor,
        glyph_colors: Option<Arc<[RuntimeSrgbColor]>>,
        clip_css_px: CssClip,
        glyphs: Vec<RuntimeGlyphBitmap>,
    ) -> Result<Self, RuntimeRenderError> {
        if !origin_x_css_px.is_finite()
            || !origin_y_css_px.is_finite()
            || !device_scale_factor.is_finite()
            || device_scale_factor <= 0.0
        {
            return Err(RuntimeRenderError::InvalidTextGeometry);
        }
        let total_bytes = glyphs.iter().try_fold(0_usize, |total, glyph| {
            total.checked_add(glyph.pixels.len())
        });
        if total_bytes.is_none_or(|bytes| bytes > MAX_RUNTIME_TEXT_BYTES)
            || glyphs.len() > MAX_RUNTIME_GLYPHS
        {
            return Err(RuntimeRenderError::InvalidTextBitmap);
        }
        Ok(Self {
            node_id,
            source,
            base_origin_x_css_px: origin_x_css_px,
            base_origin_y_css_px: origin_y_css_px,
            origin_x_css_px,
            origin_y_css_px,
            device_scale_factor,
            color,
            glyph_colors,
            base_clip_css_px: clip_css_px,
            clip_css_px,
            rounded_clip: None,
            outlives_owner: false,
            glyphs: glyphs.into(),
            rects: Arc::from([]),
            backgrounds: Arc::from([]),
            inks: Arc::from([]),
            hit_areas: Arc::from([]),
            blank_areas: Arc::from([]),
            has_blanks_behind: false,
            elsewhere: Arc::default(),
        })
    }

    pub const fn node_id(&self) -> NodeId {
        self.node_id
    }

    pub const fn source(&self) -> RuntimeRenderKey {
        self.source
    }

    pub const fn origin_x_css_px(&self) -> f32 {
        self.origin_x_css_px
    }

    pub const fn origin_y_css_px(&self) -> f32 {
        self.origin_y_css_px
    }

    pub const fn device_scale_factor(&self) -> f32 {
        self.device_scale_factor
    }

    pub const fn color(&self) -> RuntimeSrgbColor {
        self.color
    }

    pub fn glyph_colors(&self) -> Option<&[RuntimeSrgbColor]> {
        self.glyph_colors.as_deref()
    }

    pub const fn clip_css_px(&self) -> CssClip {
        self.clip_css_px
    }

    /// 글자를 둥글게 자르는 영역의 번호를 정합니다.
    pub const fn with_rounded_clip(mut self, clip: Option<u32>) -> Self {
        self.rounded_clip = clip;
        self
    }

    pub const fn rounded_clip(&self) -> Option<u32> {
        self.rounded_clip
    }

    /// 글을 담은 상자를 숨겨도 글은 그립니다. 상자와 따로 그리는 층의 글에 씁니다.
    pub const fn outliving_owner(mut self) -> Self {
        self.outlives_owner = true;
        self
    }

    pub const fn outlives_owner(&self) -> bool {
        self.outlives_owner
    }

    pub(super) fn apply_scroll_transform(
        &mut self,
        scroll_x_css_px: f32,
        scroll_y_css_px: f32,
        owner_clip_css_px: CssClip,
    ) -> Result<(), RuntimeRenderError> {
        let origin_x_css_px = self.base_origin_x_css_px - scroll_x_css_px;
        let origin_y_css_px = self.base_origin_y_css_px - scroll_y_css_px;
        if !origin_x_css_px.is_finite() || !origin_y_css_px.is_finite() {
            return Err(RuntimeRenderError::InvalidTextGeometry);
        }
        self.origin_x_css_px = origin_x_css_px;
        self.origin_y_css_px = origin_y_css_px;
        // 상자를 자르는 범위는 글을 자르는 범위에도 들어 있다.
        self.clip_css_px = match self.outlives_owner {
            true => self.base_clip_css_px,
            false => self.base_clip_css_px.intersect(owner_clip_css_px),
        };
        Ok(())
    }

    pub fn glyphs(&self) -> &[RuntimeGlyphBitmap] {
        &self.glyphs
    }

    /// 글자 사이에 그릴 사각형을 그리는 순서대로 지정합니다.
    pub fn with_rects(mut self, rects: Vec<RuntimeTextRect>) -> Result<Self, RuntimeRenderError> {
        let in_order = rects.is_sorted_by_key(|rect| rect.before_glyph);
        let last = rects.last().map_or(0, |rect| rect.before_glyph);
        if !in_order || last > self.glyphs.len() || rects.len() > MAX_RUNTIME_GLYPHS {
            return Err(RuntimeRenderError::InvalidTextGeometry);
        }
        self.rects = rects.into();
        Ok(self)
    }

    pub fn rects(&self) -> &[RuntimeTextRect] {
        &self.rects
    }

    /// 글자와 사각형 사이에 그릴 그러데이션을 그리는 순서대로 지정합니다. 사각형을 먼저 지정해야 합니다.
    pub fn with_backgrounds(
        mut self,
        backgrounds: Vec<RuntimeTextBackground>,
    ) -> Result<Self, RuntimeRenderError> {
        let place = |item: &RuntimeTextBackground| (item.after_rects, item.before_glyph);
        let in_order = backgrounds.is_sorted_by_key(place);
        let (rects, glyphs) = backgrounds.last().map_or((0, 0), place);
        if !in_order || rects > self.rects.len() || glyphs > self.glyphs.len() {
            return Err(RuntimeRenderError::InvalidTextGeometry);
        }
        self.backgrounds = backgrounds.into();
        Ok(self)
    }

    pub fn backgrounds(&self) -> &[RuntimeTextBackground] {
        &self.backgrounds
    }

    /// 배경을 오려 낼 글자와 선을 요소마다 지정합니다. 없는 번호는 쓰지 않습니다.
    pub fn with_inks(mut self, inks: Vec<RuntimeTextInk>) -> Self {
        self.inks = inks.into();
        self
    }

    pub fn inks(&self) -> &[RuntimeTextInk] {
        &self.inks
    }

    /// 사각형과 그러데이션, 글자를 그리는 순서입니다.
    pub fn steps(&self) -> impl Iterator<Item = RuntimeTextStep> + '_ {
        let (mut rects, mut backgrounds, mut glyphs) = (0, 0, 0);
        std::iter::from_fn(move || {
            let next = self.backgrounds.get(backgrounds);
            if next.is_some_and(|next| next.after_rects <= rects && next.before_glyph <= glyphs) {
                backgrounds += 1;
                return Some(RuntimeTextStep::Background(backgrounds - 1));
            }
            let next = self.rects.get(rects);
            if next.is_some_and(|next| next.before_glyph <= glyphs) {
                rects += 1;
                return Some(RuntimeTextStep::Rect(rects - 1));
            }
            glyphs += 1;
            (glyphs <= self.glyphs.len()).then_some(RuntimeTextStep::Glyph(glyphs - 1))
        })
    }

    /// 글자가 차지하는 사각형을 origin 기준으로 지정합니다. 상자 밖으로 넘친 글자도 이 영역에서 소유 요소의 입력을
    /// 받습니다. 영역마다 가장 안쪽 요소를 함께 적고, 겹치면 뒤에 놓은 것이 위에 있습니다. 지정하지 않으면 상자만
    /// 입력을 받습니다.
    pub fn with_hit_areas(mut self, areas: Vec<(CssRect, NodeId)>) -> Self {
        self.hit_areas = areas.into();
        self
    }

    /// 글자가 없는 줄의 빈 곳을 origin 기준으로 지정합니다.
    pub fn with_blank_areas(mut self, areas: Vec<RuntimeBlankArea>) -> Self {
        self.blank_areas = areas.into();
        self
    }

    /// 줄의 빈 곳은 글을 담은 상자의 차례에 입력을 받게 합니다. 상자가 쌓임 맥락을 만들면 그 안에서 음수 층이 빈 곳
    /// 위에 있습니다.
    pub const fn with_blanks_behind(mut self, is_behind: bool) -> Self {
        self.has_blanks_behind = is_behind;
        self
    }

    pub(super) const fn has_blanks_behind(&self) -> bool {
        self.has_blanks_behind
    }

    /// `rest`만큼 옮긴 자리에 맞춰 그린 글을 넣어 둡니다.
    pub fn add_drawn_at(&mut self, rest: RuntimeSubpixel, text: Self) {
        Arc::make_mut(&mut self.elsewhere).push((rest, text));
    }

    pub(super) fn drawn_at(&self, rest: RuntimeSubpixel) -> Option<&Self> {
        let mut drawn = self.elsewhere.iter();
        drawn.find_map(|(at, text)| (*at == rest).then_some(text))
    }

    /// 글과 자르는 범위를 오른쪽과 아래로 옮깁니다.
    pub(super) fn moved_by(&self, by: [f32; 2]) -> Self {
        Self {
            origin_x_css_px: self.origin_x_css_px + by[0],
            origin_y_css_px: self.origin_y_css_px + by[1],
            clip_css_px: self.clip_css_px.moved_by(by),
            ..self.clone()
        }
    }

    /// 스크롤을 반영한 화면 좌표의 빈 곳입니다.
    pub(super) fn blank_areas_css_px(&self) -> impl Iterator<Item = RuntimeBlankArea> + '_ {
        self.blank_areas.iter().filter_map(|area| {
            Some(RuntimeBlankArea {
                line: self.on_screen(area.line)?,
                container: self.on_screen(area.container)?,
                ..*area
            })
        })
    }

    fn on_screen(&self, area: CssRect) -> Option<CssRect> {
        let (x, y) = (self.origin_x_css_px, self.origin_y_css_px);
        CssRect::new(x + area.x(), y + area.y(), area.width(), area.height()).ok()
    }

    /// 스크롤을 반영한 화면 좌표의 입력 영역입니다.
    pub fn hit_areas_css_px(&self) -> impl Iterator<Item = CssRect> + '_ {
        self.hit_targets_css_px().map(|(area, _)| area)
    }

    /// 입력 영역과 그 자리의 가장 안쪽 요소입니다.
    pub(super) fn hit_targets_css_px(&self) -> impl Iterator<Item = (CssRect, NodeId)> + '_ {
        let areas = self.hit_areas.iter();
        areas.filter_map(|(area, node)| Some((self.on_screen(*area)?, *node)))
    }
}

const MAX_RUNTIME_GLYPH_BITMAP_BYTES: usize = 16 * 1024 * 1024;
const MAX_RUNTIME_TEXT_BYTES: usize = 64 * 1024 * 1024;
const MAX_RUNTIME_GLYPHS: usize = 1_000_000;
