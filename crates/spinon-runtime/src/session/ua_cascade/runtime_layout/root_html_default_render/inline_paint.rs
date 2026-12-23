use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_layout::{InlineBoxFragment, TextRect};
use spinon_render::{CssRect, RuntimeBorder, RuntimePaint, RuntimeSrgbColor, RuntimeTextRect};

use super::{RuntimeLayoutFailure, layout_failure};

/// 인라인 요소의 배경과 테두리입니다.
pub(super) type InlinePaint = (RuntimePaint, RuntimeBorder);

/// 인라인 요소의 배경과 테두리를 글자 사이에 그릴 사각형으로 바꿉니다.
///
/// `first_glyphs`는 조각마다 그 위에 처음 그리는 글자의 번호입니다. 조각은 그리는 순서로 놓여 있고,
/// 겹친 요소는 바깥 요소부터 그립니다.
pub(super) fn text_rects(
    fragments: &[InlineBoxFragment],
    first_glyphs: &[usize],
    paints: &BTreeMap<NodeId, InlinePaint>,
    offset: [f32; 2],
) -> Result<Vec<RuntimeTextRect>, RuntimeLayoutFailure> {
    let mut rects = Vec::new();
    let mut before = 0;
    for (fragment, &first) in fragments.iter().zip(first_glyphs) {
        before = first.max(before);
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
            rects.push(RuntimeTextRect::new(rect, color, before));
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
