use spinon_core::NodeId;

use super::super::rounded::{Rounded, rounded_background_rects};
use super::super::{
    CssRect, RuntimeBorder, RuntimeCornerRadii, RuntimeInk, RuntimeMaskedRect, RuntimePixelMap,
    RuntimeRoundedMask, RuntimeScreenMask, RuntimeSrgbColor, snap_edges,
};
use super::{
    RuntimeBackgroundBox, RuntimeBackgroundFill, RuntimeBackgroundLayer, RuntimeBackgroundPaint,
    bounding_rect,
};

/// 그러데이션을 칠할 상자입니다. 단위는 CSS px입니다.
#[derive(Clone, Copy)]
pub struct RuntimeBackgroundPlace<'a> {
    /// 위에 있는 것부터 놓은 층
    pub layers: &'a [RuntimeBackgroundLayer],
    /// 층 아래에 있는 배경색. 모서리가 둥글면 층과 함께 합쳐서 칠하고, 각지면 칠하지 않는다.
    pub color: Option<RuntimeSrgbColor>,
    /// 그림의 자리를 정하는 테두리 상자. 여러 줄에 걸친 인라인 요소에서는 모든 줄을 이어 붙인 상자다.
    pub frame: CssRect,
    /// 칠할 테두리 상자. 여러 줄에 걸친 인라인 요소에서는 한 줄에 놓인 조각이다.
    pub part: CssRect,
    pub border: RuntimeBorder,
    pub radii: RuntimeCornerRadii,
    /// 테두리 안쪽에서 자르는 층의 모서리. 여러 줄에 걸친 인라인 요소에서는 백분율을 `frame`에서 잰다.
    pub frame_radii: RuntimeCornerRadii,
    /// 배경을 가진 요소. 글자로 오려 낸 층은 이 요소의 글을 찾는다.
    pub owner: NodeId,
    /// 줄 안에 놓인 요소인지 여부. Chrome은 이때 둥근 곡선에서 층과 테두리를 하나씩 따로 섞는다.
    pub is_inline: bool,
}

