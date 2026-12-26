//! 글자에 긋는 밑줄과 윗줄, 취소선의 자리를 계산합니다.
//!
//! 선의 두께와 자리는 화면의 픽셀에 맞춥니다. 그래서 글자의 배치와 달리 화면 배율을 함께 받습니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::NodeId;

use super::{TextLayoutEngine, raster::snap_to_pixel as snap, run_styles};
use crate::{InlineRunStyle, ParagraphInput, TextLayoutError, TextLayoutSnapshot, TextRect};

mod skip_ink;
use skip_ink::Gap;

/// 선의 두께입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DecorationThickness {
    /// 글자 크기의 10분의 1
    #[default]
    Auto,
    /// 글꼴에 적힌 밑줄의 두께
    FromFont,
    /// 길이와, 글자 크기에 대한 비율을 더한 값
    Length { px: f32, em: f32 },
}

/// 요소 하나가 글자에 긋는 선입니다. `color`는 결과에 그대로 옮깁니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextDecoration<C> {
    pub underline: bool,
    pub overline: bool,
    pub line_through: bool,
    /// 같은 선을 나란히 두 번 긋습니다.
    pub is_double: bool,
    pub thickness: DecorationThickness,
    pub color: C,
}

/// 문단의 글자에 긋는 선입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParagraphDecorations<'a, C> {
    /// 문단을 담은 상자와 그 바깥의 상자가 긋는 선. 바깥 상자부터 놓는다.
    pub blocks: &'a [TextDecoration<C>],
    /// 문단 안의 요소가 긋는 선
    pub inlines: &'a BTreeMap<NodeId, TextDecoration<C>>,
    /// `runs`의 글자마다, 그릴 때 배치한 자리에서 아래로 옮기는 거리(CSS px). 밑줄은 배치한 기준선에서, 나머지
    /// 선은 그린 기준선에서 잽니다.
    pub glyph_shifts: &'a [Vec<f32>],
    /// 문단 안의 요소가 줄에서 옮겨 간 거리(CSS px). 바깥 요소가 옮긴 거리도 더한다.
    pub inline_offsets: &'a BTreeMap<NodeId, [f32; 2]>,
    /// 밑줄과 윗줄이 획을 피하지 않는 글을 가진 문단 안의 요소
    pub crossed_inlines: &'a BTreeSet<NodeId>,
    /// 문단에 바로 놓인 글의 획도 피하지 않는지 여부
    pub is_crossed: bool,
}

/// 글자에 그은 선의 한 조각입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorationRect<C> {
    /// 글자를 그리는 원점을 기준으로 한 자리 (CSS px)
    pub rect: TextRect,
    pub color: C,
    /// `runs`의 번호와 그 안의 글자 번호
    pub glyph: (usize, usize),
    /// 참이면 `glyph` 위에, 거짓이면 아래에 그립니다.
    pub is_above_text: bool,
    /// 왼쪽 끝과 오른쪽 끝이 글자의 획을 피해 끊겼으면, 픽셀에 맞추기 전의 끝(CSS px)
    pub cuts: [Option<f32>; 2],
}

/// 선을 긋는 글꼴의 크기입니다. 단위는 화면의 픽셀입니다.
#[derive(Clone, Copy, Default)]
struct FontPixels {
    size: f64,
    ascent: f64,
    underline_size: f64,
}

impl FontPixels {
    fn thickness(self, thickness: DecorationThickness, scale: f64) -> f64 {
        let auto = self.size / 10.0;
        let thickness = match thickness {
            DecorationThickness::Auto => auto,
            DecorationThickness::FromFont if self.underline_size > 0.0 => self.underline_size,
            DecorationThickness::FromFont => auto,
            DecorationThickness::Length { px, em } => {
                (f64::from(px) * scale + f64::from(em) * self.size).round()
            }
        };
        thickness.max(1.0)
    }
}

/// 선 하나의 자리입니다. y 좌표는 글자의 기준선부터 잽니다.
struct Line {
    top: f64,
    thickness: f64,
    /// 나란히 긋는 두 번째 선까지의 거리
    second: Option<f64>,
}

