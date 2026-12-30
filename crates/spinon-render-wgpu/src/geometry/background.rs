use bytemuck::{Pod, Zeroable};
use spinon_render::{
    RuntimeBackgroundBrush, RuntimeBackgroundFill, RuntimeGradientField, RuntimeInk,
    RuntimeInkMask, RuntimeMaskedRect, RuntimeRenderSnapshot, snap_text_origin,
};
use std::ops::Range;

use super::CssToSurfaceMapping;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct BackgroundVertex {
    position: [f32; 2],
    /// 배경이 픽셀을 덮은 비율
    coverage: f32,
    /// 화면의 픽셀에 더하면 배경의 왼쪽 위에서 잰 자리가 되는 값
    offset: [f32; 2],
    /// `values`에서 층이 시작하는 번호와 층의 수
    fills: [u32; 2],
}

/// 상자의 배경에 놓은 그러데이션과 PNG입니다.
pub(crate) struct BackgroundGeometry {
    pub(crate) vertices: Vec<BackgroundVertex>,
    /// 층과 색을 담은 값. `background.wgsl`이 읽는 차례로 놓는다.
    pub(crate) values: Vec<[f32; 4]>,
    // 장면이 소유한 RGBA 원본은 여러 상자와 인라인 조각에서 한 번만 올린다.
    bitmap_starts: std::collections::HashMap<usize, u32>,
    /// 상자마다 정점의 범위
    boxes: Vec<Range<u32>>,
    /// 문단마다, 글자 사이에 놓은 그러데이션의 정점 범위
    texts: Vec<Vec<Range<u32>>>,
}

/// 층 하나가 차지하는 값의 수입니다. `background.wgsl`의 `FILL_VALUES`와 같습니다.
const FILL_VALUES: usize = 9;
/// 값 하나에 담는 픽셀의 수입니다. `background.wgsl`의 `INK_PIXELS`와 같습니다.
const INK_PIXELS: usize = 12;

impl BackgroundGeometry {
    pub(crate) fn vertices_for_box(&self, index: usize) -> Range<u32> {
        self.boxes.get(index).cloned().unwrap_or(0..0)
    }

    pub(crate) fn vertices_in_text(&self, index: usize, number: usize) -> Range<u32> {
        let ranges = self.texts.get(index).and_then(|ranges| ranges.get(number));
        ranges.cloned().unwrap_or(0..0)
    }

    pub(crate) fn build(
        scene: &RuntimeRenderSnapshot,
        [width, height]: [u32; 2],
    ) -> Result<Self, String> {
        let mapping = CssToSurfaceMapping::new(scene, width, height);
        let scale = <[f64; 2]>::from(mapping.surface_px_per_css());
        let mut geometry = Self {
            vertices: Vec::new(),
            values: Vec::new(),
            bitmap_starts: Default::default(),
            boxes: Vec::with_capacity(scene.boxes().len()),
            texts: Vec::with_capacity(scene.texts().len()),
        };
        for item in scene.boxes() {
            let start = geometry.next_vertex()?;
            let place = scene.box_place(item.node_id());
            let item = &place.shown_box(item);
            let mapping = mapping.placed(place);
            let bounds = mapping.box_bounds(place, item.clip_css_px());
            if !super::is_empty(bounds) {
                for paint in scene.background_paints(item, bounds, scale) {
                    geometry.append(&paint.rects, &paint.fills, [0; 2], mapping)?;
                }
            }
            let end = geometry.next_vertex()?;
            geometry.boxes.push(start..end);
        }
        for text in scene.texts() {
            let place = scene.text_place(text.node_id());
            let text = &*place.shown_text(text);
            let mapping = mapping.placed(place);
            let bounds =
                super::intersection(mapping.snap_clip(text.clip_css_px()), mapping.visible_px());
            let origin = [text.origin_x_css_px(), text.origin_y_css_px()];
            let origin = [0, 1].map(|axis| {
                let snapped = snap_text_origin(f64::from(origin[axis]), scale[axis]);
                (snapped * scale[axis]).round() as i32
            });
            let mut ranges = Vec::with_capacity(text.backgrounds().len());
            for background in text.backgrounds() {
                let start = geometry.next_vertex()?;
                let paint = (!super::is_empty(bounds))
                    .then(|| scene.text_background_paint(text, background, origin, bounds, scale));
                if let Some(paint) = paint.flatten() {
                    geometry.append(&paint.rects, &paint.fills, origin, mapping)?;
                }
                ranges.push(start..geometry.next_vertex()?);
            }
            geometry.texts.push(ranges);
        }
        Ok(geometry)
    }

