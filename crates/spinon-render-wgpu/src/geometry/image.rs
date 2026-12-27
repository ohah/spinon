use bytemuck::{Pod, Zeroable};
use spinon_render::{RuntimeRenderSnapshot, RuntimeRoundedClip, snap_to_pixel};
use std::ops::Range;

use super::CssToSurfaceMapping;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct ImageVertex {
    pub(super) position: [f32; 2],
    pub(super) uv: [f32; 2],
    source_uv: [f32; 4],
    /// 둥근 영역이 덮은 넓이의 비율
    coverage: f32,
}

pub(crate) struct ImageGeometry {
    pub(crate) vertices: Vec<ImageVertex>,
    ranges: Vec<Range<u32>>,
}

impl ImageGeometry {
    pub(crate) fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            ranges: Vec::new(),
        }
    }

    fn end(&self) -> Result<u32, String> {
        let end = u32::try_from(self.vertices.len());
        end.map_err(|_| "image 정점 index가 범위를 넘었습니다".to_owned())
    }

    pub(crate) fn range_for_image(&self, index: usize) -> Option<Range<u32>> {
        self.ranges.get(index).cloned()
    }
}

pub(crate) fn build_image_geometry(
    scene: &RuntimeRenderSnapshot,
    width: u32,
    height: u32,
) -> Result<ImageGeometry, String> {
    if width == 0 || height == 0 {
        return Err("WGPU 표면 크기는 0보다 커야 합니다".to_owned());
    }
    let mapping = CssToSurfaceMapping::new(scene, width, height);
    let mut geometry = ImageGeometry {
        vertices: Vec::new(),
        ranges: Vec::new(),
    };
    geometry
        .vertices
        .try_reserve(scene.images().len().saturating_mul(6))
        .map_err(|_| "image 정점 버퍼를 할당하지 못했습니다".to_owned())?;
    geometry
        .ranges
        .try_reserve(scene.images().len())
        .map_err(|_| "image draw 범위를 할당하지 못했습니다".to_owned())?;

    for image in scene.images() {
        let render_box = scene
            .boxes()
            .iter()
            .find(|render_box| render_box.node_id() == image.node_id())
            .ok_or_else(|| format!("runtime image node {}가 장면에 없습니다", image.node_id()))?;
        let place = scene.box_place(render_box.node_id());
        let render_box = &place.shown_box(render_box);
        let mapping = mapping.placed(place);
        let outer = render_box.frame_css_px();
        // 그림을 자를 때도 맞춤 크기를 계산할 때와 같은 콘텐츠 경계를 씁니다.
        let frame = image
            .content_rect_css_px(outer)
            .map_err(|error| error.to_string())?;
        let object = image
            .object_rect_css_px(outer)
            .map_err(|error| error.to_string())?;
        let frame_right = frame.x() + frame.width();
        let frame_bottom = frame.y() + frame.height();
        let object_right = object.x() + object.width();
        let object_bottom = object.y() + object.height();
        if ![
            frame.x(),
            frame.y(),
            frame_right,
            frame_bottom,
            object.x(),
            object.y(),
            object_right,
            object_bottom,
        ]
        .into_iter()
        .all(f32::is_finite)
        {
            return Err(format!(
                "runtime image node {}의 frame/object 경계가 유한하지 않습니다",
                image.node_id()
            ));
        }
        // 테두리와 틈이 생기지 않도록 그림도 상자처럼 픽셀 경계에 맞춘다.
        let snapped = |edges: [f32; 4]| mapping.snapped_css(edges.map(f64::from));
        let [frame_x0, frame_y0, frame_x1, frame_y1] =
            snapped([frame.x(), frame.y(), frame_right, frame_bottom]);
        let [object_x0, object_y0, object_x1, object_y1] =
            snapped([object.x(), object.y(), object_right, object_bottom]);
        // 콘텐츠 상자가 자른 원본 범위만 보간에 쓴다. 부모는 그릴 영역만 가린다.
        let left = frame_x0.max(object_x0);
        let top = frame_y0.max(object_y0);
        let right = frame_x1.min(object_x1);
        let bottom = frame_y1.min(object_y1);
        let u = |x: f64| ((x - object_x0) / (object_x1 - object_x0)).clamp(0.0, 1.0) as f32;
        let v = |y: f64| ((y - object_y0) / (object_y1 - object_y0)).clamp(0.0, 1.0) as f32;
        let source_uv = [u(left), v(top), u(right), v(bottom)];
        let scale = <[f64; 2]>::from(mapping.surface_px_per_css());
        let shown = [
            left * scale[0],
            top * scale[1],
            right * scale[0],
            bottom * scale[1],
        ];
        let insets = image.content_insets_css_px();
        let mapped = scene.mapped_image(render_box, shown.map(snap_to_pixel), insets, scale);
        if let Some((map, pieces)) = mapped {
            let first = geometry.end()?;
            for piece in pieces {
                let edges = super::intersection(piece.edges, mapping.visible_px());
                if super::is_empty(edges) || right <= left || bottom <= top {
                    continue;
                }
                let [x0, y0, x1, y1] = edges.map(f64::from);
                if !map.is_upright() {
                    // 네 귀퉁이가 그림에서 가리키는 자리를 그대로 전한다. 그림의 끝은 셰이더가 지킨다.
                    let source = |x: i32, y: i32| {
                        let at = map.inverse_point([x, y].map(f64::from)).unwrap_or_default();
                        let part = |axis: usize, from: f64, to: f64| {
                            ((at[axis] / scale[axis] - from) / (to - from)) as f32
                        };
                        [part(0, object_x0, object_x1), part(1, object_y0, object_y1)]
                    };
                    let vertices = &mut geometry.vertices;
                    vertices.extend(turned_quad(
                        edges,
                        source,
                        source_uv,
                        piece.coverage,
                        mapping,
                    ));
                    continue;
                }
                // 조각의 끝이 변환하기 전의 그림에서 가리키는 자리
                let local = |x: f64, y: f64| map.inverse_point([x, y]).unwrap_or_default();
                let ([u0, v0], [u1, v1]) = (local(x0, y0), local(x1, y1));
                let uv = [
                    u(u0 / scale[0]).max(source_uv[0]),
                    v(v0 / scale[1]).max(source_uv[1]),
                    u(u1 / scale[0]).min(source_uv[2]),
                    v(v1 / scale[1]).min(source_uv[3]),
                ];
                let css = [x0 / scale[0], y0 / scale[1], x1 / scale[0], y1 / scale[1]];
                append_image_quad(
                    &mut geometry.vertices,
                    css,
                    uv,
                    source_uv,
                    piece.coverage,
                    mapping,
                )?;
            }
            geometry.ranges.push(first..geometry.end()?);
            continue;
        }
        let [clip_x0, clip_y0, clip_x1, clip_y1] =
            mapping.snapped_clip_css(render_box.clip_css_px());
        let screen = mapping.visible_css();
        let x0 = left.max(clip_x0).max(screen[0]);
        let x1 = right.min(clip_x1).min(screen[2]);
        let y0 = top.max(clip_y0).max(screen[1]);
        let y1 = bottom.min(clip_y1).min(screen[3]);
        let first = geometry.end()?;
        if x1 > x0 && y1 > y0 {
            let mut append = |[x0, y0, x1, y1]: [f64; 4], coverage: f32| {
                append_image_quad(
                    &mut geometry.vertices,
                    [x0, y0, x1, y1],
                    [u(x0), v(y0), u(x1), v(y1)],
                    source_uv,
                    coverage,
                    mapping,
                )
            };
            let (scale_x, scale_y) = mapping.surface_px_per_css();
            let mut mask = place.rounded_mask(render_box.rounded_clip(), [scale_x, scale_y]);
            let radii = render_box.corner_radii();
            if !radii.is_zero() {
                // 이미지는 콘텐츠 상자의 둥근 모서리에서 잘린다.
                let clip = RuntimeRoundedClip::new(outer, radii, insets, None);
                let clip = clip.map_err(|error| error.to_string())?;
                mask.push(clip, [scale_x, scale_y], [0; 2]);
            }
            if mask.is_empty() {
                append([x0, y0, x1, y1], 1.0)?;
            } else {
                let edges = [x0 * scale_x, y0 * scale_y, x1 * scale_x, y1 * scale_y];
                for piece in mask.split(edges.map(snap_to_pixel)) {
                    let [left, top, right, bottom] = piece.edges.map(f64::from);
                    let css = [
                        left / scale_x,
                        top / scale_y,
                        right / scale_x,
                        bottom / scale_y,
                    ];
                    append(css, piece.coverage)?;
                }
            }
        }
        geometry.ranges.push(first..geometry.end()?);
    }
    Ok(geometry)
}

