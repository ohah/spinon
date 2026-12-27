//! 옮기거나 키운 상자가 내용을 그리는 자리입니다.

use super::background::corner_coverage;
use super::snapshot::background_range;
use super::turned::{Part, Turned, gathered};
use super::{
    CssClip, RuntimeBorder, RuntimeBorderStyle, RuntimeCornerRadii, RuntimeMaskedRect,
    RuntimeOutline, RuntimePixelMap, RuntimePixelRect, RuntimeRenderBox, RuntimeRenderError,
    RuntimeRenderSnapshot, RuntimeRoundedClip, RuntimeRoundedMask, RuntimeSrgbColor,
    rounded::Rounded, rounded_pixel_rects, snap_edges, snap_to_pixel,
};

/// 자신과 자손을 함께 옮기고 돌리고 키우는 상자입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeTransformedBox {
    pub(super) parent: Option<u32>,
    pub(super) clip: CssClip,
    /// 변환하기 전의 왼쪽 위 자리(CSS px)
    origin: [f64; 2],
    /// 왼쪽 위에서 잰 자리에 곱할 `[a, b, c, d]`
    matrix: [f64; 4],
    /// 곱한 다음에 더할 거리(CSS px)
    shift: [f64; 2],
    /// 원점을 픽셀에 맞추면서 남은 소수를 가로와 세로에서 버리는지 여부
    drops_rest: [bool; 2],
}

impl RuntimeTransformedBox {
    pub fn new(
        parent: Option<u32>,
        clip: CssClip,
        origin: [f32; 2],
        matrix: [f64; 4],
        shift: [f64; 2],
    ) -> Result<Self, RuntimeRenderError> {
        let origin = origin.map(f64::from);
        let mut numbers = origin.into_iter().chain(shift).chain(matrix);
        if !numbers.all(f64::is_finite) {
            return Err(RuntimeRenderError::InvalidScrollState);
        }
        Ok(Self {
            parent,
            clip,
            origin,
            matrix,
            shift,
            drops_rest: match matrix {
                [a, 0.0, 0.0, d] => [a != 1.0, d != 1.0],
                _ => [true; 2],
            },
        })
    }

    /// `will-change:transform`으로 따로 그리는 상자입니다. 크기를 바꾸지 않아도 원점의 소수를 버립니다.
    pub const fn with_own_layer(mut self) -> Self {
        self.drops_rest = [true; 2];
        self
    }

    /// 안쪽의 자리를 바깥의 자리로 옮기는 변환과, 안쪽 자리를 픽셀에 맞추기 전에 더할 거리입니다. `rest`는 바깥에서 더할
    /// 거리이고 `scale`은 CSS 1px이 차지하는 픽셀 수입니다.
    ///
    /// Chrome은 원점을 픽셀에 맞추면서 남은 소수를, 크기를 바꾸지 않은 축에서만 자손의 자리에 잇습니다. 돌리거나 기울이면
    /// 두 축에서 모두 버립니다.
    pub(super) fn pixel_map(self, rest: [f64; 2], scale: f64) -> (RuntimePixelMap, [f64; 2]) {
        let exact = [0, 1].map(|axis| self.origin[axis] * scale + rest[axis]);
        let origin = exact.map(|px| f64::from(snap_to_pixel(px)));
        let turned = RuntimePixelMap::new(self.matrix, [0.0; 2]);
        let moved = turned.point(origin);
        let map = turned
            .then_moved([0, 1].map(|axis| origin[axis] - moved[axis] + self.shift[axis] * scale));
        let rest = [0, 1].map(|axis| match self.drops_rest[axis] {
            true => rest[axis] + origin[axis] - exact[axis],
            false => rest[axis],
        });
        (map, rest)
    }
}

impl RuntimePixelMap {
    /// 사각형을 옮겨서 칠할 조각입니다. 자리는 픽셀에 맞추지 않습니다.
    pub fn pieces(self, edges: [f64; 4], color: RuntimeSrgbColor) -> Vec<RuntimePixelRect> {
        let mask = RuntimeScreenMask::default();
        tinted(mask.moved_pieces(self, edges), color)
    }