    fn next_vertex(&self) -> Result<u32, String> {
        let next = u32::try_from(self.vertices.len());
        next.map_err(|_| "배경의 정점 번호가 범위를 넘었습니다".to_owned())
    }

    /// `rects`는 문서의 픽셀로, `fills`는 `origin`에서 잰 픽셀로 놓여 있습니다.
    fn append(
        &mut self,
        rects: &[RuntimeMaskedRect],
        fills: &[RuntimeBackgroundFill],
        origin: [i32; 2],
        mapping: CssToSurfaceMapping,
    ) -> Result<(), String> {
        // 화면에서 먼 자리의 소수가 잘리지 않도록 칠할 자리의 왼쪽 위에서 잰다.
        let edge = |index: usize| {
            let edges = rects.iter().map(|rect| rect.edges[index] - origin[index]);
            edges.min()
        };
        let (Some(left), Some(top)) = (edge(0), edge(1)) else {
            return Ok(());
        };
        let number = |value: usize| {
            u32::try_from(value).map_err(|_| "배경의 값 번호가 범위를 넘었습니다".to_owned())
        };
        for fill in fills {
            if let RuntimeBackgroundBrush::Bitmap { image, .. } = &fill.brush {
                let bytes = image.rgba();
                let key = bytes.as_ptr() as usize;
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    self.bitmap_starts.entry(key)
                {
                    slot.insert(number(self.values.len())?);
                    self.values.extend(bytes.chunks(INK_PIXELS).map(packed));
                }
            }
        }
        let first = self.values.len();
        let mut stops = first + FILL_VALUES * fills.len();
        let mut inks = stops
            + fills
                .iter()
                .map(|fill| 2 * stops_of(fill).len())
                .sum::<usize>();
        for fill in fills {
            self.push_fill(fill, [left, top], number(stops)?, number(inks)?);
            stops += 2 * stops_of(fill).len();
            inks += ink_of(fill).map_or(0, |ink| ink.coverage.len().div_ceil(INK_PIXELS));
        }
        for (offset, color) in fills.iter().flat_map(stops_of) {
            self.values.push([*offset as f32, 0.0, 0.0, 0.0]);
            self.values.push(color.map(|channel| channel as f32));
        }
        for ink in fills.iter().filter_map(ink_of) {
            self.values
                .extend(ink.coverage.chunks(INK_PIXELS).map(packed));
        }
        let fills = [number(first)?, number(fills.len())?];
        let [across, down] = [0, 1].map(|axis| mapping.scroll_px[axis] - origin[axis]);
        let offset = [(across - left) as f32, (down - top) as f32];
        for rect in rects {
            let [left, top, right, bottom] = rect.edges;
            let vertex = |x: i32, y: i32| BackgroundVertex {
                position: [mapping.px_to_ndc(x, 0), mapping.px_to_ndc(y, 1)],
                coverage: rect.coverage,
                offset,
                fills,
            };
            let (top_left, top_right) = (vertex(left, top), vertex(right, top));
            let (bottom_left, bottom_right) = (vertex(left, bottom), vertex(right, bottom));
            self.vertices.extend_from_slice(&[
                top_left,
                bottom_left,
                top_right,
                top_right,
                bottom_left,
                bottom_right,
            ]);
        }
        Ok(())
    }

