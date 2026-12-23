use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_layout::{InlineBoxFragment, TextRect};
use spinon_render::{CssRect, RuntimeBorder, RuntimePaint, RuntimeSrgbColor, RuntimeTextRect};

use super::{RuntimeLayoutFailure, layout_failure};

/// 인라인 요소의 배경과 테두리입니다.
pub(super) type InlinePaint = (RuntimePaint, RuntimeBorder);

/// 배치 결과에서 글자가 있는 `runs`의 번호와 그 안의 번호입니다.
pub(super) type GlyphPlace = (usize, usize);

/// 한 글자의 앞뒤에서 그리는 순서입니다.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Layer {
    InlineBox,
    LineBelowText,
    LineAboveText,
}

/// 글자 사이에 그리는 사각형입니다. `place`와 `layer`의 순서로 그립니다.
pub(super) struct PlacedRect {
    pub(super) place: GlyphPlace,
    pub(super) layer: Layer,
    pub(super) rect: CssRect,
    pub(super) color: RuntimeSrgbColor,
}

/// 사각형을 그리는 순서로 놓습니다. `places`는 화면에 그리는 글자의 자리입니다.
pub(super) fn in_paint_order(
    mut rects: Vec<PlacedRect>,
    places: &[GlyphPlace],
) -> Vec<RuntimeTextRect> {
    rects.sort_by_key(|item| (item.place, item.layer));
    rects
        .into_iter()
        .map(|item| {
            let is_above = item.layer == Layer::LineAboveText;
            let before = places
                .partition_point(|place| *place < item.place || is_above && *place == item.place);
            RuntimeTextRect::new(item.rect, item.color, before)
        })
        .collect()
}

/// 인라인 요소의 배경과 테두리를 글자 사이에 그릴 사각형으로 바꿉니다.
///
/// 조각은 그리는 순서로 놓여 있고, 겹친 요소는 바깥 요소부터 그립니다.
pub(super) fn box_rects(
    fragments: &[InlineBoxFragment],
    paints: &BTreeMap<NodeId, InlinePaint>,
    offset: [f32; 2],
) -> Result<Vec<PlacedRect>, RuntimeLayoutFailure> {
    let mut rects = Vec::new();
    let mut last_place = GlyphPlace::default();
    for fragment in fragments {
        last_place = fragment.first_glyph.max(last_place);
        let Some((background, border)) = paints.get(&fragment.node) else {
            continue;
        };
        let TextRect {
            x,
            y,
            width,
            height,
        } = fragment.rect;
        let (x, y) = (x + offset[0], y + offset[1]);
        let (top, bottom) = (border.top(), border.bottom());
        let inner = height - top.width_css_px() - bottom.width_css_px();
        let (left, right) = (border.left(), border.right());
        let sides = [
            (*background, [x, y, width, height]),
            (top.paint(), [x, y, width, top.width_css_px()]),
            (
                bottom.paint(),
                [
                    x,
                    y + height - bottom.width_css_px(),
                    width,
                    bottom.width_css_px(),
                ],
            ),
            (
                left.paint(),
                [x, y + top.width_css_px(), left.width_css_px(), inner],
            ),
            (
                right.paint(),
                [
                    x + width - right.width_css_px(),
                    y + top.width_css_px(),
                    right.width_css_px(),
                    inner,
                ],
            ),
        ];
        // 줄이 바뀐 쪽에는 세로 테두리가 없다.
        let drawn = [
            true,
            true,
            true,
            fragment.has_left_edge,
            fragment.has_right_edge,
        ];
        for ((paint, [x, y, width, height]), drawn) in sides.into_iter().zip(drawn) {
            let Some(color) = color(paint).filter(|_| drawn && width > 0. && height > 0.) else {
                continue;
            };
            let rect = CssRect::new(x, y, width, height).map_err(|error| {
                layout_failure(
                    "root_html_default_render_inline_box_invalid",
                    Some(fragment.node.get()),
                    Some(error.to_string()),
                )
            })?;
            rects.push(PlacedRect {
                place: last_place,
                layer: Layer::InlineBox,
                rect,
                color,
            });
        }
    }
    Ok(rects)
}

fn color(paint: RuntimePaint) -> Option<RuntimeSrgbColor> {
    match paint {
        RuntimePaint::None => None,
        RuntimePaint::Color(color) => Some(color),
        RuntimePaint::Opaque(color) => {
            let channel = |value: u8| f32::from(value) / 255.;
            RuntimeSrgbColor::new(
                channel(color.red()),
                channel(color.green()),
                channel(color.blue()),
                1.,
            )
            .ok()
        }
    }
}