/// 돌리거나 기울인 이미지의 조각 하나입니다. `edges`는 화면의 픽셀이고 `source`는 화면의 자리가 가리키는 UV를 구합니다.
fn turned_quad(
    [left, top, right, bottom]: [i32; 4],
    source: impl Fn(i32, i32) -> [f32; 2],
    source_uv: [f32; 4],
    coverage: f32,
    mapping: CssToSurfaceMapping,
) -> [ImageVertex; 6] {
    let vertex = |x: i32, y: i32| ImageVertex {
        position: [mapping.px_to_ndc(x, 0), mapping.px_to_ndc(y, 1)],
        uv: source(x, y),
        source_uv,
        coverage,
    };
    let (top_left, top_right) = (vertex(left, top), vertex(right, top));
    let (bottom_left, bottom_right) = (vertex(left, bottom), vertex(right, bottom));
    [
        top_left,
        bottom_left,
        top_right,
        top_right,
        bottom_left,
        bottom_right,
    ]
}

fn append_image_quad(
    vertices: &mut Vec<ImageVertex>,
    rect: [f64; 4],
    uv: [f32; 4],
    source_uv: [f32; 4],
    coverage: f32,
    mapping: CssToSurfaceMapping,
) -> Result<(), String> {
    let [x0_css, y0_css, x1_css, y1_css] = rect;
    let [u0, v0, u1, v1] = uv;
    let [left, top, right, bottom] = source_uv;
    if !rect.into_iter().all(f64::is_finite)
        || !uv.into_iter().chain(source_uv).all(f32::is_finite)
        || x1_css <= x0_css
        || y1_css <= y0_css
        || left < 0.0
        || top < 0.0
        || right > 1.0
        || bottom > 1.0
        || u0 < left
        || v0 < top
        || u1 > right
        || v1 > bottom
        || u1 <= u0
        || v1 <= v0
    {
        return Err("image quad 또는 UV가 유효하지 않습니다".to_owned());
    }
    let x0 = mapping.x_to_ndc(x0_css)?;
    let x1 = mapping.x_to_ndc(x1_css)?;
    let y0 = mapping.y_to_ndc(y0_css)?;
    let y1 = mapping.y_to_ndc(y1_css)?;
    if ![x0, x1, y0, y1].into_iter().all(f32::is_finite) {
        return Err("image quad의 표면 좌표가 유한하지 않습니다".to_owned());
    }
    let top_left = ImageVertex {
        source_uv,
        coverage,
        position: [x0, y0],
        uv: [u0, v0],
    };
    let top_right = ImageVertex {
        source_uv,
        coverage,
        position: [x1, y0],
        uv: [u1, v0],
    };
    let bottom_left = ImageVertex {
        source_uv,
        coverage,
        position: [x0, y1],
        uv: [u0, v1],
    };
    let bottom_right = ImageVertex {
        source_uv,
        coverage,
        position: [x1, y1],
        uv: [u1, v1],
    };
    vertices.extend_from_slice(&[
        top_left,
        bottom_left,
        top_right,
        top_right,
        bottom_left,
        bottom_right,
    ]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::build_image_geometry;
    use spinon_core::{
        EnvironmentRevision, HostDocument, IntrinsicSizeRevision, NodeId, StyleRevision,
    };
    use spinon_render::{
        CssAxisClip, CssClip, CssRect, CssSize, RuntimeImageObjectStyle, RuntimeImageResourceKey,
        RuntimePaint, RuntimeRenderBox, RuntimeRenderImage, RuntimeRenderKey,
        RuntimeRenderSnapshot,
    };
    use std::sync::Arc;

    fn scene_with_image(
        frame: CssRect,
        fit: &str,
        position: &str,
        clip: CssClip,
    ) -> RuntimeRenderSnapshot {
        let document = HostDocument::new().unwrap().snapshot();
        let key = RuntimeRenderKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        )
        .with_intrinsic_size_revision(IntrinsicSizeRevision::INITIAL);
        let source = RuntimeImageResourceKey::new(
            document.generation(),
            document.document_revision(),
            document.render_tree_revision(),
            IntrinsicSizeRevision::INITIAL,
        );
        let node = NodeId::new(7).unwrap();
        let image = RuntimeRenderImage::new_with_object_style(
            node,
            source,
            24,
            12,
            Arc::from([0_u8; 24 * 12 * 4]),
            RuntimeImageObjectStyle::parse(fit, position, "auto").unwrap(),
            StyleRevision::INITIAL,
        )
        .unwrap();
        RuntimeRenderSnapshot::new(
            key,
            CssSize::new(224.0, 72.0).unwrap(),
            vec![RuntimeRenderBox::new(node, frame, RuntimePaint::None, 0).with_clip(clip)],
        )
        .unwrap()
        .with_images(vec![image])
        .unwrap()
    }

    #[test]
    fn cover_geometry_clips_the_content_box_and_maps_cropped_uvs() {
        let scene = scene_with_image(
            CssRect::new(104.0, 8.0, 24.0, 24.0).unwrap(),
            "cover",
            "50% 50%",
            CssClip::unconstrained(),
        );
        let geometry = build_image_geometry(&scene, 224, 72).unwrap();
        let vertices = &geometry.vertices;
        assert_eq!(vertices.len(), 6);
        assert!((vertices[0].uv[0] - 0.25).abs() < 1e-6);
        assert_eq!(vertices[0].uv[1], 0.0);
        assert!((vertices[2].uv[0] - 0.75).abs() < 1e-6);
        assert_eq!(vertices[2].uv[1], 0.0);
        assert!((vertices[0].position[0] - (-1.0 + 2.0 * 104.0 / 224.0)).abs() < 1e-6);
        assert!((vertices[2].position[0] - (-1.0 + 2.0 * 128.0 / 224.0)).abs() < 1e-6);
    }

    #[test]
    fn page_scale_maps_image_geometry_without_changing_cropped_uvs() {
        let scene = scene_with_image(
            CssRect::new(104.0, 8.0, 24.0, 24.0).unwrap(),
            "cover",
            "50% 50%",
            CssClip::unconstrained(),
        )
        .with_page_scale_transform(3.0, 1.0)
        .unwrap();
        let geometry = build_image_geometry(&scene, 672, 216).unwrap();
        let vertices = &geometry.vertices;
        let to_x_px = |ndc: f32| (ndc + 1.0) * 672.0 / 2.0;
        let to_y_px = |ndc: f32| (1.0 - ndc) * 216.0 / 2.0;
        assert!((to_x_px(vertices[0].position[0]) - 312.0).abs() < 0.001);
        assert!((to_x_px(vertices[2].position[0]) - 384.0).abs() < 0.001);
        assert!((to_y_px(vertices[0].position[1]) - 24.0).abs() < 0.001);
        assert_eq!(vertices[0].uv[0], 0.25);
        assert_eq!(vertices[2].uv[0], 0.75);
    }

    #[test]
    fn accumulated_clip_intersects_frame_and_cropped_object() {
        let clip = CssClip::unconstrained()
            .with_x(CssAxisClip::new(110.0, 120.0).unwrap())
            .with_y(CssAxisClip::new(10.0, 20.0).unwrap());
        let scene = scene_with_image(
            CssRect::new(104.0, 8.0, 24.0, 24.0).unwrap(),
            "cover",
            "50% 50%",
            clip,
        );
        let geometry = build_image_geometry(&scene, 224, 72).unwrap();
        assert_eq!(geometry.vertices.len(), 6);
        assert!((geometry.vertices[0].uv[0] - 0.375).abs() < 1e-6);
        assert!((geometry.vertices[0].uv[1] - (2.0 / 24.0)).abs() < 1e-6);
        assert!((geometry.vertices[2].uv[0] - (28.0 / 48.0)).abs() < 1e-6);
        assert!((geometry.vertices[1].uv[1] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn image_edges_crop_before_mapping_uvs_through_ancestor_clip_and_page_scale() {
        // 콘텐츠 (104, 8) 24×24, 원본 비율을 유지한 그림 (92, 8) 48×24.
        let clip = CssClip::unconstrained()
            .with_x(CssAxisClip::new(102., 120.).unwrap())
            .with_y(CssAxisClip::new(14., 36.).unwrap());
        let scene = scene_with_image(
            CssRect::new(94., 3., 40., 36.).unwrap(),
            "cover",
            "50% 50%",
            clip,
        );
        let image = scene.images()[0]
            .clone()
            .with_content_insets_css_px(5., 6., 7., 10.)
            .unwrap();
        let scene = scene
            .with_images(vec![image])
            .unwrap()
            .with_page_scale_transform(2., 1.5)
            .unwrap();
        let geometry = build_image_geometry(&scene, 672, 216).unwrap();
        assert_eq!(geometry.range_for_image(0), Some(0..6));
        for (i, x, y, u, v) in [
            (0, 104., 14., 0.25, 0.25),
            (1, 104., 32., 0.25, 1.),
            (2, 120., 14., 28. / 48., 0.25),
        ] {
            let vertex = geometry.vertices[i];
            assert_eq!(vertex.source_uv, [0.25, 0., 0.75, 1.]);
            assert!(((vertex.position[0] + 1.) * 336. - x * 3.).abs() < 0.001);
            assert!(((1. - vertex.position[1]) * 108. - y * 3.).abs() < 0.001);
            assert!((vertex.uv[0] - u).abs() < 1e-6);
            assert!((vertex.uv[1] - v).abs() < 1e-6);
        }
    }

    #[test]
    fn content_clip_can_remove_an_object_outside_its_frame() {
        let scene = scene_with_image(
            CssRect::new(8.0, 40.0, 16.0, 16.0).unwrap(),
            "none",
            "-200% 50%",
            CssClip::unconstrained(),
        );
        let geometry = build_image_geometry(&scene, 224, 72).unwrap();
        assert!(geometry.vertices.is_empty());
        assert_eq!(geometry.range_for_image(0), Some(0..0));
    }
}