impl Line {
    /// `baseline_shift`는 글자를 그리는 기준선에서 맞추기 전의 기준선까지의 거리입니다. Chrome은
    /// 밑줄만 맞추기 전의 기준선에서 잽니다.
    fn underline(thickness: f64, is_double: bool, baseline_shift: f64) -> Self {
        Self {
            top: (thickness / 2.0).ceil().max(1.0) + baseline_shift,
            thickness,
            second: is_double.then_some(thickness + 1.0),
        }
    }

    fn overline(thickness: f64, is_double: bool, text_top: f64) -> Self {
        Self {
            top: text_top - thickness.floor(),
            thickness,
            second: is_double.then_some(-thickness - 1.0),
        }
    }

    /// `ascent`는 선을 그은 요소의 글꼴에서, `text_top`은 글자의 글꼴에서 얻습니다.
    fn line_through(thickness: f64, is_double: bool, text_top: f64, ascent: f64) -> Self {
        Self {
            top: text_top + 2.0 * ascent / 3.0 - thickness / 2.0,
            thickness,
            second: is_double.then_some((thickness + 1.0).floor()),
        }
    }

    /// 두 선이 차지하는 위쪽 끝과 아래쪽 끝입니다.
    fn bounds(&self) -> [f64; 2] {
        let second = self.second.unwrap_or_default();
        [
            self.top + second.min(0.0),
            self.top + self.thickness + second.max(0.0),
        ]
    }
}

/// 화면의 픽셀로 나타낸 사각형입니다.
#[derive(Clone, Copy)]
struct PixelRect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// 선을 긋는 글자 구간입니다. 기준선은 픽셀에 맞춰져 있습니다.
struct Span {
    left: f64,
    right: f64,
    baseline: f64,
}

impl Span {
    /// 선과 틈을 픽셀에 맞추고, 선에서 틈을 뺍니다. 선의 양 끝은 글자의 자리 그대로 둡니다.
    fn pieces(&self, line: &Line, gaps: &[Gap]) -> Vec<PixelRect> {
        let tops = [Some(line.top), line.second.map(|second| line.top + second)];
        let mut pieces: Vec<_> = tops
            .into_iter()
            .flatten()
            .map(|top| {
                let top = self.baseline + snap(top);
                PixelRect {
                    left: self.left,
                    top,
                    right: self.right,
                    bottom: top + line.thickness.floor().max(1.0),
                }
            })
            .collect();
        for gap in gaps {
            let hole = PixelRect {
                left: (gap.left + 0.5).floor(),
                top: self.baseline + snap(gap.top),
                right: (gap.right + 0.5).floor(),
                bottom: self.baseline + snap(gap.bottom),
            };
            pieces = pieces
                .into_iter()
                .flat_map(|piece| piece.without(hole))
                .collect();
        }
        pieces.retain(|piece| !piece.is_empty());
        pieces
    }
}

impl PixelRect {
    fn is_empty(self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }

    fn to_css(self, scale: f64) -> TextRect {
        TextRect {
            x: (self.left / scale) as f32,
            y: (self.top / scale) as f32,
            width: ((self.right - self.left) / scale) as f32,
            height: ((self.bottom - self.top) / scale) as f32,
        }
    }

    /// `hole`과 겹치는 부분을 빼고 남은 사각형입니다.
    fn without(self, hole: Self) -> impl Iterator<Item = Self> {
        let top = hole.top.clamp(self.top, self.bottom);
        let bottom = hole.bottom.clamp(top, self.bottom);
        let left = hole.left.clamp(self.left, self.right);
        let right = hole.right.clamp(left, self.right);
        [
            Self {
                bottom: top,
                ..self
            },
            Self {
                top,
                right: left,
                bottom,
                ..self
            },
            Self {
                left: right,
                top,
                bottom,
                ..self
            },
            Self {
                top: bottom,
                ..self
            },
        ]
        .into_iter()
        .filter(|piece| !piece.is_empty())
    }
}