    /// 픽셀에 맞춘 사각형을 옮겨서 `mask` 안에 칠할 조각입니다.
    pub fn fill(
        self,
        rects: Vec<RuntimePixelRect>,
        mask: &RuntimeScreenMask,
    ) -> Vec<RuntimePixelRect> {
        if !self.is_upright() {
            let parts = rects.into_iter().map(Part::Rect);
            return mask.cut(gathered(parts, self, whole_edges(mask.area)));
        }
        let rects = rects.into_iter();
        rects
            .flat_map(|rect| mask.fill(self.edges(rect.edges.map(f64::from)), rect.color))
            .collect()
    }

    /// 배경색과 테두리를 옮겨서 `mask` 안에 칠할 조각입니다. 배경, 테두리의 차례로 놓습니다. `outer`는 픽셀에 맞춘 테두리
    /// 상자이고 `scale`은 CSS 1px이 차지하는 픽셀 수입니다.
    pub fn box_pieces(
        self,
        background: Option<RuntimeSrgbColor>,
        border: RuntimeBorder,
        radii: RuntimeCornerRadii,
        outer: [i32; 4],
        scale: [f64; 2],
        mask: &RuntimeScreenMask,
    ) -> [Vec<RuntimePixelRect>; 2] {
        if !self.is_upright() {
            return self.turned_box_pieces(background, border, radii, outer, scale, mask);
        }
        let size = [outer[2] - outer[0], outer[3] - outer[1]];
        let widths = border.pixel_widths(size, scale);
        let widths = widths.map(|width| f64::from(width) * self.scale());
        let edges = self.edges(outer.map(f64::from));
        if radii.is_zero() {
            let background = background.map(|color| mask.fill(edges, color));
            let border = match even_line(border) {
                Some((color, style)) => {
                    let bands = bands_of(style, border.pixel_widths(size, scale));
                    let bands = bands.into_iter().flat_map(|band| {
                        let [from, to] = band.map(|widths| widths.map(|px| px * self.scale()));
                        let is_even = from == [from[0]; 4] && to == [to[0]; 4];
                        let outer = inset(edges, from);
                        match is_even {
                            true => mask.stroke(outer, to[0] - from[0]),
                            false => mask.ring(outer, inset(edges, to)),
                        }
                    });
                    tinted(bands.collect(), color)
                }
                None => self.fill(border.pixel_rects(outer, scale), mask),
            };
            return [background.unwrap_or_default(), border];
        }
        let shape = self.rounded(outer, radii.scaled(scale));
        let bounds = whole_edges(edges);
        let background = background.map(|color| {
            let inset = hidden_half(border, widths);
            let mut inside = RuntimeRoundedMask::default();
            inside.keep(shape.inset(inset));
            mask.cut(tinted(inside.split(bounds), color))
        });
        let border = match even_line(border) {
            Some((color, RuntimeBorderStyle::Solid)) => {
                let mut ring = RuntimeRoundedMask::default();
                ring.keep(shape);
                let hole = shape.inset(widths);
                if !hole.is_empty() {
                    ring.cut_out(hole);
                }
                mask.cut(tinted(ring.split(bounds), color))
            }
            _ => {
                let rects = rounded_pixel_rects(None, border, radii, outer, scale);
                self.fill(rects, mask)
            }
        };
        [background.unwrap_or_default(), border]
    }

