//! 선이 글자의 획과 겹치지 않도록 비우는 틈을 구합니다.

use swash::{
    FontRef, GlyphId,
    scale::{ScaleContext, outline::Outline},
    zeno::{Angle, Command, PathData, Transform},
};

use crate::{TextLayoutError, TextLayoutSnapshot, TextNodeFragment, TextRun};

/// 틈의 양옆에 두는 여백은 선의 두께와 같고 이 값보다 넓지 않습니다.
const MAX_MARGIN_PX: f64 = 13.0;
/// 곡선을 이만큼의 선분으로 나누어 선과 만나는 자리를 찾습니다.
const CURVE_STEPS: u8 = 32;
/// 글자 모양의 좌표는 1/64 단위로 반올림된다. 이만큼 크게 꺼내서 오차를 줄인다.
const OUTLINE_SCALE: f32 = 64.0;

/// 선에서 비우는 자리입니다. 단위는 화면의 픽셀이고 y 좌표는 글자의 기준선부터 잽니다.
pub(super) struct Gap {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

/// 한 구간에 있는 글자의 획입니다.
pub(super) struct GlyphInk<'a> {
    layout: &'a TextLayoutSnapshot,
    first: (usize, usize),
    last: (usize, usize),
    offset_x: f32,
    /// 그리는 기준선에서 픽셀에 맞추기 전의 기준선까지의 거리
    fraction: f64,
    scale: f64,
}

type Point = [f64; 2];

impl<'a> GlyphInk<'a> {
    pub(super) fn new(
        layout: &'a TextLayoutSnapshot,
        fragment: &TextNodeFragment,
        offset_x: f32,
        fraction: f64,
        scale: f64,
    ) -> Self {
        Self {
            layout,
            first: fragment.first_glyph,
            last: fragment.last_glyph,
            offset_x,
            fraction,
            scale,
        }
    }

    /// `top`과 `bottom` 사이를 지나는 글자마다 비울 자리를 구합니다.
    pub(super) fn gaps(
        &self,
        [top, bottom]: [f64; 2],
        thickness: f64,
    ) -> Result<Vec<Gap>, TextLayoutError> {
        // 선에 반 픽셀도 걸치지 않는 획은 피하지 않는다.
        let band = [top + 0.5, (bottom - 0.5).max(top + 0.5)];
        let margin = thickness.min(MAX_MARGIN_PX);
        let mut gaps = Vec::new();
        let mut context = ScaleContext::new();
        for run_index in self.first.0..=self.last.0 {
            let run = &self.layout.runs[run_index];
            let begin = if run_index == self.first.0 {
                self.first.1
            } else {
                0
            };
            let end = if run_index == self.last.0 {
                self.last.1 + 1
            } else {
                run.glyphs.len()
            };
            let mut outlines = Outlines::new(run, self.scale, &mut context)?;
            for glyph in &run.glyphs[begin..end] {
                let text = self.layout.text.get(glyph.cluster_text_range.start..);
                if text
                    .and_then(|text| text.chars().next())
                    .is_none_or(is_never_skipped)
                {
                    continue;
                }
                let x = (f64::from(glyph.x) + f64::from(self.offset_x)) * self.scale;
                // 획은 픽셀에 맞추기 전의 자리에서 찾는다.
                let y = f64::from(glyph.y - run.baseline) * self.scale + self.fraction;
                let Some(outline) = outlines.outline(glyph.id) else {
                    continue;
                };
                let Some([left, right]) = crossing(&outline, band.map(|edge| edge - y)) else {
                    continue;
                };
                gaps.push(Gap {
                    left: x + left - margin,
                    right: x + right + margin,
                    top: band[0] - 1.0,
                    bottom: band[1] + 1.0,
                });
            }
        }
        Ok(gaps)
    }
}

/// 한 글꼴의 글자 모양을 화면 크기의 [`OUTLINE_SCALE`]배로 꺼냅니다.
struct Outlines<'a> {
    scaler: swash::scale::Scaler<'a>,
    embolden: f32,
    skew: Option<Transform>,
}

impl<'a> Outlines<'a> {
    fn new(
        run: &'a TextRun,
        scale: f64,
        context: &'a mut ScaleContext,
    ) -> Result<Self, TextLayoutError> {
        let invalid = || TextLayoutError::InvalidRasterFont(run.font_family.clone());
        let index = usize::try_from(run.font_data.index).map_err(|_| invalid())?;
        let font = FontRef::from_index(run.font_data.data.as_ref(), index).ok_or_else(invalid)?;
        let size = (f64::from(run.font_size) * scale) as f32;
        Ok(Self {
            scaler: context
                .builder(font)
                .size(size * OUTLINE_SCALE)
                .normalized_coords(run.normalized_coords.iter())
                .build(),
            embolden: super::super::raster::synthetic_bold_px(run, size) * OUTLINE_SCALE,
            skew: run
                .synthesis_skew_degrees
                .map(|angle| Transform::skew(Angle::from_degrees(angle), Angle::ZERO)),
        })
    }