    fn push_fill(
        &mut self,
        fill: &RuntimeBackgroundFill,
        base: [i32; 2],
        first_stop: u32,
        first_ink: u32,
    ) {
        let ink = ink_of(fill).map(|ink| {
            let [across, down] = [0, 1].map(|axis| (ink.edges[axis] - base[axis]) as f32);
            let height = (ink.edges[3] - ink.edges[1]) as f32;
            (height, [across, down, first_ink as f32, ink.width() as f32])
        });
        let (ink_height, ink) = ink.unwrap_or_default();
        let [left, top] = base.map(f64::from);
        let area = fill.area;
        let single = |value: f64| value as f32;
        let [across, down] = fill.tiles;
        let (kind, field, repeats, first_stop) = match &fill.brush {
            RuntimeBackgroundBrush::Bitmap { image, size } => {
                let [w, h] = image.dimensions().map(f64::from);
                let start = self.bitmap_starts[&(image.rgba().as_ptr() as usize)];
                (3.0, [w, h, w / size[0], h / size[1]], 0.0, start)
            }
            RuntimeBackgroundBrush::Gradient(gradient) => {
                let (kind, field) = match gradient.field {
                    RuntimeGradientField::Linear([across, down, start]) => {
                        (0.0, [across, down, start, 0.0])
                    }
                    RuntimeGradientField::Radial(field) => (1.0, field),
                    RuntimeGradientField::Conic([x, y, from]) => (2.0, [x, y, from, 0.0]),
                };
                (
                    kind,
                    field,
                    if gradient.repeats { 1.0 } else { 0.0 },
                    first_stop,
                )
            }
        };
        // 돌리거나 기울인 층의 그림은 변환하기 전의 자리에서 잰다.
        let start = [0, 1].map(|axis| match fill.back {
            Some(_) => fill.tiles[axis].start,
            None => fill.tiles[axis].start - [left, top][axis],
        });
        let [a, b, c, d, ..] = fill.back.map_or([0.0; 6], |back| back.values());
        let base = fill.back.map(|back| back.point([left, top]));
        let is_turned = if base.is_some() { 1.0 } else { 0.0 };
        let [x, y] = base.unwrap_or_default();
        self.values.extend([
            [area[0] - left, area[1] - top, area[2] - left, area[3] - top].map(single),
            [start[0], across.cells, across.density, across.cell_px].map(single),
            [start[1], down.cells, down.density, down.cell_px].map(single),
            [across.filled, down.filled, kind, repeats].map(single),
            field.map(single),
            [
                first_stop as f32,
                stops_of(fill).len() as f32,
                ink_height,
                0.0,
            ],
            ink,
            [a, b, c, d].map(single),
            [x, y, is_turned, 0.0].map(single),
        ]);
    }
}

fn stops_of(fill: &RuntimeBackgroundFill) -> &[(f64, [f64; 4])] {
    match &fill.brush {
        RuntimeBackgroundBrush::Gradient(g) => &g.stops,
        RuntimeBackgroundBrush::Bitmap { .. } => &[],
    }
}

fn ink_of(fill: &RuntimeBackgroundFill) -> Option<&RuntimeInkMask> {
    match &fill.ink {
        Some(RuntimeInk::Mask(mask)) => Some(mask),
        _ => None,
    }
}

/// 마스크나 PNG의 12바이트를 성분마다 셋씩 담습니다. 실수는 2의 24제곱까지의 정수를 정확히 담습니다.
fn packed(coverage: &[u8]) -> [f32; 4] {
    let mut value = [0.0; 4];
    for (channel, coverage) in value.iter_mut().zip(coverage.chunks(3)) {
        let bytes = coverage.iter().rev();
        let packed = bytes.fold(0_u32, |packed, byte| packed << 8 | u32::from(*byte));
        *channel = packed as f32;
    }
    value
}