    /// 돌리거나 기울인 상자의 `box_pieces`입니다.
    fn turned_box_pieces(
        self,
        background: Option<RuntimeSrgbColor>,
        border: RuntimeBorder,
        radii: RuntimeCornerRadii,
        outer: [i32; 4],
        scale: [f64; 2],
        mask: &RuntimeScreenMask,
    ) -> [Vec<RuntimePixelRect>; 2] {
        let widths = border.pixel_widths([outer[2] - outer[0], outer[3] - outer[1]], scale);
        let shape = Rounded::of(outer, radii.scaled(scale));
        let background = background.map(|color| {
            let inset = match radii.is_zero() {
                true => [0.0; 4],
                false => hidden_half(border, widths.map(f64::from)),
            };
            tinted(mask.turned_pieces(self, shape.inset(inset), None), color)
        });
        let line = even_line(border)
            .filter(|(_, style)| radii.is_zero() || *style == RuntimeBorderStyle::Solid);
        let border = match line {
            Some((color, style)) => {
                let bands = bands_of(style, widths).into_iter();
                let bands = bands.flat_map(|band| {
                    let width = band[1][0] - band[0][0];
                    let is_even = band[0] == [band[0][0]; 4] && band[1] == [band[1][0]; 4];
                    let thin = width * self.scale();
                    if radii.is_zero() && is_even && thin < 1.0 {
                        // 1픽셀보다 가는 선은 가운데가 같은 1픽셀 두께의 선으로 넓히고 그만큼 옅게 칠한다.
                        let more = (1.0 / self.scale() - width) / 2.0;
                        let [from, to] = [band[0][0] - more, band[1][0] + more];
                        let hole = shape.inset([to; 4]);
                        let mut line = mask.turned_pieces(self, shape.inset([from; 4]), Some(hole));
                        for piece in &mut line {
                            piece.coverage *= thin as f32;
                        }
                        return line;
                    }
                    let [from, hole] = band.map(|widths| shape.inset(widths));
                    mask.turned_pieces(self, from, Some(hole))
                });
                tinted(bands.collect(), color)
            }
            None if radii.is_zero() => match border.quads(outer, scale) {
                Some(quads) => {
                    let parts = quads.into_iter().map(Part::Quad);
                    mask.cut(gathered(parts, self, whole_edges(mask.area)))
                }
                None => self.fill(border.pixel_rects(outer, scale), mask),
            },
            None => self.fill(rounded_pixel_rects(None, border, radii, outer, scale), mask),
        };
        [background.unwrap_or_default(), border]
    }
}

/// 불투명한 테두리 밖으로 둥근 배경의 색이 배어 나오지 않게 테두리의 가운데까지만 칠할 때, 네 변에서 들어갈 거리입니다.
fn hidden_half(border: RuntimeBorder, widths: [f64; 4]) -> [f64; 4] {
    let sides = [border.top(), border.right(), border.bottom(), border.left()];
    let is_hidden = sides.into_iter().all(|side| side.hides_background());
    widths.map(|width| if is_hidden { width / 2.0 } else { 0.0 })
}

/// 보이는 변이 모두 같은 색의 실선이거나 두 줄이면 그 색과 모양입니다. 이음매 없이 한 번에 칠합니다.
fn even_line(border: RuntimeBorder) -> Option<(RuntimeSrgbColor, RuntimeBorderStyle)> {
    let sides = [border.top(), border.right(), border.bottom(), border.left()];
    let mut visible = sides.into_iter().filter(|side| side.width_css_px() > 0.0);
    let first = visible.next()?;
    let color = first.paint().color()?;
    let is_line = matches!(
        first.style(),
        RuntimeBorderStyle::Solid | RuntimeBorderStyle::Double
    );
    let is_even =
        visible.all(|side| side.style() == first.style() && side.paint().color() == Some(color));
    (is_line && is_even).then_some((color, first.style()))
}

/// 테두리를 이루는 줄마다, 테두리 상자의 네 변에서 줄이 시작하는 거리와 끝나는 거리입니다.
fn bands_of(style: RuntimeBorderStyle, widths: [i32; 4]) -> Vec<[[f64; 4]; 2]> {
    let widths = widths.map(f64::from);
    let is_double = style == RuntimeBorderStyle::Double && widths.iter().all(|px| *px >= 3.0);
    if !is_double {
        return vec![[[0.0; 4], widths]];
    }
    let thirds = widths.map(|px| ((px + 1.0) / 3.0).floor());
    let starts = [0, 1, 2, 3].map(|side| widths[side] - thirds[side]);
    vec![[[0.0; 4], thirds], [starts, widths]]
}

