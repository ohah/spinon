use bytemuck::{Pod, Zeroable};
use spinon_render::{
    RuntimeBackgroundFill, RuntimeGradientField, RuntimeMaskedRect, RuntimeRenderSnapshot,
    snap_text_origin,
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

/// 상자의 배경에 놓은 그러데이션입니다.
pub(crate) struct BackgroundGeometry {
    pub(crate) vertices: Vec<BackgroundVertex>,
    /// 층과 색을 담은 값. `background.wgsl`이 읽는 차례로 놓는다.
    pub(crate) values: Vec<[f32; 4]>,
    /// 상자마다 정점의 범위
    boxes: Vec<Range<u32>>,
    /// 문단마다, 글자 사이에 놓은 그러데이션의 정점 범위
    texts: Vec<Vec<Range<u32>>>,
}

/// 층 하나가 차지하는 값의 수입니다. `background.wgsl`의 `FILL_VALUES`와 같습니다.
const FILL_VALUES: usize = 6;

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
            boxes: Vec::with_capacity(scene.boxes().len()),
            texts: Vec::with_capacity(scene.texts().len()),
        };
        for item in scene.boxes() {
            let start = geometry.next_vertex()?;
            let place = scene.box_place(item.node_id());
            let item = &place.shown_box(item);
            let mapping = mapping.placed(place);
            let bounds =
                super::intersection(mapping.snap_clip(item.clip_css_px()), mapping.visible_px());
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
                if !super::is_empty(bounds) {
                    let rects =
                        scene.text_background_rects(text, background, origin, bounds, scale);
                    geometry.append(&rects, &background.paint.fills, origin, mapping)?;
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
        let first = self.values.len();
        let mut stops = first + FILL_VALUES * fills.len();
        for fill in fills {
            self.push_fill(fill, [left, top], number(stops)?);
            stops += 2 * fill.gradient.stops.len();
        }
        for (offset, color) in fills.iter().flat_map(|fill| &fill.gradient.stops) {
            self.values.push([*offset as f32, 0.0, 0.0, 0.0]);
            self.values.push(color.map(|channel| channel as f32));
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

    fn push_fill(&mut self, fill: &RuntimeBackgroundFill, base: [i32; 2], first_stop: u32) {
        let [left, top] = base.map(f64::from);
        let area = fill.area;
        let single = |value: f64| value as f32;
        let [across, down] = fill.tiles;
        let (kind, field) = match fill.gradient.field {
            RuntimeGradientField::Linear([across, down, start]) => {
                (0.0, [across, down, start, 0.0])
            }
            RuntimeGradientField::Radial(field) => (1.0, field),
            RuntimeGradientField::Conic([x, y, from]) => (2.0, [x, y, from, 0.0]),
        };
        let repeats = if fill.gradient.repeats { 1.0 } else { 0.0 };
        self.values.extend([
            [area[0] - left, area[1] - top, area[2] - left, area[3] - top].map(single),
            [
                across.start - left,
                across.cells,
                across.density,
                across.cell_px,
            ]
            .map(single),
            [down.start - top, down.cells, down.density, down.cell_px].map(single),
            [across.filled, down.filled, kind, repeats].map(single),
            field.map(single),
            [
                first_stop as f32,
                fill.gradient.stops.len() as f32,
                0.0,
                0.0,
            ],
        ]);
    }
}