    fn outline(&mut self, id: u32) -> Option<Outline> {
        let mut outline = self.scaler.scale_outline(GlyphId::try_from(id).ok()?)?;
        if self.embolden != 0.0 {
            outline.embolden(self.embolden, self.embolden);
        }
        if let Some(skew) = &self.skew {
            outline.transform(skew);
        }
        Some(outline)
    }
}

/// 글자의 획이 `band` 안에서 차지하는 왼쪽 끝과 오른쪽 끝입니다. y 좌표는 아래로 갈수록 큽니다.
fn crossing(outline: &Outline, band: [f64; 2]) -> Option<[f64; 2]> {
    let mut span = [f64::INFINITY, f64::NEG_INFINITY];
    let mut start = [0.0, 0.0];
    let mut last = [0.0, 0.0];
    let point = |point: swash::zeno::Point| {
        [point.x, -point.y].map(|value| f64::from(value) / f64::from(OUTLINE_SCALE))
    };
    for command in outline.path().commands() {
        match command {
            Command::MoveTo(to) => {
                start = point(to);
                last = start;
            }
            Command::LineTo(to) => {
                let to = point(to);
                extend(&mut span, &[last, to], band);
                last = to;
            }
            Command::QuadTo(control, to) => {
                let to = point(to);
                extend(&mut span, &[last, point(control), to], band);
                last = to;
            }
            Command::CurveTo(first, second, to) => {
                let to = point(to);
                extend(&mut span, &[last, point(first), point(second), to], band);
                last = to;
            }
            Command::Close => {
                extend(&mut span, &[last, start], band);
                last = start;
            }
        }
    }
    (span[0] < span[1]).then_some(span)
}

/// 선분이나 곡선이 `band`의 두 변과 만나는 자리와, `band` 안에 있는 점까지 `span`을 넓힙니다.
///
/// Chrome처럼 곡선의 조절점도 셉니다.
fn extend(span: &mut [f64; 2], points: &[Point], [top, bottom]: [f64; 2]) {
    let mut include = |x: f64| {
        span[0] = span[0].min(x);
        span[1] = span[1].max(x);
    };
    let ys = points.iter().map(|point| point[1]);
    if ys.clone().all(|y| y <= top) || ys.clone().all(|y| y >= bottom) {
        return;
    }
    for [x, y] in points {
        if top < *y && *y < bottom {
            include(*x);
        }
    }
    let steps = if points.len() == 2 { 1 } else { CURVE_STEPS };
    let mut from = points[0];
    for step in 1..=steps {
        let to = point_at(points, f64::from(step) / f64::from(steps));
        // 획의 끝이 변에 닿기만 하면 세지 않는다.
        for (edge, sign) in [(top, 1.0), (bottom, -1.0)] {
            let is_inside = |point: Point| (point[1] - edge) * sign > 0.0;
            if is_inside(from) != is_inside(to) {
                let part = (edge - from[1]) / (to[1] - from[1]);
                include(from[0] + part * (to[0] - from[0]));
            }
        }
        from = to;
    }
}

/// 점이 네 개 이하인 베지에 곡선에서 `t`에 있는 점입니다.
fn point_at(points: &[Point], t: f64) -> Point {
    let mut moved = [[0.0; 2]; 4];
    moved[..points.len()].copy_from_slice(points);
    for count in (1..points.len()).rev() {
        for index in 0..count {
            let [from, to] = [moved[index], moved[index + 1]];
            moved[index] = [0, 1].map(|axis| from[axis] + t * (to[axis] - from[axis]));
        }
    }
    moved[0]
}

/// 획이 선과 겹쳐도 비우지 않는 글자입니다. 한자와 가나, 한글, 빗금과 밑줄 문자입니다.
pub(super) fn is_never_skipped(value: char) -> bool {
    matches!(value,
        '/' | '\\' | '_'
        | '\u{1100}'..='\u{11ff}'
        | '\u{3130}'..='\u{318f}'
        | '\u{a960}'..='\u{a97f}'
        | '\u{ac00}'..='\u{d7ff}'
        | '\u{10080}'..='\u{100ff}')
        || is_cjk_ideograph_or_symbol(value)
}