/// 위, 오른쪽, 아래, 왼쪽 변에서 `by`만큼 줄인 사각형입니다.
fn inset(edges: [f64; 4], [top, right, bottom, left]: [f64; 4]) -> [f64; 4] {
    [
        edges[0] + left,
        edges[1] + top,
        edges[2] - right,
        edges[3] - bottom,
    ]
}

fn tinted(pieces: Vec<RuntimeMaskedRect>, color: RuntimeSrgbColor) -> Vec<RuntimePixelRect> {
    let pieces = pieces.into_iter().map(|piece| RuntimePixelRect {
        edges: piece.edges,
        color: faded(color, piece.coverage),
    });
    pieces.collect()
}

/// 조금이라도 덮인 픽셀을 모두 담는 사각형입니다.
pub(super) fn whole_edges([left, top, right, bottom]: [f64; 4]) -> [i32; 4] {
    [
        left.floor() as i32,
        top.floor() as i32,
        right.ceil() as i32,
        bottom.ceil() as i32,
    ]
}

/// 픽셀 사이에 놓인 사각형이 덮은 픽셀과 그 비율입니다.
pub(super) fn covered_pieces(edges: [f64; 4]) -> Vec<RuntimeMaskedRect> {
    pieces_by(edges, corner_coverage)
}

/// `corner`는 가로와 세로로 덮인 비율에서 그 픽셀이 덮인 비율을 구합니다.
fn pieces_by(edges: [f64; 4], corner: impl Fn(f64, f64) -> f64) -> Vec<RuntimeMaskedRect> {
    let [left, top, right, bottom] = edges;
    let columns = spans(left, right);
    let rows = spans(top, bottom);
    let mut pieces = Vec::with_capacity(columns.len() * rows.len());
    for (rows, down) in &rows {
        for (columns, across) in &columns {
            let coverage = corner(*across, *down);
            if coverage > 0.0 {
                pieces.push(RuntimeMaskedRect {
                    edges: [columns[0], rows[0], columns[1], rows[1]],
                    coverage: coverage as f32,
                });
            }
        }
    }
    pieces
}

/// `outer`에서 `hole`을 뺀 고리가 덮은 픽셀과 그 비율입니다. `corner`는 빈자리의 귀퉁이에 놓인 픽셀이 빈 비율을 구합니다.
fn ring_pieces(
    outer: [f64; 4],
    hole: [f64; 4],
    corner: impl Fn(f64, f64) -> f64,
) -> Vec<RuntimeMaskedRect> {
    let holes = pieces_by(hole, corner);
    let mut pieces = Vec::new();
    for piece in covered_pieces(outer) {
        let mut rest = vec![piece];
        for hole in &holes {
            let cut = rest.into_iter().flat_map(|piece| without(piece, *hole));
            rest = cut.collect();
        }
        pieces.extend(rest);
    }
    pieces
}

/// `piece`에서 `hole`과 겹친 자리의 비율을 뺍니다.
fn without(piece: RuntimeMaskedRect, hole: RuntimeMaskedRect) -> Vec<RuntimeMaskedRect> {
    let ([left, top, right, bottom], coverage) = (piece.edges, piece.coverage);
    let shared = [
        left.max(hole.edges[0]),
        top.max(hole.edges[1]),
        right.min(hole.edges[2]),
        bottom.min(hole.edges[3]),
    ];
    if shared[0] >= shared[2] || shared[1] >= shared[3] {
        return vec![piece];
    }
    let parts = [
        ([left, top, right, shared[1]], coverage),
        ([left, shared[1], shared[0], shared[3]], coverage),
        (shared, coverage - hole.coverage),
        ([shared[2], shared[1], right, shared[3]], coverage),
        ([left, shared[3], right, bottom], coverage),
    ];
    let parts = parts
        .into_iter()
        .filter(|(edges, coverage)| edges[0] < edges[2] && edges[1] < edges[3] && *coverage > 0.0);
    let parts = parts.map(|(edges, coverage)| RuntimeMaskedRect { edges, coverage });
    parts.collect()
}

