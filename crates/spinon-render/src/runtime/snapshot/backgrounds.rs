use super::RuntimeRenderSnapshot;
use crate::runtime::{
    RuntimeBackgroundLayer, RuntimeBackgroundPaint, RuntimeBackgroundPlace, RuntimeMaskedRect,
    RuntimeRenderBox, RuntimeRenderError, RuntimeRenderText, RuntimeTextBackground, snap_to_pixel,
};

impl RuntimeRenderSnapshot {
    /// 상자가 자리로 가리키는 배경 그림을 정합니다. 한 상자의 것은 위에 있는 것부터 놓습니다.
    pub fn with_backgrounds(
        mut self,
        layers: Vec<RuntimeBackgroundLayer>,
    ) -> Result<Self, RuntimeRenderError> {
        self.backgrounds = layers.into();
        let mut places = self.boxes.iter().map(background_range);
        if !places.all(|place| self.backgrounds.get(place).is_some()) {
            return Err(RuntimeRenderError::InvalidGradient);
        }
        Ok(self)
    }

    /// 이 문서의 배경에서 참조하는 PNG를 그리기 전에 연결합니다.
    pub fn bind_background_bitmaps(
        &mut self,
        images: &std::collections::BTreeMap<String, crate::RuntimeBackgroundBitmap>,
    ) -> Result<(), String> {
        if self
            .backgrounds
            .iter()
            .any(|layer| matches!(layer.image, crate::RuntimeBackgroundImage::GraphPng { .. }))
        {
            for layer in std::sync::Arc::make_mut(&mut self.backgrounds) {
                layer.bind_bitmap(images)?;
            }
        }
        Ok(())
    }

    pub fn has_backgrounds(&self) -> bool {
        !self.backgrounds.is_empty() || self.texts.iter().any(|text| !text.backgrounds().is_empty())
    }

    /// 상자의 배경에 놓은 그림을 아래에 있는 것부터 구합니다. `bounds`는 조상과 화면이 자른 범위이고
    /// `scale`은 CSS 1px이 차지하는 가로와 세로 픽셀 수입니다.
    pub fn background_paints(
        &self,
        item: &RuntimeRenderBox,
        bounds: [i32; 4],
        scale: [f64; 2],
    ) -> Vec<RuntimeBackgroundPaint> {
        let layers = self.backgrounds.get(background_range(item));
        let layers = layers.unwrap_or_default();
        if layers.is_empty() {
            return Vec::new();
        }
        let background = RuntimeBackgroundPlace {
            layers,
            color: item.paint().color(),
            frame: item.frame_css_px(),
            part: item.frame_css_px(),
            border: item.border(),
            radii: item.corner_radii(),
            frame_radii: item.corner_radii(),
            owner: item.node_id(),
            is_inline: false,
        };
        let place = self.box_place(item.node_id());
        if let Some(map) = place.map() {
            let mask = place.screen_mask(item.clip_css_px(), item.rounded_clip(), scale);
            let paints = background.mapped_paints(map, &mask, self.page_px(scale), scale);
            return self.with_ink_masks(paints, place, [0; 2], scale);
        }
        let mask = place.rounded_mask(item.rounded_clip(), scale);
        let paints = background.paints_inside(&mask, bounds, self.page_px(scale), scale);
        self.with_ink_masks(paints, place, [0; 2], scale)
    }

    /// 문단의 글자 사이에 놓은 그러데이션에서 보이는 부분입니다. 칠할 자리는 문서의 픽셀로, 층은 `origin`에서 잽니다.
    /// `origin`은 문단의 원점이 놓인 픽셀이고 `bounds`는 조상과 화면이 자른 범위입니다. 보이지 않으면 없습니다.
    pub fn text_background_paint(
        &self,
        text: &RuntimeRenderText,
        background: &RuntimeTextBackground,
        origin: [i32; 2],
        bounds: [i32; 4],
        scale: [f64; 2],
    ) -> Option<RuntimeBackgroundPaint> {
        let place = self.text_place(text.node_id());
        let mask = place.rounded_mask(text.rounded_clip(), scale);
        let [across, down] = origin;
        let rects = background.paint.rects.iter().map(|rect| {
            let [left, top, right, bottom] = rect.edges;
            RuntimeMaskedRect {
                edges: [left + across, top + down, right + across, bottom + down],
                ..*rect
            }
        });
        let paint = RuntimeBackgroundPaint {
            rects: rects
                .flat_map(|rect| mask.split_covered(rect, bounds))
                .collect(),
            fills: background.paint.fills.clone(),
        };
        self.with_ink_masks(vec![paint], place, origin, scale).pop()
    }

    /// 스크롤해서 볼 수 있는 부분까지 담은 문서의 너비와 높이입니다. 화면보다 작지 않습니다.
    fn page_px(&self, scale: [f64; 2]) -> [f64; 2] {
        let viewport = [self.viewport_css_px.width(), self.viewport_css_px.height()];
        let extent = self.page.as_ref().map(|page| page.extent_css_px());
        let extent = extent.unwrap_or(viewport);
        [0, 1].map(|axis| {
            let length = f64::from(viewport[axis].max(extent[axis]));
            f64::from(snap_to_pixel(length * scale[axis]))
        })
    }
}

pub(in crate::runtime) fn background_range(item: &RuntimeRenderBox) -> std::ops::Range<usize> {
    let [start, end] = item.backgrounds.map(|at| at as usize);
    start..end
}