impl TextLayoutEngine {
    /// 문단의 글자에 긋는 선을 그리는 순서대로 구합니다.
    ///
    /// `offset`은 픽셀에 맞춘 원점에서 문단까지의 거리(CSS px)입니다. 결과도 그 원점에서 잽니다.
    pub fn decoration_rects<C: Copy>(
        &mut self,
        input: &ParagraphInput,
        layout: &TextLayoutSnapshot,
        decorations: ParagraphDecorations<'_, C>,
        offset: [f32; 2],
        device_scale_factor: f32,
    ) -> Result<Vec<DecorationRect<C>>, TextLayoutError> {
        self.check_snapshot(layout, device_scale_factor)?;
        let scale = f64::from(device_scale_factor);
        let to_pixels = |value: f32, offset: f32| (f64::from(value) + f64::from(offset)) * scale;
        let mut fonts = Vec::new();
        let mut result = Vec::new();
        for item in &layout.text_fragments {
            let run = &layout.runs[item.first_glyph.0];
            let owners = &run.glyphs[item.first_glyph.1].sources[0].inline_ancestors;
            // 요소마다 자기 글꼴로 두께를 정한다. 바깥 상자의 선은 문단의 글꼴로 긋는다.
            let blocks = decorations.blocks.iter().map(|decoration| (decoration, 0));
            let inlines = owners.iter().enumerate();
            let inlines = inlines
                .filter_map(|(depth, owner)| Some((decorations.inlines.get(owner)?, depth + 1)));
            let applied: Vec<_> = blocks.chain(inlines).collect();
            if applied.is_empty() {
                continue;
            }
            // 글자를 그리는 기준선은 픽셀에 맞춰져 있다. 선의 자리는 맞추기 전의 기준선에서 재고, 선마다 따로
            // 픽셀에 맞춘다.
            let exact_baseline = to_pixels(run.baseline, offset[1]);
            let (run_index, glyph_index) = item.first_glyph;
            let shift = decorations.glyph_shifts[run_index][glyph_index];
            let painted = exact_baseline + f64::from(shift) * scale;
            let baseline = snap(painted);
            // f32로 계산한 좌표의 오차는 버린다.
            let fraction = ((painted - baseline) * 64.0).round() / 64.0;
            let span = Span {
                left: to_pixels(item.x, offset[0]),
                right: to_pixels(item.x + item.width, offset[0]),
                baseline,
            };
            let ascent = self.font_pixels(input, owners, scale, &mut fonts).ascent;
            let text_top = fraction - ascent;
            // 선을 그은 요소가 아니라 글을 가진 요소의 값을 따른다.
            let is_crossed = owners.last().map_or(decorations.is_crossed, |owner| {
                decorations.crossed_inlines.contains(owner)
            });
            let ink = skip_ink::GlyphInk::new(layout, item, offset[0], fraction, scale);
            let mut gaps = Vec::new();
            let mut above_text = Vec::new();
            // Chrome은 글자를 위아래로 옮겨도 밑줄을 그은 요소의 기준선에서 밑줄의 자리를 잰다. 나머지 선은
            // 글자를 따라간다.
            let underlined_from = |depth: usize| {
                let owner = depth.checked_sub(1).map(|depth| owners[depth]);
                let mut elements = layout.inline_boxes.iter();
                let element = elements
                    .find(|item| Some(item.node) == owner && item.line_index == run.line_index);
                let line = layout.lines[run.line_index].baseline;
                let baseline = element.map_or(line, |item| item.baseline);
                // `offset`에는 글자를 옮긴 거리가 들어 있다. 밑줄은 자신을 그은 요소가 옮긴 만큼만 옮긴다.
                let moved = owner.map_or(0.0, |owner| {
                    decorating_offset(
                        input,
                        layout,
                        decorations.inline_offsets,
                        owner,
                        run.line_index,
                    )
                });
                let own = owners
                    .last()
                    .and_then(|owner| decorations.inline_offsets.get(owner));
                let moved = moved - own.map_or(0.0, |offset| offset[1]);
                to_pixels(baseline + moved, offset[1])
            };
            for (decoration, depth) in applied {
                let color = decoration.color;
                let is_double = decoration.is_double;
                let font = self.font_pixels(input, &owners[..depth], scale, &mut fonts);
                let thickness = font.thickness(decoration.thickness, scale);
                let shift = underlined_from(depth) - baseline;
                let underline = Line::underline(thickness, is_double, shift);
                let overline = Line::overline(thickness, is_double, text_top);
                let below_text = [
                    decoration.underline.then_some(underline),
                    decoration.overline.then_some(overline),
                ];
                for line in below_text.into_iter().flatten() {
                    // 앞의 선이 피한 글자는 뒤의 선도 피한다.
                    if !is_crossed {
                        gaps.extend(ink.gaps(line.bounds(), thickness)?);
                    }
                    let pieces = span.pieces(&line, &gaps).into_iter();
                    result.extend(pieces.map(|piece| DecorationRect {
                        rect: piece.to_css(scale),
                        color,
                        glyph: item.first_glyph,
                        is_above_text: false,
                        cuts: cuts(piece, &gaps, scale),
                    }));
                }
                if decoration.line_through {
                    let line = Line::line_through(thickness, is_double, text_top, font.ascent);
                    let pieces = span.pieces(&line, &[]).into_iter();
                    above_text.extend(pieces.map(|piece| DecorationRect {
                        rect: piece.to_css(scale),
                        color,
                        glyph: item.last_glyph,
                        is_above_text: true,
                        cuts: [None; 2],
                    }));
                }
            }
            result.append(&mut above_text);
        }
        Ok(result)
    }