/// 한 축에서 덮인 비율이 같은 픽셀의 구간입니다.
fn spans(from: f64, to: f64) -> Vec<([i32; 2], f64)> {
    const SLACK: f64 = 1.0 / 1024.0;
    if to - from <= SLACK {
        return Vec::new();
    }
    let near = |px: f64| {
        if (px - px.round()).abs() < SLACK {
            px.round()
        } else {
            px
        }
    };
    let (from, to) = (near(from), near(to));
    let (first, last) = (from.floor(), to.ceil());
    if last - first <= 1.0 {
        // 한 픽셀 안에서 시작하고 끝나면 Chrome은 두 가장자리에서 따로 구한 비율을 곱한다.
        let covered = (last - from) * (to - first);
        return vec![([first as i32, last as i32], covered)];
    }
    let mut found = Vec::with_capacity(3);
    let (start, end) = (from.ceil(), to.floor());
    if start > from {
        found.push(([first as i32, start as i32], start - from));
    }
    if end > start {
        found.push(([start as i32, end as i32], 1.0));
    }
    if to > end {
        found.push(([end as i32, last as i32], to - end));
    }
    found
}

/// 변환한 자리에 그리는 것이 보이는 영역입니다. 단위는 화면의 픽셀입니다.
///
/// Chrome처럼 사각형끼리는 겹친 자리를 먼저 구한 다음에 덮인 비율을 셉니다.
#[derive(Clone, Debug)]
pub struct RuntimeScreenMask {
    pub(super) area: [f64; 4],
    pub(super) rounded: RuntimeRoundedMask,
}

impl Default for RuntimeScreenMask {
    fn default() -> Self {
        const FAR: f64 = (1 << 24) as f64;
        Self {
            area: [-FAR, -FAR, FAR, FAR],
            rounded: RuntimeRoundedMask::default(),
        }
    }
}

impl RuntimeScreenMask {
    /// `bounds` 안쪽만 남깁니다.
    pub(super) fn inside(mut self, bounds: [i32; 4]) -> Self {
        self.keep_rect(bounds.map(f64::from));
        self
    }

    pub(super) fn keep_rect(&mut self, edges: [f64; 4]) {
        self.area = shared(self.area, edges);
    }

    /// 픽셀에 맞춘 모양을 `map`으로 옮긴 영역만 남깁니다.
    pub(super) fn keep_shape(&mut self, shape: Rounded, map: RuntimePixelMap) {
        match map.is_upright() {
            true => self.rounded.keep(map.shape(shape)),
            false => self.rounded.keep_turned(shape, map),
        }
    }

    /// 사각형을 옮긴 자리가 이 영역 안에서 덮은 픽셀과 그 비율입니다.
    pub fn moved_pieces(&self, map: RuntimePixelMap, edges: [f64; 4]) -> Vec<RuntimeMaskedRect> {
        if map.is_upright() {
            return self.pieces(map.edges(edges));
        }
        let [left, top, right, bottom] = edges;
        let shape = Rounded::new([left, top], [right, bottom], Default::default());
        self.turned_pieces(map, shape, None)
    }

    /// 돌리거나 기울인 모양에서 `hole`을 뺀 자리가 이 영역 안에서 덮은 픽셀과 그 비율입니다.
    ///
    /// Chrome은 같은 변환 안에서 자르는 영역과는 비율을 곱하지 않고 작은 쪽을 씁니다.
    pub(super) fn turned_pieces(
        &self,
        map: RuntimePixelMap,
        shape: Rounded,
        hole: Option<Rounded>,
    ) -> Vec<RuntimeMaskedRect> {
        let hole = hole.map(|hole| Turned::hole(map, hole, f64::min));
        self.turned_with(map, shape, hole, |covered, hole| covered - hole)
    }

