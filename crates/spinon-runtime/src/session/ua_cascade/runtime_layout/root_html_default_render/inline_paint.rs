use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use spinon_layout::{InlineBoxFragment, InlineRunStyle, TextRect};
use spinon_render::{
    CssRect, RuntimeBorder, RuntimeBorderSide, RuntimeCornerRadii, RuntimePaint, RuntimePixelRect,
    RuntimeSrgbColor, RuntimeTextRect, rounded_pixel_rects, snap_to_pixel,
};
use spinon_style::{ComputedCornerRadii, ComputedCssVerticalAlign as Align, ComputedElementStyle};

use super::{RuntimeLayoutFailure, layout_failure, property};

/// 인라인 요소의 배경과 테두리, 둥근 모서리입니다.
pub(super) struct InlinePaint {
    pub(super) background: RuntimePaint,
    pub(super) border: RuntimeBorder,
    pub(super) corner_radii: Option<ComputedCornerRadii>,
}

const MARGINS: [&str; 4] = ["margin-top", "margin-right", "margin-bottom", "margin-left"];
const PADDINGS: [&str; 4] = [
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
];

/// 줄에서 자신의 상자를 만드는 인라인 요소를 찾습니다.
///
/// Chrome은 배경이나 테두리, 아우트라인, 여백이 있는 요소와, 이미지나 `inline-block`을 바로 담은 요소, 바깥 여백이나
/// `vertical-align`이 있거나 글꼴의 크기가 다른 요소를 바로 담은 요소만 상자를 만듭니다. 나머지는 글자만
/// 줄에 놓습니다.
pub(super) fn boxed_inlines(
    snapshot: &HostDocumentSnapshot,
    handles: &BTreeMap<NodeId, HostNodeHandle>,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    fonts: &BTreeMap<NodeId, InlineRunStyle>,
    paints: &BTreeMap<NodeId, InlinePaint>,
) -> Result<BTreeSet<NodeId>, RuntimeLayoutFailure> {
    let mut boxed = BTreeSet::new();
    let has_edge = |style: &ComputedElementStyle, sides: [&'static str; 4]| {
        for side in sides {
            if !matches!(property(style, side)?, "0px" | "auto") {
                return Ok(true);
            }
        }
        Ok::<_, RuntimeLayoutFailure>(false)
    };
    for (node, style) in styles {
        let is_inline = !style.is_atomic_inline && fonts.contains_key(node);
        let has_margin = is_inline && has_edge(style, MARGINS)?;
        let paint = paints.get(node);
        let is_painted = paint.is_some_and(|paint| {
            paint.background.color().is_some() || paint.border != RuntimeBorder::none()
        });
        let is_outlined = is_inline && style.outline.is_some();
        if has_margin || is_painted || is_outlined || is_inline && has_edge(style, PADDINGS)? {
            boxed.insert(*node);
        }
        let Some(HostParent::Node(parent)) = snapshot.parent(handles[node]) else {
            continue;
        };
        let parent = parent.id();
        if styles
            .get(&parent)
            .is_some_and(|parent| parent.is_atomic_inline)
        {
            continue;
        }
        let Some(outer) = fonts.get(&parent) else {
            continue;
        };
        let other_font = fonts.get(node).is_some_and(|font| {
            (&font.font_family, font.font_size) != (&outer.font_family, outer.font_size)
        });
        let is_aligned = style
            .vertical_align
            .is_some_and(|align| align != Align::Baseline);
        if style.is_atomic_inline || has_margin || other_font || is_aligned {
            boxed.insert(parent);
        }
    }
    Ok(boxed)
}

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
    /// 이 사각형보다 먼저 그리는 글 사이의 상자의 개수
    pub(super) part: usize,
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
/// 조각은 그리는 순서로 놓여 있고, 겹친 요소는 바깥 요소부터 그립니다. 문단의 원점이 픽셀에 맞춰져
/// 있으므로 원점에서 잰 자리를 픽셀에 맞추면 화면에서도 맞습니다.
pub(super) fn box_rects(
    fragments: &[InlineBoxFragment],
    paints: &BTreeMap<NodeId, InlinePaint>,
    offset: [f32; 2],
    device_scale_factor: f32,
) -> Result<Vec<PlacedRect>, RuntimeLayoutFailure> {
    let scale = f64::from(device_scale_factor);
    let snap = |css: f32, offset: f32| snap_to_pixel((f64::from(css) + f64::from(offset)) * scale);
    let mut rects = Vec::new();
    let mut last_place = GlyphPlace::default();
    for fragment in fragments {
        last_place = fragment.first_glyph.max(last_place);
        let Some(paint) = paints.get(&fragment.node) else {
            continue;
        };
        let border = paint.border;
        let TextRect {
            x,
            y,
            width,
            height,
        } = fragment.rect;
        let outer = [
            snap(x, offset[0]),
            snap(y, offset[1]),
            snap(x + width, offset[0]),
            snap(y + height, offset[1]),
        ];
        // 줄이 바뀐 쪽에는 세로 테두리가 없다.
        let edge = |side, exists| {
            if exists {
                side
            } else {
                RuntimeBorderSide::none()
            }
        };
        let border = RuntimeBorder::new(
            border.top(),
            edge(border.right(), fragment.has_right_edge),
            border.bottom(),
            edge(border.left(), fragment.has_left_edge),
        );
        let background = paint.background.color();
        // 백분율은 줄마다 나뉜 조각의 크기에서 구하고, 끊긴 쪽의 모서리는 각지게 그린다.
        let radii = paint.corner_radii.as_ref();
        let radii = radii.and_then(|radii| radii.resolve_css_px([width, height]));
        let radii = radii
            .and_then(|radii| RuntimeCornerRadii::new(radii).ok())
            .unwrap_or_default()
            .with_edges(fragment.has_left_edge, fragment.has_right_edge);
        let boxes = if radii.is_zero() {
            let background = background.map(|color| RuntimePixelRect {
                edges: outer,
                color,
            });
            let border = border.pixel_rects(outer, [scale, scale]);
            background.into_iter().chain(border).collect()
        } else {
            rounded_pixel_rects(background, border, radii, outer, [scale, scale])
        };
        for RuntimePixelRect { edges, color } in boxes {
            let [left, top, right, bottom] = edges.map(|px| f64::from(px) / scale);
            if left >= right || top >= bottom {
                continue;
            }
            let rect = CssRect::new(
                left as f32,
                top as f32,
                (right - left) as f32,
                (bottom - top) as f32,
            )
            .map_err(|error| {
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
                part: fragment.placed_boxes_before,
            });
        }
    }
    Ok(rects)
}
