use bytemuck::{Pod, Zeroable};
use spinon_render::{
    CssAxisClip, CssClip, CssSize, RuntimePaint, RuntimeRenderSnapshot, RuntimeRoundedMask,
    RuntimeScrollPlace, RuntimeSrgbColor, rounded_pixel_rects, snap_edges,
};
use std::ops::Range;

mod background;
mod image;
mod shadow;
pub(crate) use background::{BackgroundGeometry, BackgroundVertex};
pub(crate) use image::{ImageGeometry, ImageVertex, build_image_geometry};
pub(crate) use shadow::{ShadowGeometry, ShadowUniform, ShadowVertex, build_shadow_geometry};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

pub(crate) struct ColoredGeometry {
    pub(crate) vertices: Vec<Vertex>,
    ranges: Vec<BoxRanges>,
    outlines: Vec<Range<u32>>,
}

/// 상자 하나의 정점입니다. 테두리의 조각끼리는 겹치지 않고 배경 위에 놓입니다.
struct BoxRanges {
    background: Range<u32>,
    border: Range<u32>,
}

impl ColoredGeometry {
    pub(crate) fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            ranges: Vec::new(),
            outlines: Vec::new(),
        }
    }

    /// 아래에 있는 배경과 그 위에 놓이는 테두리의 정점입니다. 둥근 상자는 배경에 테두리까지 담습니다.
    pub(crate) fn layers_for_box(&self, index: usize) -> [Range<u32>; 2] {
        self.ranges.get(index).map_or([0..0, 0..0], |ranges| {
            [ranges.background.clone(), ranges.border.clone()]
        })
    }

    pub(crate) fn outline(&self, index: usize) -> Range<u32> {
        self.outlines.get(index).cloned().unwrap_or(0..0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ColorEncoding {
    Linear,
    Srgb,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct CssToSurfaceMapping {
    viewport: CssSize,
    surface_width: u32,
    surface_height: u32,
    physical_scale: Option<f32>,
    /// 내용을 왼쪽과 위로 옮긴 거리. 자리는 옮기기 전의 픽셀로 맞추고 화면의 좌표로 바꿀 때만 뺀다.
    scroll_px: [i32; 2],
    /// 내용이 보이는 화면의 왼쪽, 위, 오른쪽, 아래 픽셀. 스크롤 상자 안에서는 그 상자의 창으로 좁아진다.
    view_px: [i32; 4],
}

impl CssToSurfaceMapping {
    pub(crate) fn new(
        scene: &RuntimeRenderSnapshot,
        surface_width: u32,
        surface_height: u32,
    ) -> Self {
        Self {
            viewport: scene.viewport_css_px(),
            surface_width,
            surface_height,
            physical_scale: scene
                .page_scale_transform()
                .map(|transform| transform.physical_scale()),
            scroll_px: [0; 2],
            view_px: [
                0,
                0,
                surface_width.cast_signed(),
                surface_height.cast_signed(),
            ],
        }
    }

    /// 문서와 스크롤 상자가 움직인 만큼 옮기고, 스크롤 상자의 창 밖은 보이지 않게 합니다.
    pub(crate) fn placed(self, place: RuntimeScrollPlace<'_>) -> Self {
        let view_px = place.ports().fold(self.view_px, |view, (clip, scroll)| {
            let port = self.snap_clip(clip);
            let on_screen = |side: usize| port[side].saturating_sub(scroll[side % 2]);
            intersection(view, [0, 1, 2, 3].map(on_screen))
        });
        Self {
            scroll_px: place.scroll_px(),
            view_px,
            ..self
        }
    }

    /// 미리 그려 둔 글이 놓인 자리로 옮깁니다.
    pub(crate) fn placed_text(self, place: RuntimeScrollPlace<'_>) -> Self {
        Self {
            scroll_px: place.text_scroll_px(),
            ..self.placed(place)
        }
    }

    /// 상자의 그림자와 배경을 그릴 범위입니다. 변환한 상자에서는 칠할 조각이 자르는 범위를 이미 따릅니다.
    pub(crate) fn box_bounds(self, place: RuntimeScrollPlace<'_>, clip: CssClip) -> [i32; 4] {
        match place.map() {
            Some(_) => self.view_px,
            None => intersection(self.snap_clip(clip), self.visible_px()),
        }
    }

    /// 화면에 보이는 내용의 왼쪽, 위, 오른쪽, 아래 픽셀입니다. 스크롤하지 않은 문서의 픽셀로 잽니다.
    pub(crate) fn visible_px(self) -> [i32; 4] {
        [0, 1, 2, 3].map(|side| self.view_px[side].saturating_add(self.scroll_px[side % 2]))
    }

    /// 문서의 픽셀로 잰 왼쪽, 위, 오른쪽, 아래 끝을 화면의 픽셀로 바꿉니다.
    pub(crate) fn to_screen(self, edges: [f64; 4]) -> [f32; 4] {
        let [across, down] = self.scroll_px.map(f64::from);
        let [left, top, right, bottom] = edges;
        [left - across, top - down, right - across, bottom - down].map(|edge| edge as f32)
    }

    /// 문서의 픽셀을 표면 좌표로 바꿉니다. `axis`가 0이면 가로, 1이면 세로입니다.
    pub(crate) fn px_to_ndc(self, px: i32, axis: usize) -> f32 {
        let size = [self.surface_width, self.surface_height][axis];
        let part = 2.0 * f64::from(px - self.scroll_px[axis]) / f64::from(size);
        (if axis == 0 { part - 1.0 } else { 1.0 - part }) as f32
    }

    /// 화면에 보이는 문서의 왼쪽, 위, 오른쪽, 아래 끝(CSS px)입니다.
    pub(crate) fn visible_css(self) -> [f64; 4] {
        self.to_css(self.visible_px())
    }

    /// CSS 1px이 차지하는 표면 픽셀 수를 가로와 세로로 반환합니다.
    pub(crate) fn surface_px_per_css(self) -> (f64, f64) {
        self.physical_scale.map_or_else(
            || {
                (
                    f64::from(self.surface_width) / f64::from(self.viewport.width()),
                    f64::from(self.surface_height) / f64::from(self.viewport.height()),
                )
            },
            |scale| (f64::from(scale), f64::from(scale)),
        )
    }

    /// CSS 좌표로 쓴 사각형의 네 끝을 가장 가까운 픽셀 경계로 옮깁니다.
    fn snap(self, [left, top, right, bottom]: [f64; 4]) -> [i32; 4] {
        let (scale_x, scale_y) = self.surface_px_per_css();
        snap_edges([
            left * scale_x,
            top * scale_y,
            right * scale_x,
            bottom * scale_y,
        ])
    }

    /// 잘라 낼 영역을 픽셀에 맞춥니다. 자르지 않는 쪽은 정수의 끝까지 열어 둡니다.
    fn snap_clip(self, clip: CssClip) -> [i32; 4] {
        let ends = |axis: Option<CssAxisClip>| {
            axis.map_or((f64::NEG_INFINITY, f64::INFINITY), |axis| {
                (f64::from(axis.min()), f64::from(axis.max()))
            })
        };
        let ((left, right), (top, bottom)) = (ends(clip.x()), ends(clip.y()));
        self.snap([left, top, right, bottom])
    }

    /// 사각형의 네 끝을 픽셀 경계로 옮긴 CSS 좌표입니다.
    pub(crate) fn snapped_css(self, edges: [f64; 4]) -> [f64; 4] {
        self.to_css(self.snap(edges))
    }

    /// 잘라 낼 영역의 네 끝을 픽셀 경계로 옮긴 CSS 좌표입니다.
    pub(crate) fn snapped_clip_css(self, clip: CssClip) -> [f64; 4] {
        self.to_css(self.snap_clip(clip))
    }

    fn to_css(self, edges: [i32; 4]) -> [f64; 4] {
        let (scale_x, scale_y) = self.surface_px_per_css();
        let [left, top, right, bottom] = edges.map(f64::from);
        [
            left / scale_x,
            top / scale_y,
            right / scale_x,
            bottom / scale_y,
        ]
    }

    pub(crate) fn x_to_ndc(self, css: f64) -> Result<f32, String> {
        let ndc = if let Some(scale) = self.physical_scale {
            let surface_px = css * f64::from(scale) - f64::from(self.scroll_px[0]);
            -1.0 + 2.0 * surface_px / f64::from(self.surface_width)
        } else {
            let surface_px = css * f64::from(self.surface_width) / f64::from(self.viewport.width())
                - f64::from(self.scroll_px[0]);
            -1.0 + 2.0 * surface_px / f64::from(self.surface_width)
        };
        let ndc = ndc as f32;
        if ndc.is_finite() {
            Ok(ndc)
        } else {
            Err("CSS x 좌표를 유한한 WGPU 표면 좌표로 변환하지 못했습니다".to_owned())
        }
    }

    pub(crate) fn y_to_ndc(self, css: f64) -> Result<f32, String> {
        let ndc = if let Some(scale) = self.physical_scale {
            let surface_px = css * f64::from(scale) - f64::from(self.scroll_px[1]);
            1.0 - 2.0 * surface_px / f64::from(self.surface_height)
        } else {
            let surface_px = css * f64::from(self.surface_height)
                / f64::from(self.viewport.height())
                - f64::from(self.scroll_px[1]);
            1.0 - 2.0 * surface_px / f64::from(self.surface_height)
        };
        let ndc = ndc as f32;
        if ndc.is_finite() {
            Ok(ndc)
        } else {
            Err("CSS y 좌표를 유한한 WGPU 표면 좌표로 변환하지 못했습니다".to_owned())
        }
    }
}

#[cfg(test)]
pub(crate) fn build_vertices(
    scene: &RuntimeRenderSnapshot,
    width: u32,
    height: u32,
    color_encoding: ColorEncoding,
) -> Result<Vec<Vertex>, String> {
    Ok(build_colored_geometry(scene, width, height, color_encoding)?.vertices)
}

pub(crate) fn build_colored_geometry(
    scene: &RuntimeRenderSnapshot,
    width: u32,
    height: u32,
    color_encoding: ColorEncoding,
) -> Result<ColoredGeometry, String> {
    if width == 0 || height == 0 {
        return Err("WGPU 표면 크기는 0보다 커야 합니다".to_owned());
    }
    let mapping = CssToSurfaceMapping::new(scene, width, height);
    let quad_capacity = scene.boxes().iter().fold(0_usize, |count, render_box| {
        let border = render_box.border();
        let sides = [border.top(), border.right(), border.bottom(), border.left()];
        count
            .saturating_add(usize::from(matches!(
                render_box.paint(),
                RuntimePaint::Opaque(_) | RuntimePaint::Color(_)
            )))
            .saturating_add(
                sides
                    .iter()
                    .filter(|side| {
                        side.width_css_px() > 0.0
                            && matches!(
                                side.paint(),
                                RuntimePaint::Opaque(_) | RuntimePaint::Color(_)
                            )
                    })
                    .count(),
            )
    });
    let mut geometry = ColoredGeometry {
        vertices: Vec::new(),
        ranges: Vec::new(),
        outlines: Vec::new(),
    };
    geometry
        .vertices
        .try_reserve(quad_capacity.saturating_mul(6))
        .map_err(|_| "WGPU geometry 버퍼를 할당하지 못했습니다".to_owned())?;
    geometry
        .ranges
        .try_reserve(scene.boxes().len())
        .map_err(|_| "WGPU geometry draw 범위를 할당하지 못했습니다".to_owned())?;

    let scale = <[f64; 2]>::from(mapping.surface_px_per_css());
    let end = |vertices: &[Vertex]| {
        u32::try_from(vertices.len()).map_err(|_| "WGPU 정점 index가 범위를 넘었습니다".to_owned())
    };
    for render_box in scene.boxes() {
        let first = end(&geometry.vertices)?;
        if let Some(layers) = scene.mapped_box(render_box, scale) {
            // 조각의 자리는 이미 화면의 픽셀이다.
            let mut starts = [first; 3];
            for (index, rects) in layers.into_iter().enumerate() {
                for rect in rects {
                    let edges = intersection(rect.edges, mapping.view_px);
                    let vertices = &mut geometry.vertices;
                    append_colored_rect(vertices, edges, rect.color, mapping, color_encoding);
                }
                starts[index + 1] = end(&geometry.vertices)?;
            }
            geometry.ranges.push(BoxRanges {
                background: starts[0]..starts[1],
                border: starts[1]..starts[2],
            });
            continue;
        }
        let place = scene.box_place(render_box.node_id());
        let render_box = &place.shown_box(render_box);
        let rect = render_box.frame_css_px();
        let outer = mapping.snap([
            f64::from(rect.x()),
            f64::from(rect.y()),
            f64::from(rect.x()) + f64::from(rect.width()),
            f64::from(rect.y()) + f64::from(rect.height()),
        ]);
        let mapping = mapping.placed(place);
        let clip = intersection(
            mapping.snap_clip(render_box.clip_css_px()),
            mapping.visible_px(),
        );
        let background = render_box.paint().color();
        let (border, radii) = (render_box.border(), render_box.corner_radii());
        let mask = place.rounded_mask(render_box.rounded_clip(), scale);
        let append = |vertices: &mut Vec<Vertex>, rect: [i32; 4], color: RuntimeSrgbColor| {
            let rect = intersection(rect, clip);
            append_masked_rect(vertices, rect, color, &mask, mapping, color_encoding);
        };
        // 화면 밖의 상자는 테두리와 둥근 모서리를 나누지 않는다.
        let is_visible = !is_empty(intersection(outer, clip));
        let mut border_rects = Vec::new();
        if let Some(button) = render_box.native_button() {
            let rects = is_visible.then(|| button.pixel_rects(outer, scale));
            for rect in rects.into_iter().flatten() {
                append(&mut geometry.vertices, rect.edges, rect.color);
            }
        } else if is_visible && !radii.is_zero() && render_box.has_backgrounds() {
            // 배경색은 그러데이션과 함께 합쳐서 칠한다.
            border_rects = rounded_pixel_rects(None, border, radii, outer, scale);
        } else if is_visible && !radii.is_zero() {
            // 배경과 테두리의 색을 픽셀마다 섞었으므로 한 겹으로 그린다.
            for rect in rounded_pixel_rects(background, border, radii, outer, scale) {
                append(&mut geometry.vertices, rect.edges, rect.color);
            }
        } else if let Some(color) = background.filter(|_| is_visible) {
            append(&mut geometry.vertices, outer, color);
            border_rects = border.pixel_rects(outer, scale);
        } else if is_visible {
            border_rects = border.pixel_rects(outer, scale);
        }
        let border_start = end(&geometry.vertices)?;
        for rect in border_rects {
            append(&mut geometry.vertices, rect.edges, rect.color);
        }
        geometry.ranges.push(BoxRanges {
            background: first..border_start,
            border: border_start..end(&geometry.vertices)?,
        });
    }
    for outline in scene.outlines() {
        let first = end(&geometry.vertices)?;
        if let Some(rects) = scene.mapped_outline(outline, scale) {
            for rect in rects {
                let edges = intersection(rect.edges, mapping.view_px);
                let vertices = &mut geometry.vertices;
                append_colored_rect(vertices, edges, rect.color, mapping, color_encoding);
            }
            geometry.outlines.push(first..end(&geometry.vertices)?);
            continue;
        }
        let place = scene.box_place(outline.node_id());
        let outline = &*place.shown_outline(outline);
        let mapping = mapping.placed(place);
        let clip = intersection(
            mapping.snap_clip(outline.clip_css_px()),
            mapping.visible_px(),
        );
        let mask = place.rounded_mask(outline.rounded_clip(), scale);
        for rect in outline.pixel_rects(scale) {
            append_masked_rect(
                &mut geometry.vertices,
                intersection(rect.edges, clip),
                rect.color,
                &mask,
                mapping,
                color_encoding,
            );
        }
        geometry.outlines.push(first..end(&geometry.vertices)?);
    }
    Ok(geometry)
}

/// 둥근 영역 안에 있는 부분만 더합니다.
fn append_masked_rect(
    vertices: &mut Vec<Vertex>,
    rect: [i32; 4],
    color: RuntimeSrgbColor,
    mask: &RuntimeRoundedMask,
    mapping: CssToSurfaceMapping,
    color_encoding: ColorEncoding,
) {
    if mask.is_empty() {
        append_colored_rect(vertices, rect, color, mapping, color_encoding);
        return;
    }
    for piece in mask.split(rect) {
        let color = faded(color, piece.coverage);
        append_colored_rect(vertices, piece.edges, color, mapping, color_encoding);
    }
}

/// 덮인 넓이만큼 비치게 한 색입니다.
fn faded(color: RuntimeSrgbColor, coverage: f32) -> RuntimeSrgbColor {
    let alpha = color.alpha() * coverage;
    RuntimeSrgbColor::new(color.red(), color.green(), color.blue(), alpha).unwrap_or(color)
}

fn intersection(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

fn is_empty([left, top, right, bottom]: [i32; 4]) -> bool {
    left >= right || top >= bottom
}

/// `rect`는 문서의 픽셀로 잰 왼쪽, 위, 오른쪽, 아래 끝입니다.
fn append_colored_rect(
    vertices: &mut Vec<Vertex>,
    rect: [i32; 4],
    color: RuntimeSrgbColor,
    mapping: CssToSurfaceMapping,
    color_encoding: ColorEncoding,
) {
    if is_empty(rect) {
        return;
    }
    let x = |px: i32| mapping.px_to_ndc(px, 0);
    let y = |px: i32| mapping.px_to_ndc(px, 1);
    let encode: fn(f32) -> f32 = match color_encoding {
        ColorEncoding::Linear => srgb_to_linear,
        ColorEncoding::Srgb => |channel| channel,
    };
    let color = [
        encode(color.red()),
        encode(color.green()),
        encode(color.blue()),
        color.alpha(),
    ];
    let [left, top, right, bottom] = rect;
    let vertex = |px: i32, py: i32| Vertex {
        position: [x(px), y(py)],
        color,
    };
    let (top_left, top_right) = (vertex(left, top), vertex(right, top));
    let (bottom_left, bottom_right) = (vertex(left, bottom), vertex(right, bottom));
    vertices.extend_from_slice(&[
        top_left,
        bottom_left,
        top_right,
        top_right,
        bottom_left,
        bottom_right,
    ]);
}

fn srgb_to_linear(encoded: f32) -> f32 {
    if encoded <= 0.04045 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use spinon_core::{
        EnvironmentRevision, HostDocument, IntrinsicSizeRevision, NodeId, StyleRevision,
    };
    use spinon_render::{
        CssAxisClip, CssClip, CssRect, CssSize, RuntimeBorder, RuntimeBorderSide,
        RuntimeImageResourceKey, RuntimePaint, RuntimeRenderBox, RuntimeRenderImage,
        RuntimeRenderKey, RuntimeSrgbColor,
    };

    use super::{ColorEncoding, CssToSurfaceMapping, build_image_geometry, build_vertices};
    use std::sync::Arc;

    fn scene() -> spinon_render::RuntimeRenderSnapshot {
        let document = HostDocument::new().unwrap();
        let snapshot = document.snapshot();
        spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                snapshot.generation(),
                snapshot.document_revision(),
                snapshot.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(100.0, 50.0).unwrap(),
            vec![
                RuntimeRenderBox::new(
                    NodeId::new(1).unwrap(),
                    CssRect::new(0.0, 0.0, 50.0, 25.0).unwrap(),
                    RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(51, 102, 255)),
                    0,
                ),
                RuntimeRenderBox::new(
                    NodeId::new(2).unwrap(),
                    CssRect::new(50.0, 0.0, 25.0, 25.0).unwrap(),
                    RuntimePaint::None,
                    1,
                ),
            ],
        )
        .unwrap()
    }

    #[test]
    fn page_scale_geometry_matches_chrome_fixed_width_probe_pixels() {
        let document = HostDocument::new().unwrap().snapshot();
        let scene = spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                document.generation(),
                document.document_revision(),
                document.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(500.0, 1082.0513).unwrap(),
            vec![RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(100.0, 50.0, 20.0, 10.0).unwrap(),
                RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(255, 0, 0)),
                0,
            )],
        )
        .unwrap()
        .with_page_scale_transform(3.0, 1.0)
        .unwrap();
        let vertices = build_vertices(&scene, 1170, 2532, ColorEncoding::Srgb).unwrap();
        let to_x_px = |ndc: f32| f64::from((ndc + 1.0) * 1170.0 / 2.0);
        let to_y_px = |ndc: f32| f64::from((1.0 - ndc) * 2532.0 / 2.0);
        assert!((to_x_px(vertices[0].position[0]) - 300.0).abs() < 0.001);
        assert!((to_x_px(vertices[2].position[0]) - 360.0).abs() < 0.001);
        assert!((to_y_px(vertices[0].position[1]) - 150.0).abs() < 0.001);
        assert!((to_y_px(vertices[1].position[1]) - 180.0).abs() < 0.001);
        assert_eq!(scene.viewport_css_px().width(), 500.0);
        assert_eq!(
            scene.hit_test_css_point(100.0, 50.0).unwrap().node_id(),
            NodeId::new(1).unwrap()
        );
    }

    #[test]
    fn page_scale_geometry_matches_chrome_half_scale_probe_pixels() {
        let document = HostDocument::new().unwrap().snapshot();
        let scene = spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                document.generation(),
                document.document_revision(),
                document.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(780.0, 1688.0).unwrap(),
            vec![RuntimeRenderBox::new(
                NodeId::new(1).unwrap(),
                CssRect::new(100.0, 50.0, 20.0, 10.0).unwrap(),
                RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(255, 0, 0)),
                0,
            )],
        )
        .unwrap()
        .with_page_scale_transform(3.0, 0.5)
        .unwrap();
        let vertices = build_vertices(&scene, 1170, 2532, ColorEncoding::Srgb).unwrap();
        let to_x_px = |ndc: f32| f64::from((ndc + 1.0) * 1170.0 / 2.0);
        let to_y_px = |ndc: f32| f64::from((1.0 - ndc) * 2532.0 / 2.0);
        assert!((to_x_px(vertices[0].position[0]) - 150.0).abs() < 0.001);
        assert!((to_x_px(vertices[2].position[0]) - 180.0).abs() < 0.001);
        assert!((to_y_px(vertices[0].position[1]) - 75.0).abs() < 0.001);
        assert!((to_y_px(vertices[1].position[1]) - 90.0).abs() < 0.001);
    }

    fn clipped_image_scene(clip: CssClip) -> spinon_render::RuntimeRenderSnapshot {
        let document = HostDocument::new().unwrap();
        let source_snapshot = document.snapshot();
        let intrinsic_revision = IntrinsicSizeRevision::INITIAL.checked_next().unwrap();
        let key = RuntimeRenderKey::new(
            source_snapshot.generation(),
            source_snapshot.document_revision(),
            source_snapshot.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        )
        .with_intrinsic_size_revision(intrinsic_revision);
        let image_node = NodeId::new(2).unwrap();
        let image_source = RuntimeImageResourceKey::new(
            source_snapshot.generation(),
            source_snapshot.document_revision(),
            source_snapshot.render_tree_revision(),
            intrinsic_revision,
        );
        spinon_render::RuntimeRenderSnapshot::new(
            key,
            CssSize::new(80.0, 40.0).unwrap(),
            vec![
                RuntimeRenderBox::new(
                    NodeId::new(1).unwrap(),
                    CssRect::new(0.0, 0.0, 80.0, 40.0).unwrap(),
                    RuntimePaint::None,
                    0,
                ),
                RuntimeRenderBox::new(
                    image_node,
                    CssRect::new(45.0, 9.0, 24.0, 16.0).unwrap(),
                    RuntimePaint::None,
                    1,
                )
                .with_clip(clip),
            ],
        )
        .unwrap()
        .with_images(vec![
            RuntimeRenderImage::new(
                image_node,
                image_source,
                24,
                16,
                Arc::from(vec![255_u8; 24 * 16 * 4]),
            )
            .unwrap(),
        ])
        .unwrap()
    }

    #[test]
    fn clip_intersects_the_quad_before_gpu_vertex_generation() {
        let document = HostDocument::new().unwrap();
        let source = document.snapshot();
        let scene = spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                source.generation(),
                source.document_revision(),
                source.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(100.0, 100.0).unwrap(),
            vec![
                RuntimeRenderBox::new(
                    NodeId::new(9).unwrap(),
                    CssRect::new(0.0, 0.0, 100.0, 100.0).unwrap(),
                    RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(255, 0, 0)),
                    0,
                )
                .with_clip(
                    CssClip::unconstrained()
                        .with_x(CssAxisClip::new(20.0, 60.0).unwrap())
                        .with_y(CssAxisClip::new(10.0, 40.0).unwrap()),
                ),
            ],
        )
        .unwrap();

        let vertices = build_vertices(&scene, 100, 100, ColorEncoding::Srgb).unwrap();
        assert_eq!(vertices.len(), 6);
        for (actual, expected) in vertices[0].position.into_iter().zip([-0.6, 0.8]) {
            assert!((actual - expected).abs() < 1.0e-6);
        }
        for (actual, expected) in vertices[5].position.into_iter().zip([0.2, 0.2]) {
            assert!((actual - expected).abs() < 1.0e-6);
        }
    }

    #[test]
    fn geometry_preserves_css_edges_and_skips_transparent_paint() {
        let vertices = build_vertices(&scene(), 200, 100, ColorEncoding::Linear).unwrap();
        assert_eq!(vertices.len(), 6);
        assert_eq!(vertices[0].position, [-1.0, 1.0]);
        assert_eq!(vertices[1].position, [-1.0, 0.0]);
        assert_eq!(vertices[2].position, [0.0, 1.0]);
        assert!((vertices[0].color[0] - 0.0331).abs() < 0.0002);
        assert!((vertices[0].color[1] - 0.1329).abs() < 0.0002);
        assert!((vertices[0].color[2] - 1.0).abs() < 0.0001);
    }

    #[test]
    fn geometry_rejects_zero_sized_surface() {
        assert!(build_vertices(&scene(), 0, 100, ColorEncoding::Linear).is_err());
        assert!(build_vertices(&scene(), 100, 0, ColorEncoding::Linear).is_err());
    }

    #[test]
    fn geometry_keeps_srgb_encoded_values_for_unorm_surface_formats() {
        let vertices = build_vertices(&scene(), 200, 100, ColorEncoding::Srgb).unwrap();
        assert!((vertices[0].color[0] - 51.0 / 255.0).abs() < f32::EPSILON);
        assert!((vertices[0].color[1] - 102.0 / 255.0).abs() < f32::EPSILON);
        assert_eq!(vertices[0].color[2], 1.0);
    }

    #[test]
    fn geometry_preserves_css_paint_alpha_and_rejects_invalid_channels() {
        let document = HostDocument::new().unwrap();
        let source = document.snapshot();
        let color = RuntimeSrgbColor::new(128.0 / 255.0, 64.0 / 255.0, 32.0 / 255.0, 0.5).unwrap();
        let scene = spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                source.generation(),
                source.document_revision(),
                source.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(20.0, 10.0).unwrap(),
            vec![RuntimeRenderBox::new(
                NodeId::new(3).unwrap(),
                CssRect::new(0.0, 0.0, 10.0, 10.0).unwrap(),
                RuntimePaint::Color(color),
                0,
            )],
        )
        .unwrap();
        let vertices = build_vertices(&scene, 20, 10, ColorEncoding::Srgb).unwrap();
        assert_eq!(
            vertices[0].color,
            [128.0 / 255.0, 64.0 / 255.0, 32.0 / 255.0, 0.5]
        );
        assert!(RuntimeSrgbColor::new(f32::NAN, 0.0, 0.0, 1.0).is_err());
        assert!(RuntimeSrgbColor::new(0.0, 0.0, 1.01, 1.0).is_err());
        assert!(RuntimeSrgbColor::new(0.0, 0.0, 0.0, -0.01).is_err());
    }

    #[test]
    fn boxes_cover_the_same_pixels_as_chrome_at_a_fractional_scale() {
        let reference: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/css/references/border-pixels.json"
        )))
        .unwrap();
        let mapping = CssToSurfaceMapping {
            viewport: CssSize::new(400.0, 800.0).unwrap(),
            surface_width: 1050,
            surface_height: 2100,
            physical_scale: Some(2.625),
            scroll_px: [0; 2],
            view_px: [0, 0, 1050, 2100],
        };
        let boxes = reference["boxes"].as_array().unwrap();
        assert_eq!(boxes.len(), 144);
        let mut halves = 0;
        for (rect, expected) in boxes.iter().zip(reference["edges"].as_array().unwrap()) {
            let [x, y, width, height] = [0, 1, 2, 3].map(|index| rect[index].as_f64().unwrap());
            let edges = [x, y, x + width, y + height];
            halves += edges
                .iter()
                .filter(|edge| (*edge * 2.625).fract() == 0.5)
                .count();
            let expected = [0, 1, 2, 3].map(|index| expected[index].as_i64().unwrap() as i32);
            assert_eq!(mapping.snap(edges), expected, "{rect}");
        }
        assert!(halves > 20);
        // 픽셀에 맞춘 테두리 옆의 상자는 CSS 좌표로 바꾸면서 생긴 오차 때문에 반 픽셀을 벗어난다.
        for pixels in 1..200 {
            let border = (f64::from(pixels) / 2.625) as f32;
            let edge = f64::from(border + 4.0);
            assert_eq!(mapping.snap([edge; 4]), [pixels + 11; 4], "{pixels}");
        }
    }

    #[test]
    fn border_paint_uses_css_side_widths_and_the_ancestor_clip() {
        let document = HostDocument::new().unwrap();
        let source = document.snapshot();
        let border_color = RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(240, 198, 116));
        let side = RuntimeBorderSide::new(4.0, border_color).unwrap();
        let scene = spinon_render::RuntimeRenderSnapshot::new(
            RuntimeRenderKey::new(
                source.generation(),
                source.document_revision(),
                source.render_tree_revision(),
                StyleRevision::INITIAL,
                EnvironmentRevision::INITIAL,
            ),
            CssSize::new(400.0, 160.0).unwrap(),
            vec![
                RuntimeRenderBox::new(
                    NodeId::new(1).unwrap(),
                    CssRect::new(10.0, 10.0, 120.0, 96.0).unwrap(),
                    RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(52, 66, 86)),
                    0,
                )
                .with_border(RuntimeBorder::new(side, side, side, side))
                .with_clip(CssClip::unconstrained().with_x(CssAxisClip::new(14.0, 130.0).unwrap())),
            ],
        )
        .unwrap();

        let vertices = build_vertices(&scene, 400, 160, ColorEncoding::Srgb).unwrap();
        assert_eq!(
            vertices.len(),
            24,
            "ancestor clipping removes the left border quad"
        );
        let right_border_first = vertices[18];
        assert!((right_border_first.position[0] - (-0.37)).abs() < 1.0e-6);
        assert!((right_border_first.position[1] - 0.825).abs() < 1.0e-6);
        assert!((right_border_first.color[0] - 240.0 / 255.0).abs() < f32::EPSILON);
        assert!((right_border_first.color[1] - 198.0 / 255.0).abs() < f32::EPSILON);
        assert!((right_border_first.color[2] - 116.0 / 255.0).abs() < f32::EPSILON);
        let right_border_inner_edge = vertices[20];
        assert!((right_border_inner_edge.position[0] - (-0.35)).abs() < 1.0e-6);
    }

    #[test]
    fn runtime_border_side_rejects_non_finite_or_negative_widths() {
        let paint = RuntimePaint::Opaque(spinon_render::OpaqueCssSrgb::new(240, 198, 116));
        assert!(RuntimeBorderSide::new(f32::NAN, paint).is_err());
        assert!(RuntimeBorderSide::new(f32::INFINITY, paint).is_err());
        assert!(RuntimeBorderSide::new(-1.0, paint).is_err());
    }

    #[test]
    fn image_clip_adjusts_uv_with_destination_and_preserves_top_row() {
        let scene = clipped_image_scene(
            CssClip::unconstrained().with_x(CssAxisClip::new(45.0, 61.0).unwrap()),
        );
        let geometry = build_image_geometry(&scene, 80, 40).unwrap();
        assert_eq!(geometry.vertices.len(), 6);
        assert_eq!(geometry.range_for_image(0), Some(0..6));
        assert_eq!(geometry.vertices[0].uv, [0.0, 0.0]);
        assert!((geometry.vertices[2].uv[0] - (16.0 / 24.0)).abs() < 1.0e-6);
        assert_eq!(geometry.vertices[2].uv[1], 0.0);
        assert!((geometry.vertices[5].uv[0] - (16.0 / 24.0)).abs() < 1.0e-6);
        assert_eq!(geometry.vertices[5].uv[1], 1.0);
        assert_eq!(geometry.vertices[0].position[1], 1.0 - 2.0 * 9.0 / 40.0);
    }

    #[test]
    fn fully_clipped_image_has_an_empty_draw_range() {
        let scene = clipped_image_scene(
            CssClip::unconstrained().with_x(CssAxisClip::new(80.0, 90.0).unwrap()),
        );
        let geometry = build_image_geometry(&scene, 80, 40).unwrap();
        assert!(geometry.vertices.is_empty());
        assert_eq!(geometry.range_for_image(0), Some(0..0));
    }
}