    /// 돌리거나 기울인 모양에서 `hole`의 바깥에 있는 자리입니다. 두 모양의 가장자리가 만나는 픽셀에서는 비율을 곱합니다.
    pub(super) fn turned_pieces_outside(
        &self,
        map: RuntimePixelMap,
        shape: Rounded,
        hole: Option<Rounded>,
    ) -> Vec<RuntimeMaskedRect> {
        let hole = hole.map(|hole| Turned::hole(map, hole, |across, down| across * down));
        self.turned_with(map, shape, hole, |covered, hole| covered * (1.0 - hole))
    }

    fn turned_with(
        &self,
        map: RuntimePixelMap,
        shape: Rounded,
        hole: Option<Turned>,
        cut: fn(f64, f64) -> f64,
    ) -> Vec<RuntimeMaskedRect> {
        if shape.is_empty() {
            return Vec::new();
        }
        let (own, rounded) = self.rounded.clone().without_turned(map);
        let own = own.unwrap_or_else(|| Turned::new(map)).keep(shape);
        let hole = hole.as_ref().map(|hole| (hole, cut));
        let pieces = own.pieces(hole, whole_edges(self.area));
        let rest = Self {
            area: self.area,
            rounded,
        };
        rest.within(pieces)
    }

    /// 픽셀마다 덮인 비율까지 셈한 조각에서 영역 안에 있는 것만 남깁니다.
    fn within(&self, pieces: Vec<RuntimeMaskedRect>) -> Vec<RuntimeMaskedRect> {
        let covers = covered_pieces(self.area);
        let pieces = pieces.into_iter().flat_map(|piece| {
            let covers = covers.iter();
            covers.filter_map(move |cover| {
                Some(RuntimeMaskedRect {
                    edges: overlap(piece.edges, cover.edges)?,
                    coverage: piece.coverage * cover.coverage,
                })
            })
        });
        self.inside_rounded(pieces.collect())
    }

    /// 자리 `at`에서 시작하는 1픽셀 영역이 이 영역과 겹치는지 확인합니다.
    pub(super) fn touches(&self, at: [f64; 2]) -> bool {
        let is_in = |axis: usize| {
            let [from, to] = [self.area[axis], self.area[axis + 2]];
            from < to && at[axis] < to && at[axis] + 1.0 > from
        };
        is_in(0) && is_in(1) && self.rounded.touches(at)
    }

    /// 영역을 오른쪽과 아래로 정수 픽셀만큼 옮긴 둥근 영역입니다. 직사각형 범위까지 담습니다.
    pub(super) fn moved(self, by: [i32; 2]) -> RuntimeRoundedMask {
        let [left, top, right, bottom] = self.area;
        let mut mask = self.rounded;
        mask.keep(Rounded::new(
            [left, top],
            [right, bottom],
            Default::default(),
        ));
        mask.moved(by.map(f64::from))
    }

    /// 옮긴 사각형을 칠할 조각입니다.
    pub fn fill(&self, edges: [f64; 4], color: RuntimeSrgbColor) -> Vec<RuntimePixelRect> {
        tinted(self.pieces(edges), color)
    }

    /// 옮긴 사각형이 덮은 픽셀과 그 비율입니다.
    pub fn pieces(&self, edges: [f64; 4]) -> Vec<RuntimeMaskedRect> {
        self.inside_rounded(covered_pieces(shared(self.area, edges)))
    }

    /// 옮긴 둥근 모양이 덮은 픽셀과 그 비율입니다.
    pub(super) fn rounded_pieces(&self, shape: Rounded, area: [f64; 4]) -> Vec<RuntimeMaskedRect> {
        let mut mask = RuntimeRoundedMask::default();
        mask.keep(shape);
        let pieces = covered_pieces(shared(self.area, area)).into_iter();
        let pieces = pieces.flat_map(|piece| {
            let parts = mask.split(piece.edges).into_iter();
            parts.map(move |part| RuntimeMaskedRect {
                coverage: part.coverage * piece.coverage,
                ..part
            })
        });
        self.inside_rounded(pieces.collect())
    }