    fn font_pixels(
        &mut self,
        input: &ParagraphInput,
        owners: &[NodeId],
        scale: f64,
        known: &mut Vec<(InlineRunStyle, FontPixels)>,
    ) -> FontPixels {
        let style = run_styles::owner_run_style(input, owners);
        if let Some((_, font)) = known.iter().find(|(other, _)| *other == style) {
            return *font;
        }
        let metrics = self.first_font_metrics(&style);
        let (ascent, underline_size) = metrics.map_or((0.0, 0.0), |metrics| {
            (metrics.ascent, metrics.underline_size)
        });
        let font = FontPixels {
            size: f64::from(style.font_size) * scale,
            ascent: (f64::from(ascent) * scale).round(),
            underline_size: f64::from(underline_size) * scale,
        };
        known.push((style, font));
        font
    }
}

/// 선의 조각이 획을 피해 끊긴 끝에서, 픽셀에 맞추기 전의 자리입니다.
fn cuts(piece: PixelRect, gaps: &[Gap], scale: f64) -> [Option<f32>; 2] {
    let nearest = |edge: f64, exact: fn(&Gap) -> f64| {
        let mut exact = gaps.iter().map(exact);
        let found = exact.find(|gap| (gap + 0.5).floor() == edge)?;
        Some((found / scale) as f32)
    };
    [
        nearest(piece.left, |gap| gap.right),
        nearest(piece.right, |gap| gap.left),
    ]
}

/// 밑줄을 그은 요소가 아래로 옮겨 간 거리입니다. Chrome은 줄에 자기 상자를 만들지 않는 요소의 자리를, 그 줄에서
/// 요소 안에 처음 놓인 글이나 상자에서 구합니다.
fn decorating_offset(
    input: &ParagraphInput,
    layout: &TextLayoutSnapshot,
    offsets: &BTreeMap<NodeId, [f32; 2]>,
    owner: NodeId,
    line: usize,
) -> f32 {
    if offsets.is_empty() {
        return 0.0;
    }
    let offset = |node: &NodeId| offsets.get(node).map_or(0.0, |offset| offset[1]);
    let boxed = &input.vertical_aligns.boxed;
    if boxed.contains(&owner) {
        return offset(&owner);
    }
    let has_box = |node: &&NodeId| {
        let mut boxes = layout.inline_boxes.iter();
        boxed.contains(*node) && boxes.any(|item| item.node == **node && item.line_index == line)
    };
    let has_text = |node: NodeId| {
        layout.text_fragments.iter().any(|item| {
            let run = &layout.runs[item.first_glyph.0];
            run.line_index == line && run.glyphs[item.first_glyph.1].sources[0].node == node
        })
    };
    for source in &layout.sources {
        let mut inside = source.inline_ancestors.iter();
        if !inside.any(|node| *node == owner) {
            continue;
        }
        if let Some(inner) = inside.find(has_box) {
            return offset(inner);
        }
        if has_text(source.node) {
            break;
        }
    }
    offset(&owner)
}

#[cfg(test)]
#[path = "decorations_tests.rs"]
mod tests;
