use bytemuck::{Pod, Zeroable};
use spinon_render::{RuntimeRenderSnapshot, RuntimeShadowPaint};
use std::ops::Range;

use super::{ColorEncoding, CssToSurfaceMapping, srgb_to_linear};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct ShadowVertex {
    position: [f32; 2],
    /// 그림자가 보일 수 있는 자리가 픽셀을 덮은 비율
    coverage: f32,
}

/// 그림자 하나를 셰이더에 전하는 값입니다. `shadow.wgsl`의 `Shadow`와 배치가 같습니다.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct ShadowUniform {
    edges: [f32; 4],
    radii_x: [f32; 4],
    radii_y: [f32; 4],
    color: [f32; 4],
    /// 표준 편차. 0이면 흐리지 않는다.
    deviation: f32,
    is_inset: f32,
    padding: [f32; 2],
}

pub(crate) struct ShadowGeometry {
    pub(crate) vertices: Vec<ShadowVertex>,
    pub(crate) uniforms: Vec<ShadowUniform>,
    /// `uniforms`와 같은 순서로 놓은 정점의 범위
    ranges: Vec<Range<u32>>,
    /// 상자마다 바깥 그림자와 안쪽 그림자가 놓인 자리
    boxes: Vec<[Range<usize>; 2]>,
}

impl ShadowGeometry {
    /// 상자의 그림자를 그리는 순서로 놓은 번호와 정점입니다.
    pub(crate) fn draws(
        &self,
        box_index: usize,
        is_inset: bool,
    ) -> impl Iterator<Item = (usize, Range<u32>)> {
        let shadows = self.boxes.get(box_index);
        let shadows = shadows.map(|shadows| shadows[usize::from(is_inset)].clone());
        shadows
            .into_iter()
            .flatten()
            .map(|index| (index, self.ranges[index].clone()))
    }
}

pub(crate) fn build_shadow_geometry(
    scene: &RuntimeRenderSnapshot,
    [width, height]: [u32; 2],
    color_encoding: ColorEncoding,
) -> Result<ShadowGeometry, String> {
    let mapping = CssToSurfaceMapping::new(scene, width, height);
    let mut geometry = ShadowGeometry {
        vertices: Vec::new(),
        uniforms: Vec::new(),
        ranges: Vec::new(),
        boxes: Vec::with_capacity(scene.boxes().len()),
    };
    for item in scene.boxes() {
        let place = scene.box_place(item.node_id());
        let item = &place.shown_box(item);
        let rect = item.frame_css_px();
        let [left, top] = [rect.x(), rect.y()].map(f64::from);
        let [right, bottom] = [
            left + f64::from(rect.width()),
            top + f64::from(rect.height()),
        ];
        let outer = mapping.snap([left, top, right, bottom]);
        let mapping = mapping.placed(place);
        let bounds =
            super::intersection(mapping.snap_clip(item.clip_css_px()), mapping.visible_px());
        let scale = <[f64; 2]>::from(mapping.surface_px_per_css());
        let mut add = |is_inset| {
            let start = geometry.uniforms.len();
            for paint in scene.shadow_paints(item, outer, bounds, scale, is_inset) {
                geometry.append(&paint, mapping, color_encoding)?;
            }
            Ok::<_, String>(start..geometry.uniforms.len())
        };
        let shadows = [add(false)?, add(true)?];
        geometry.boxes.push(shadows);
    }
    Ok(geometry)
}

impl ShadowGeometry {
    fn append(
        &mut self,
        paint: &RuntimeShadowPaint,
        mapping: CssToSurfaceMapping,
        color_encoding: ColorEncoding,
    ) -> Result<(), String> {
        let end = |vertices: &[ShadowVertex]| {
            u32::try_from(vertices.len())
                .map_err(|_| "그림자의 정점 번호가 범위를 넘었습니다".to_owned())
        };
        let start = end(&self.vertices)?;
        for piece in &paint.rects {
            let [left, top, right, bottom] = piece.edges;
            let vertex = |x: i32, y: i32| ShadowVertex {
                position: [mapping.px_to_ndc(x, 0), mapping.px_to_ndc(y, 1)],
                coverage: piece.coverage,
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
        self.ranges.push(start..end(&self.vertices)?);
        let encode: fn(f32) -> f32 = match color_encoding {
            ColorEncoding::Linear => srgb_to_linear,
            ColorEncoding::Srgb => |channel| channel,
        };
        let color = paint.color;
        let (edges, radii, deviation, is_inset) = paint
            .blur
            .map_or(([0.0; 4], [[0.0; 2]; 4], 0.0, false), |blur| {
                (blur.edges, blur.radii, blur.deviation, blur.is_inset)
            });
        self.uniforms.push(ShadowUniform {
            // 셰이더는 화면의 픽셀에서 흐림을 구한다.
            edges: mapping.to_screen(edges),
            radii_x: radii.map(|radius| radius[0] as f32),
            radii_y: radii.map(|radius| radius[1] as f32),
            color: [
                encode(color.red()),
                encode(color.green()),
                encode(color.blue()),
                color.alpha(),
            ],
            deviation: deviation as f32,
            is_inset: f32::from(u8::from(is_inset)),
            padding: [0.0; 2],
        });
        Ok(())
    }
}