    /// `outer`에서 `hole`을 뺀 고리가 이 영역 안에서 덮은 픽셀과 그 비율입니다.
    pub(super) fn ring(&self, outer: [f64; 4], hole: [f64; 4]) -> Vec<RuntimeMaskedRect> {
        let [outer, hole] = [outer, hole].map(|edges| shared(self.area, edges));
        self.inside_rounded(ring_pieces(outer, hole, |across, down| across * down))
    }

    /// 사각형 `outer`의 안쪽을 두르는, 두께가 같은 선이 덮은 픽셀과 그 비율입니다. Chrome은 1픽셀보다 가는 선을 가운데가
    /// 같은 1픽셀 두께의 선으로 넓히고 그만큼 옅게 칠합니다.
    fn stroke(&self, outer: [f64; 4], width: f64) -> Vec<RuntimeMaskedRect> {
        let wide = width.max(1.0);
        let outer = inset(outer, [(width - wide) / 2.0; 4]);
        let hole = inset(outer, [wide; 4]);
        let [outer, hole] = [outer, hole].map(|edges| shared(self.area, edges));
        let mut pieces = ring_pieces(outer, hole, f64::min);
        for piece in &mut pieces {
            piece.coverage *= width.min(1.0) as f32;
        }
        self.inside_rounded(pieces)
    }

    fn inside_rounded(&self, pieces: Vec<RuntimeMaskedRect>) -> Vec<RuntimeMaskedRect> {
        if self.rounded.is_empty() {
            return pieces;
        }
        let pieces = pieces.into_iter().flat_map(|piece| {
            let parts = self.rounded.split(piece.edges).into_iter();
            parts.map(move |part| RuntimeMaskedRect {
                coverage: part.coverage * piece.coverage,
                ..part
            })
        });
        pieces.collect()
    }

    /// 픽셀마다 덮인 비율까지 셈한 조각에서 영역 안에 있는 것만 남깁니다.
    pub fn cut(&self, pieces: Vec<RuntimePixelRect>) -> Vec<RuntimePixelRect> {
        let covers = covered_pieces(self.area);
        let pieces = pieces.into_iter().flat_map(|piece| {
            let covers = covers.iter();
            covers.filter_map(move |cover| {
                Some(RuntimePixelRect {
                    edges: overlap(piece.edges, cover.edges)?,
                    color: faded(piece.color, cover.coverage),
                })
            })
        });
        self.cut_rounded(pieces.collect())
    }

    fn cut_rounded(&self, rects: Vec<RuntimePixelRect>) -> Vec<RuntimePixelRect> {
        if self.rounded.is_empty() {
            return rects;
        }
        let rects = rects.into_iter();
        rects
            .flat_map(|rect| tinted(self.rounded.split(rect.edges), rect.color))
            .collect()
    }
}

/// 겹친 자리입니다. 겹치지 않으면 없습니다.
fn overlap(a: [i32; 4], b: [i32; 4]) -> Option<[i32; 4]> {
    let edges = [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ];
    (edges[0] < edges[2] && edges[1] < edges[3]).then_some(edges)
}

pub(super) fn shared(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0].max(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].min(b[3]),
    ]
}

/// 덮인 비율만큼 비치게 한 색입니다.
fn faded(color: RuntimeSrgbColor, coverage: f32) -> RuntimeSrgbColor {
    let alpha = color.alpha() * coverage;
    let faded = RuntimeSrgbColor::new(color.red(), color.green(), color.blue(), alpha);
    faded.unwrap_or(color)
}

