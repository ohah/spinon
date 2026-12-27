use spinon_layout::TextLayoutSnapshot;
use spinon_render::{
    CssRect, RuntimeBorder, RuntimeCornerRadii, RuntimePixelMap, RuntimePixelRect,
    RuntimeScreenMask, RuntimeSrgbColor, snap_to_pixel,
};

/// 변환한 상자 안에 있는 글을 옮기는 방법입니다.
pub(super) struct TextMap {
    map: RuntimePixelMap,
    /// 픽셀에 맞춘 문단의 원점(기기의 픽셀)
    origin: [f64; 2],
    scale: f32,
}

impl TextMap {
    pub(super) fn new(map: RuntimePixelMap, origin: [f32; 2], scale: f32) -> Self {
        Self {
            map,
            origin: origin.map(|css| (f64::from(css) * f64::from(scale)).round()),
            scale,
        }
    }

    /// 글자의 자리를 옮기고, 글자를 그릴 배율을 돌려줍니다.
    pub(super) fn apply(&self, layout: &mut TextLayoutSnapshot) -> f32 {
        let scale = self.scale * self.map.scale() as f32;
        let place = |css: [f32; 2]| {
            let px = css.map(|css| f64::from(css) * f64::from(self.scale));
            self.point(px).map(|px| (px / f64::from(scale)) as f32)
        };
        for run in &mut layout.runs {
            let start = run.glyphs.first().map_or(0.0, |glyph| glyph.x);
            [_, run.baseline] = place([start, run.baseline]);
            for glyph in &mut run.glyphs {
                [glyph.x, glyph.y] = place([glyph.x, glyph.y]);
            }
        }
        scale
    }

    /// 돌리거나 기울였으면, 크기를 정한 글자의 윤곽선에 곱할 `[a, b, c, d]`입니다.
    pub(super) fn glyph_turn(&self) -> Option<[f32; 4]> {
        self.map.glyph_turn()
    }

    /// 화면에서 잰 거리를 변환하기 전의 방향으로 되돌립니다. 크기는 바꾸지 않습니다.
    pub(super) fn untwisted(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let back = self.map.turn().and_then(RuntimePixelMap::back);
        back.map_or([x, y], |back| {
            let [a, b, c, d, ..] = back.values();
            [a * x + c * y, b * x + d * y]
        })
    }

    /// 픽셀에 맞춘 사각형을 옮긴 자리를 담는 왼쪽, 위, 오른쪽, 아래 끝입니다.
    pub(super) fn edges(&self, edges: [f64; 4]) -> [f64; 4] {
        let at = [0, 1, 2, 3].map(|side| edges[side] + self.origin[side % 2]);
        let moved = self.map.edges(at);
        [0, 1, 2, 3].map(|side| moved[side] - self.origin[side % 2])
    }

    /// 글과 함께 그리는 선을 옮겨서 칠할 조각과, 조각이 픽셀을 덮은 비율입니다. 자리는 문단의 원점에서 잽니다.
    pub(super) fn line_pieces(
        &self,
        rect: CssRect,
        color: RuntimeSrgbColor,
        cuts: [Option<f32>; 2],
    ) -> Vec<(CssRect, RuntimeSrgbColor, u8)> {
        let [left, top, right, bottom] = rect.edges_px([f64::from(self.scale); 2]);
        let [across, down] = self.origin;
        let edges = [left + across, top + down, right + across, bottom + down];
        let with_alpha = |alpha| {
            let faded = RuntimeSrgbColor::new(color.red(), color.green(), color.blue(), alpha);
            faded.unwrap_or(color)
        };
        // 투명한 선도 배경은 드러내므로 덮인 비율을 불투명한 색으로 구한다.
        let cuts = cuts.map(|cut| Some(f64::from(cut?) * f64::from(self.scale) + across));
        let cuts = [0, 2].into_iter().zip(cuts);
        let pieces = if self.map.is_upright() {
            let mut edges = self.map.edges(edges);
            for (side, cut) in cuts {
                // Chrome은 획을 피한 자리를 옮긴 다음에 픽셀에 맞춘다.
                if let Some(cut) = cut {
                    edges[side] = f64::from(snap_to_pixel(self.map.point([cut, 0.0])[0]));
                }
            }
            RuntimeScreenMask::default().fill(edges, with_alpha(1.0))
        } else {
            let mut edges = edges;
            for (side, cut) in cuts {
                let exact = |cut: f64| match self.map.keeps_axes() {
                    true => self.map.snapped_column([cut, edges[1]]),
                    false => cut,
                };
                edges[side] = cut.map_or(edges[side], exact);
            }
            self.map.pieces(edges, with_alpha(1.0))
        };
        let pieces = self.relative(pieces).into_iter();
        let pieces = pieces.map(|(area, solid)| {
            let covered = solid.alpha();
            let color = with_alpha(color.alpha() * covered);
            (area, color, (covered * 255.0).round() as u8)
        });
        pieces.collect()
    }

    /// 인라인 요소의 배경색과 테두리를 옮겨서 칠할 조각입니다. `outer`는 문단의 원점에서 잰 픽셀입니다.
    pub(super) fn box_pieces(
        &self,
        color: Option<RuntimeSrgbColor>,
        border: RuntimeBorder,
        radii: RuntimeCornerRadii,
        outer: [i32; 4],
    ) -> Vec<(CssRect, RuntimeSrgbColor)> {
        let outer = [0, 1, 2, 3].map(|side| outer[side] + self.origin[side % 2] as i32);
        let scale = [f64::from(self.scale); 2];
        let mask = RuntimeScreenMask::default();
        let layers = self
            .map
            .box_pieces(color, border, radii, outer, scale, &mask);
        self.relative(layers.into_iter().flatten().collect())
    }

    fn relative(&self, pieces: Vec<RuntimePixelRect>) -> Vec<(CssRect, RuntimeSrgbColor)> {
        let css = |px: f64| (px / f64::from(self.scale)) as f32;
        let [across, down] = self.origin;
        let pieces = pieces.into_iter().filter_map(|piece| {
            let [left, top, right, bottom] = piece.edges.map(f64::from);
            let [x, y] = [css(left - across), css(top - down)];
            let area = CssRect::new(x, y, css(right - left), css(bottom - top));
            Some((area.ok()?, piece.color))
        });
        pieces.collect()
    }

    /// 픽셀에 맞춘 문단의 원점에서 잰 자리를 화면의 픽셀로 옮깁니다.
    pub(super) fn point(&self, px: [f64; 2]) -> [f64; 2] {
        let at = [0, 1].map(|axis| px[axis] + self.origin[axis]);
        let moved = self.map.point(at);
        [0, 1].map(|axis| moved[axis] - self.origin[axis])
    }

    pub(super) fn growth(&self) -> f64 {
        self.map.scale()
    }
}
