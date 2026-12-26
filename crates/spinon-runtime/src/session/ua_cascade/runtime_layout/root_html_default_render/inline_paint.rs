use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use spinon_layout::{InlineBoxFragment, InlineBoxStyle, InlineRunStyle, TextRect};
use spinon_render::{
    CssRect, RuntimeBackgroundEdges, RuntimeBackgroundLayer, RuntimeBackgroundPaint,
    RuntimeBackgroundPlace, RuntimeBorder, RuntimeBorderSide, RuntimeCornerRadii,
    RuntimeMaskedRect, RuntimePaint, RuntimePixelRect, RuntimeRenderError, RuntimeSrgbColor,
    RuntimeTextBackground, RuntimeTextRect, rounded_pixel_rects, snap_edges,
};
use spinon_style::{ComputedCornerRadii, ComputedCssVerticalAlign as Align, ComputedElementStyle};

use super::{RuntimeLayoutFailure, layout_failure, property, text_map::TextMap};

/// 인라인 요소의 배경과 테두리, 둥근 모서리입니다.
pub(super) struct InlinePaint {
    pub(super) background: RuntimePaint,
    /// 배경에 놓은 그러데이션. 위에 있는 것부터 놓는다.
    pub(super) layers: Vec<RuntimeBackgroundLayer>,
    /// 글을 오른쪽에서 왼쪽으로 쓰는지 여부
    pub(super) is_rtl: bool,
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
            paint.background.color().is_some()
                || !paint.layers.is_empty()
                || paint.border != RuntimeBorder::none()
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

/// 글자 사이에 칠하는 것입니다. 자리는 문단의 원점에서 잽니다.
pub(super) enum Fill {
    Color(CssRect, RuntimeSrgbColor),
    Gradient(RuntimeBackgroundPaint),
}

/// 글자에 그은 선이 드러내는 배경의 주인과 픽셀을 덮은 비율입니다.
pub(super) type LineInk = (Vec<NodeId>, u8);

/// 글자 사이에 그리는 사각형입니다. `place`와 `layer`의 순서로 그립니다.
pub(super) struct PlacedRect {
    pub(super) place: GlyphPlace,
    pub(super) layer: Layer,
    pub(super) fill: Fill,
    /// 이 사각형보다 먼저 그리는 글 사이의 상자의 개수
    pub(super) part: usize,
    /// 글자에 그은 선이 아니면 비어 있습니다.
    pub(super) ink: LineInk,
    /// 글자에 그은 선의 왼쪽 끝과 오른쪽 끝이 획을 피해 끊겼으면, 픽셀에 맞추기 전의 끝(CSS px)
    pub(super) cuts: [Option<f32>; 2],
}

/// 사각형과 그것이 드러내는 배경의 주인, 그러데이션을 그리는 순서로 놓습니다. `places`는 화면에 그리는 글자의
/// 자리입니다.
pub(super) fn in_paint_order(
    mut rects: Vec<PlacedRect>,
    places: &[GlyphPlace],
) -> (
    Vec<RuntimeTextRect>,
    Vec<LineInk>,
    Vec<RuntimeTextBackground>,
) {
    rects.sort_by_key(|item| (item.place, item.layer));
    let (mut colors, mut inks, mut gradients) = (Vec::new(), Vec::new(), Vec::new());
    for item in rects {
        let is_above = item.layer == Layer::LineAboveText;
        let before_glyph =
            places.partition_point(|place| *place < item.place || is_above && *place == item.place);
        match item.fill {
            Fill::Color(rect, color) => {
                colors.push(RuntimeTextRect::new(rect, color, before_glyph));
                inks.push(item.ink);
            }
            Fill::Gradient(paint) => gradients.push(RuntimeTextBackground {
                paint,
                after_rects: colors.len(),
                before_glyph,
            }),
        }
    }
    (colors, inks, gradients)
}

/// 줄마다 나뉜 조각을 한 줄로 이어 붙였을 때, 조각마다 앞에 놓인 너비와 전체의 너비를 구합니다.
fn strips(fragments: &[InlineBoxFragment]) -> Vec<[f32; 2]> {
    let mut order: Vec<_> = (0..fragments.len()).collect();
    order.sort_by(|a, b| {
        let [a, b] = [*a, *b].map(|index| &fragments[index]);
        let lines = a.line_index.cmp(&b.line_index);
        lines.then(a.rect.x.total_cmp(&b.rect.x))
    });
    let mut widths = BTreeMap::new();
    let mut strips = vec![[0.0; 2]; fragments.len()];
    for index in order {
        let width = widths.entry(fragments[index].node).or_insert(0.0);
        strips[index][0] = *width;
        *width += fragments[index].rect.width;
    }
    for (strip, fragment) in strips.iter_mut().zip(fragments) {
        strip[1] = widths[&fragment.node];
    }
    strips
}

/// 인라인 요소의 배경과 테두리를 글자 사이에 그릴 것으로 바꿉니다.
///
/// 조각은 그리는 순서로 놓여 있고, 겹친 요소는 바깥 요소부터 그립니다. 문단의 원점이 픽셀에 맞춰져
/// 있으므로 원점에서 잰 자리를 픽셀에 맞추면 화면에서도 맞습니다.
pub(super) fn box_rects(
    fragments: &[InlineBoxFragment],
    paints: &BTreeMap<NodeId, InlinePaint>,
    styles: &BTreeMap<NodeId, InlineBoxStyle>,
    offset: [f32; 2],
    device_scale_factor: f32,
    map: Option<&TextMap>,
) -> Result<Vec<PlacedRect>, RuntimeLayoutFailure> {
    let mut rects = Vec::new();
    // 오른쪽에서 왼쪽으로 쓰는 줄의 끝에 남긴 공백은 맨 왼쪽에 놓이지만 글자들보다 나중에 그린다. 그 공백을 담은
    // 조각은 뒤에 있는 조각과 함께 앞으로 당긴다. 배경은 자기 글자보다 먼저 그리기만 하면 된다.
    let mut places: Vec<_> = fragments.iter().map(|item| item.first_glyph).collect();
    for index in (1..places.len()).rev() {
        places[index - 1] = places[index - 1].min(places[index]);
    }
    for ((fragment, strip), place) in fragments.iter().zip(strips(fragments)).zip(places) {
        let Some(paint) = paints.get(&fragment.node) else {
            continue;
        };
        let style = styles.get(&fragment.node);
        if map.is_some() && !paint.layers.is_empty() {
            return Err(layout_failure(
                "unsupported_root_html_default_render_style",
                Some(fragment.node.get()),
                Some("transform (글 사이의 그러데이션)".to_owned()),
            ));
        }
        let fills = fills(
            fragment,
            strip,
            paint,
            style,
            offset,
            device_scale_factor,
            map,
        );
        let fills = fills.map_err(|error| {
            layout_failure(
                "root_html_default_render_inline_box_invalid",
                Some(fragment.node.get()),
                Some(error.to_string()),
            )
        })?;
        rects.extend(fills.into_iter().map(|fill| PlacedRect {
            place,
            layer: Layer::InlineBox,
            fill,
            part: fragment.placed_boxes_before,
            ink: Default::default(),
            cuts: [None; 2],
        }));
    }
    Ok(rects)
}

/// 한 조각에 배경색과 그러데이션, 테두리를 차례로 칠합니다. `before`는 앞에 놓인 조각의 너비이고 `total`은
/// 모든 조각의 너비입니다.
fn fills(
    fragment: &InlineBoxFragment,
    [before, total]: [f32; 2],
    paint: &InlinePaint,
    style: Option<&InlineBoxStyle>,
    offset: [f32; 2],
    device_scale_factor: f32,
    map: Option<&TextMap>,
) -> Result<Vec<Fill>, RuntimeRenderError> {
    let TextRect {
        x,
        y,
        width,
        height,
    } = fragment.rect;
    let scales = [f64::from(device_scale_factor); 2];
    let css = |x, width| {
        let rect = CssRect::new(x + offset[0], y + offset[1], width, height);
        rect.map_err(|_| RuntimeRenderError::InvalidTextGeometry)
    };
    let outer = snap_edges([
        (f64::from(x) + f64::from(offset[0])) * scales[0],
        (f64::from(y) + f64::from(offset[1])) * scales[1],
        (f64::from(x + width) + f64::from(offset[0])) * scales[0],
        (f64::from(y + height) + f64::from(offset[1])) * scales[1],
    ]);
    // 줄이 바뀐 쪽에는 세로 테두리가 없다.
    let edge = |side, exists| {
        if exists {
            side
        } else {
            RuntimeBorderSide::none()
        }
    };
    let border = RuntimeBorder::new(
        paint.border.top(),
        edge(paint.border.right(), fragment.has_right_edge),
        paint.border.bottom(),
        edge(paint.border.left(), fragment.has_left_edge),
    );
    // 백분율은 줄마다 나뉜 조각의 크기에서 구하고, 끊긴 쪽의 모서리는 각지게 그린다.
    let radii_in = |size| {
        let radii = paint.corner_radii.as_ref()?.resolve_css_px(size)?;
        let radii = RuntimeCornerRadii::new(radii).ok()?;
        Some(radii.with_edges(fragment.has_left_edge, fragment.has_right_edge))
    };
    let radii = radii_in([width, height]).unwrap_or_default();
    // 그림은 모든 줄을 이어 붙인 상자에 놓고 조각마다 자기 자리만 칠한다.
    let ahead = match paint.is_rtl {
        true => total - before - width,
        false => before,
    };
    let color = paint.background.color();
    if let Some(map) = map {
        let pieces = map.box_pieces(color, border, radii, outer).into_iter();
        return Ok(pieces
            .map(|(area, color)| Fill::Color(area, color))
            .collect());
    }
    let layers = with_edges(&paint.layers, style);
    let place = RuntimeBackgroundPlace {
        layers: &layers,
        color,
        frame: css(x - ahead, total)?,
        part: css(x, width)?,
        border,
        radii,
        frame_radii: radii_in([total, height]).unwrap_or_default(),
        owner: fragment.node,
        is_inline: true,
    };
    let mut gradients = place.paints(scales);
    let mut fills = Vec::new();
    if let Some(color) = color {
        let flat = RuntimeMaskedRect {
            edges: outer,
            coverage: 1.0,
        };
        // 둥근 상자에서는 맨 아래에 배경색이 놓여 있다.
        let rects = match radii.is_zero() || gradients.is_empty() {
            true => vec![flat],
            false => gradients.remove(0).rects,
        };
        for RuntimeMaskedRect { edges, coverage } in rects {
            let [red, green, blue] = [color.red(), color.green(), color.blue()];
            let color = RuntimeSrgbColor::new(red, green, blue, color.alpha() * coverage)?;
            add_color(&mut fills, RuntimePixelRect { edges, color }, scales[0])?;
        }
    }
    fills.extend(gradients.into_iter().map(Fill::Gradient));
    let borders = match radii.is_zero() {
        true => border.pixel_rects(outer, scales),
        false => rounded_pixel_rects(None, border, radii, outer, scales),
    };
    for rect in borders {
        add_color(&mut fills, rect, scales[0])?;
    }
    Ok(fills)
}

fn add_color(
    fills: &mut Vec<Fill>,
    rect: RuntimePixelRect,
    scale: f64,
) -> Result<(), RuntimeRenderError> {
    let [left, top, right, bottom] = rect.edges.map(|px| f64::from(px) / scale);
    if left < right && top < bottom {
        let [width, height] = [(right - left) as f32, (bottom - top) as f32];
        let css = CssRect::new(left as f32, top as f32, width, height)
            .map_err(|_| RuntimeRenderError::InvalidTextGeometry)?;
        fills.push(Fill::Color(css, rect.color));
    }
    Ok(())
}

/// 배경의 층에 인라인 요소의 테두리와 안쪽 여백을 적습니다.
fn with_edges(
    layers: &[RuntimeBackgroundLayer],
    style: Option<&InlineBoxStyle>,
) -> Vec<RuntimeBackgroundLayer> {
    let edges = style.map_or_else(Default::default, |style| {
        let sides =
            |edges: spinon_layout::InlineEdges| [edges.top, edges.right, edges.bottom, edges.left];
        RuntimeBackgroundEdges {
            border: sides(style.border),
            padding: sides(style.padding),
        }
    });
    let layers = layers.iter().cloned();
    layers
        .map(|layer| RuntimeBackgroundLayer { edges, ..layer })
        .collect()
}