impl RuntimeRenderSnapshot {
    /// 변환한 상자의 배경색과, 그 위에 놓이는 테두리를 화면의 픽셀로 나눈 조각입니다. 변환하지 않은 상자에는 없습니다.
    /// `scale`은 CSS 1px이 차지하는 픽셀 수입니다.
    pub fn mapped_box(
        &self,
        item: &RuntimeRenderBox,
        scale: [f64; 2],
    ) -> Option<[Vec<RuntimePixelRect>; 2]> {
        let place = self.box_place(item.node_id());
        let map = place.map()?;
        let item = place.shown_box(item);
        let mask = place.screen_mask(item.clip_css_px(), item.rounded_clip(), scale);
        let outer = snap_edges(item.frame_css_px().edges_px(scale));
        Some(match item.native_button() {
            Some(button) if map.is_upright() => {
                let rects = button.mapped_rects(outer, scale, map);
                [mask.cut(rects), Vec::new()]
            }
            Some(button) => {
                let mut mask = mask;
                if map.keeps_axes() {
                    // Chrome은 옮긴 테두리 상자를 가장 가까운 픽셀에 맞춘 범위 밖에는 칠하지 않는다.
                    let edges = map.edges(outer.map(f64::from));
                    mask.keep_rect(edges.map(|edge| f64::from(snap_to_pixel(edge))));
                }
                [
                    map.fill(button.pixel_rects(outer, scale), &mask),
                    Vec::new(),
                ]
            }
            None => {
                let (color, radii) = (item.paint().color(), item.corner_radii());
                let border = item.border();
                let [under, mut over] = map.box_pieces(color, border, radii, outer, scale, &mask);
                // Chrome은 스크롤하는 내용을 담은 층에도 불투명한 배경색을 칠한다.
                let window = place.layer_window(item.node_id(), scale[0]);
                let color = color.filter(|color| color.alpha() == 1.0);
                if let (Some(window), Some(color)) = (window, color)
                    && background_range(&item).is_empty()
                {
                    over.extend(mask.fill(window, color));
                }
                [under, over]
            }
        })
    }

    /// 변환한 이미지를 칠할 조각과 그 변환입니다. `item`은 `shown_box`가 옮긴 상자이고 `shown`은 픽셀에 맞춘, 그림이 보이는 자리이고 `insets`는 테두리와 안쪽
    /// 여백입니다. 변환하지 않았으면 없습니다.
    pub fn mapped_image(
        &self,
        item: &RuntimeRenderBox,
        shown: [i32; 4],
        insets: [f32; 4],
        scale: [f64; 2],
    ) -> Option<(RuntimePixelMap, Vec<RuntimeMaskedRect>)> {
        let place = self.box_place(item.node_id());
        let map = place.map()?;
        let mut mask = place.screen_mask(item.clip_css_px(), item.rounded_clip(), scale);
        let radii = item.corner_radii();
        if !radii.is_zero() {
            let clip = RuntimeRoundedClip::new(item.frame_css_px(), radii, insets, None).ok()?;
            mask.keep_shape(clip.shape(scale), map);
        }
        Some((map, mask.moved_pieces(map, shown.map(f64::from))))
    }

    /// 변환한 상자를 두르는 선을 화면의 픽셀로 나눈 조각입니다. 변환하지 않았으면 없습니다.
    pub fn mapped_outline(
        &self,
        outline: &RuntimeOutline,
        scale: [f64; 2],
    ) -> Option<Vec<RuntimePixelRect>> {
        let place = self.box_place(outline.node_id());
        let map = place.map()?;
        let outline = place.shown_outline(outline);
        let mask = place.screen_mask(outline.clip_css_px(), outline.rounded_clip(), scale);
        if let Some((border, radii, outer)) = outline.frame(scale) {
            let [_, line] = map.box_pieces(None, border, radii, outer, [1.0; 2], &mask);
            return Some(line);
        }
        Some(map.fill(outline.pixel_rects(scale), &mask))
    }
}

#[cfg(test)]
#[path = "transformed_box_tests.rs"]
mod tests;