fn is_cjk_ideograph_or_symbol(value: char) -> bool {
    CJK_IDEOGRAPHS_AND_SYMBOLS
        .binary_search_by(|&(first, last)| {
            if last < value {
                std::cmp::Ordering::Less
            } else if first > value {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// Chromium이 한자와 함께 다루는 글자의 범위입니다. 그림 문자는 한 범위로 묶었습니다.
const CJK_IDEOGRAPHS_AND_SYMBOLS: &[(char, char)] = &[
    ('\u{02c7}', '\u{02c7}'),
    ('\u{02ca}', '\u{02cb}'),
    ('\u{02d9}', '\u{02d9}'),
    ('\u{2020}', '\u{2021}'),
    ('\u{2030}', '\u{2030}'),
    ('\u{203b}', '\u{203c}'),
    ('\u{2042}', '\u{2042}'),
    ('\u{2047}', '\u{2049}'),
    ('\u{2051}', '\u{2051}'),
    ('\u{20dd}', '\u{20de}'),
    ('\u{2100}', '\u{2100}'),
    ('\u{2103}', '\u{2103}'),
    ('\u{2105}', '\u{2105}'),
    ('\u{2109}', '\u{210a}'),
    ('\u{2113}', '\u{2113}'),
    ('\u{2116}', '\u{2116}'),
    ('\u{2121}', '\u{2121}'),
    ('\u{212b}', '\u{212b}'),
    ('\u{213b}', '\u{213b}'),
    ('\u{2150}', '\u{2152}'),
    ('\u{2156}', '\u{215a}'),
    ('\u{2160}', '\u{216b}'),
    ('\u{2170}', '\u{217b}'),
    ('\u{217f}', '\u{217f}'),
    ('\u{2189}', '\u{2189}'),
    ('\u{2307}', '\u{2307}'),
    ('\u{2312}', '\u{2312}'),
    ('\u{23be}', '\u{23cc}'),
    ('\u{23ce}', '\u{23ce}'),
    ('\u{2423}', '\u{2423}'),
    ('\u{2460}', '\u{2492}'),
    ('\u{249c}', '\u{24ff}'),
    ('\u{25a0}', '\u{25a2}'),
    ('\u{25aa}', '\u{25ab}'),
    ('\u{25b1}', '\u{25b3}'),
    ('\u{25b6}', '\u{25b7}'),
    ('\u{25bc}', '\u{25bd}'),
    ('\u{25c0}', '\u{25c1}'),
    ('\u{25c6}', '\u{25c7}'),
    ('\u{25c9}', '\u{25c9}'),
    ('\u{25cb}', '\u{25cc}'),
    ('\u{25ce}', '\u{25d3}'),
    ('\u{25e2}', '\u{25e6}'),
    ('\u{25ef}', '\u{25ef}'),
    ('\u{2600}', '\u{2603}'),
    ('\u{2605}', '\u{2606}'),
    ('\u{260e}', '\u{260e}'),
    ('\u{2616}', '\u{2617}'),
    ('\u{2660}', '\u{266f}'),
    ('\u{2672}', '\u{267d}'),
    ('\u{26a0}', '\u{26a0}'),
    ('\u{2713}', '\u{2713}'),
    ('\u{271a}', '\u{271a}'),
    ('\u{273f}', '\u{2740}'),
    ('\u{2756}', '\u{2756}'),
    ('\u{2763}', '\u{2763}'),
    ('\u{2776}', '\u{277f}'),
    ('\u{2b1a}', '\u{2b1a}'),
    ('\u{2e80}', '\u{2fdf}'),
    ('\u{2ff0}', '\u{302d}'),
    ('\u{3031}', '\u{312f}'),
    ('\u{3190}', '\u{31ef}'),
    ('\u{3200}', '\u{9fff}'),
    ('\u{f860}', '\u{f862}'),
    ('\u{f900}', '\u{faff}'),
    ('\u{fe10}', '\u{fe12}'),
    ('\u{fe19}', '\u{fe19}'),
    ('\u{fe30}', '\u{fe6f}'),
    ('\u{ff00}', '\u{ff0c}'),
    ('\u{ff0e}', '\u{ff1a}'),
    ('\u{ff1d}', '\u{ff1d}'),
    ('\u{ff1f}', '\u{ffef}'),
    ('\u{16fe0}', '\u{18aff}'),
    ('\u{1b000}', '\u{1b12f}'),
    ('\u{1b170}', '\u{1b2ff}'),
    ('\u{1f000}', '\u{1faff}'),
    ('\u{20000}', '\u{2ffff}'),
];