impl RuntimeBackgroundPlace<'_> {
    /// 다른 상자에 잘리지 않은 배경을 아래에 있는 것부터 구합니다. `scale`은 CSS 1px이 차지하는 가로와 세로
    /// 픽셀 수입니다.
    pub fn paints(&self, scale: [f64; 2]) -> Vec<RuntimeBackgroundPaint> {
        let bounds = outer_px(self.part, scale);
        self.paints_inside(&RuntimeRoundedMask::default(), bounds, [0.0; 2], scale)
    }

    /// 변환한 배경을 아래에 있는 것부터 구합니다. 배경색은 따로 칠합니다. `page`는 문서의 너비와 높이(픽셀)입니다.
    pub(in crate::runtime) fn mapped_paints(
        &self,
        map: RuntimePixelMap,
        mask: &RuntimeScreenMask,
        page: [f64; 2],
        scale: [f64; 2],
    ) -> Vec<RuntimeBackgroundPaint> {
        let outer = outer_px(self.part, scale);
        let mut paints = Vec::new();
        for layer in self.layers.iter().rev() {
            let Some(fill) = self.fill(layer, page, scale) else {
                continue;
            };
            if !map.is_upright() {
                paints.extend(self.turned_paint(layer, fill, map, mask, scale));
                continue;
            }
            let (fill, area) = fill.mapped(map);
            let rects = match self.radii.is_zero() {
                true => {
                    // 불투명한 실선 테두리에 가린 자리에는 칠하지 않는다. 덜 덮은 픽셀에서 비치지 않는다.
                    let hidden = self.hidden_insets(outer, scale);
                    let [left, top, right, bottom] = map.edges([
                        f64::from(outer[0]) + hidden[3],
                        f64::from(outer[1]) + hidden[0],
                        f64::from(outer[2]) - hidden[1],
                        f64::from(outer[3]) - hidden[2],
                    ]);
                    mask.pieces([
                        area[0].max(left),
                        area[1].max(top),
                        area[2].min(right),
                        area[3].min(bottom),
                    ])
                }
                false => {
                    let insets = layer.clip_insets(scale).map(|px| px * map.scale());
                    let shape = map.rounded(outer, self.radii.scaled(scale));
                    mask.rounded_pieces(shape.inset(insets), area)
                }
            };
            if !rects.is_empty() {
                let fills = vec![fill];
                paints.push(RuntimeBackgroundPaint { rects, fills });
            }
        }
        paints
    }

    /// 돌리거나 기울인 자리에 놓은 층 하나입니다.
    fn turned_paint(
        &self,
        layer: &RuntimeBackgroundLayer,
        fill: RuntimeBackgroundFill,
        map: RuntimePixelMap,
        mask: &RuntimeScreenMask,
        scale: [f64; 2],
    ) -> Option<RuntimeBackgroundPaint> {
        let outer = outer_px(self.part, scale);
        let shape = Rounded::of(outer, self.radii.scaled(scale));
        // 각진 상자에서는 불투명한 실선 테두리에 가린 자리에 칠하지 않는다.
        let shape = shape.inset(match self.radii.is_zero() {
            true => self.hidden_insets(outer, scale),
            false => layer.clip_insets(scale),
        });
        let [left, top, right, bottom] = fill.area;
        let mut mask = mask.clone();
        let area = Rounded::new([left, top], [right, bottom], Default::default());
        mask.keep_shape(area, map);
        let rects = mask.turned_pieces(map, shape, None);
        let fills = vec![fill.turned(map)?];
        (!rects.is_empty()).then_some(RuntimeBackgroundPaint { rects, fills })
    }

    /// 층을 놓을 자리와 색입니다.
    fn fill(
        &self,
        layer: &RuntimeBackgroundLayer,
        page: [f64; 2],
        scale: [f64; 2],
    ) -> Option<RuntimeBackgroundFill> {
        let fill = layer.fill(self.frame, self.border, page, scale)?;
        let is_text = layer.clip == RuntimeBackgroundBox::Text;
        Some(RuntimeBackgroundFill {
            ink: is_text.then_some(RuntimeInk::Of(self.owner)),
            ..fill
        })
    }

    /// 위, 오른쪽, 아래, 왼쪽의 테두리에서 배경을 빈틈없이 가리는 두께(기기의 픽셀)입니다.
    fn hidden_insets(&self, outer: [i32; 4], scale: [f64; 2]) -> [f64; 4] {
        let border = self.border;
        let sides = [border.top(), border.right(), border.bottom(), border.left()];
        let widths = border.pixel_widths([outer[2] - outer[0], outer[3] - outer[1]], scale);
        [0, 1, 2, 3].map(|side| match sides[side].hides_background() {
            true => f64::from(widths[side]),
            false => 0.0,
        })
    }

    /// 조상과 화면이 자른 배경을 아래에 있는 것부터 구합니다. `page`는 문서의 너비와 높이(픽셀)입니다.
    pub(in crate::runtime) fn paints_inside(
        &self,
        mask: &RuntimeRoundedMask,
        bounds: [i32; 4],
        page: [f64; 2],
        scale: [f64; 2],
    ) -> Vec<RuntimeBackgroundPaint> {
        let fill = |layer: &RuntimeBackgroundLayer| self.fill(layer, page, scale);
        let mut paints = Vec::new();
        // 페이지에 번진 층은 상자의 테두리와 둥근 모서리를 따르지 않는다.
        let is_on_page = |layer: &&RuntimeBackgroundLayer| layer.clip == RuntimeBackgroundBox::Page;
        let on_page = self.layers.iter().rev().filter(is_on_page);
        let fills: Vec<_> = on_page.filter_map(fill).collect();
        let edges = bounding_rect(&fills, bounds);
        if edges[0] < edges[2] && edges[1] < edges[3] {
            let rects = vec![RuntimeMaskedRect {
                edges,
                coverage: 1.0,
            }];
            paints.push(RuntimeBackgroundPaint { rects, fills });
        }
        let is_round = !self.radii.is_zero();
        let is_curved_line = is_round && self.is_inline;
        // 배경색도 층과 함께 합쳐야 곡선에서 한 번만 섞인다.
        let mut together = Vec::new();
        if let Some(color) = self.color.filter(|_| is_round) {
            let color =
                RuntimeBackgroundLayer::solid(color, Default::default(), Default::default());
            together.extend(fill(&color));
        }
        let outer = outer_px(self.part, scale);
        let add_together = |paints: &mut Vec<_>, fills: Vec<RuntimeBackgroundFill>| {
            let area = bounding_rect(&fills, bounds);
            let whole = RuntimeMaskedRect {
                edges: outer,
                coverage: 1.0,
            };
            let rects: Vec<_> = if is_curved_line {
                let curved = mask.with_inset(self.part, self.radii, [0.0; 4], scale);
                curved.split_covered(whole, area)
            } else if is_round {
                let rects = rounded_background_rects(self.border, self.radii, outer, scale);
                let rects = rects.into_iter();
                rects
                    .flat_map(|rect| mask.split_covered(rect, area))
                    .collect()
            } else {
                mask.split_covered(whole, area)
            };
            if !rects.is_empty() && !fills.is_empty() {
                paints.push(RuntimeBackgroundPaint { rects, fills });
            }
        };
        let flush = |paints: &mut Vec<_>, fills: Vec<RuntimeBackgroundFill>| {
            if !is_curved_line {
                add_together(paints, fills);
                return;
            }
            for fill in fills {
                add_together(paints, vec![fill]);
            }
        };
        let layers = self.layers.iter().rev();
        for layer in layers.filter(|layer| !is_on_page(layer)) {
            let Some(fill) = fill(layer) else {
                continue;
            };
            let insets = layer.clip_insets(scale);
            // Chrome은 줄 안에 놓인 요소에서 안쪽 상자로 자르는 층의 모서리를 언제나 이어 붙인 상자에서 구한다.
            let is_inner = match self.is_inline {
                true => !matches!(
                    layer.clip,
                    RuntimeBackgroundBox::Border | RuntimeBackgroundBox::Text
                ),
                false => insets != [0.0; 4],
            };
            if !is_round || !is_inner {
                together.push(fill);
                continue;
            }
            // 테두리 안쪽에서 둥글게 자르는 층은 바깥 곡선에 닿지 않으므로 따로 칠한다.
            flush(&mut paints, std::mem::take(&mut together));
            let inner = mask.with_inset(self.frame, self.frame_radii, insets, scale);
            let area = bounding_rect(std::slice::from_ref(&fill), bounds);
            let whole = RuntimeMaskedRect {
                edges: outer,
                coverage: 1.0,
            };
            let rects = inner.split_covered(whole, area);
            if !rects.is_empty() {
                paints.push(RuntimeBackgroundPaint {
                    rects,
                    fills: vec![fill],
                });
            }
        }
        flush(&mut paints, together);
        paints
    }
}

/// 픽셀에 맞춘 상자의 왼쪽, 위, 오른쪽, 아래 끝입니다.
fn outer_px(frame: CssRect, scale: [f64; 2]) -> [i32; 4] {
    snap_edges(frame.edges_px(scale))
}
