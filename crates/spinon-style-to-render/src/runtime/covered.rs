//! 불투명한 자식에 완전히 가려 칠하지 않는 배경입니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::{LayoutFrame, LayoutOutput};
use spinon_style::{
    ComputedBackgroundBox, ComputedBackgroundPaint, ComputedBackgroundRepeat, ComputedCssOverflow,
    ComputedCssPosition, ComputedElementStyle, ComputedGradient, ComputedStyleProfile,
};

type Styles<'a> = BTreeMap<NodeId, &'a ComputedElementStyle>;

/// 이보다 깊은 자손은 살피지 않습니다.
const DEPTH: usize = 4;

/// Chrome이 가려졌다고 보고 배경을 칠하지 않는 상자입니다.
///
/// 정수 픽셀에 놓인 상자에서는 결과가 같습니다. 변환해서 가장자리가 흐려지면 가린 배경이 비치지 않습니다.
pub(super) fn covered_backgrounds(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &Styles<'_>,
    layout: &LayoutOutput,
) -> BTreeSet<NodeId> {
    if !styles.values().any(|style| style.transform.is_some()) {
        return BTreeSet::new();
    }
    let cover = Cover {
        document,
        styles,
        layout,
    };
    let mut covered = BTreeSet::new();
    // 변환이 없는 상자는 기존 장면에서 배경색으로도 식별한다. 가장자리가 비칠 수 있는
    // 변환한 상자와 그 자손에만 배경 생략을 적용한다.
    let mut pending = vec![(root, false)];
    while let Some((handle, inherited)) = pending.pop() {
        let node = handle.id();
        let style = styles.get(&node);
        let transformed = inherited || style.is_some_and(|style| style.transform.is_some());
        if transformed
            && let Some(style) = style
            && has_plain_background(style)
            && let Some(area) = cover.painted_area(node, style)
            && cover.is_hidden(handle, area, DEPTH)
        {
            covered.insert(node);
        }
        pending.extend(
            document
                .children(handle)
                .into_iter()
                .flatten()
                .map(|child| (child, transformed)),
        );
    }
    covered
}

/// 그림자가 있거나 스크롤하는 상자의 배경은 언제나 칠합니다.
fn has_plain_background(style: &ComputedElementStyle) -> bool {
    let overflows = [style.layout_overflow_x, style.layout_overflow_y];
    let scrolls = overflows.into_iter().flatten().any(|overflow| {
        matches!(
            overflow,
            ComputedCssOverflow::Auto | ComputedCssOverflow::Scroll
        )
    });
    style.box_shadows.is_empty() && style.native_button.is_none() && !scrolls
}

struct Cover<'a> {
    document: &'a HostDocumentSnapshot,
    styles: &'a Styles<'a>,
    layout: &'a LayoutOutput,
}

impl Cover<'_> {
    /// 배경을 칠하는 가장 넓은 범위입니다. 불투명한 테두리에 가린 자리는 뺍니다.
    fn painted_area(&self, node: NodeId, style: &ComputedElementStyle) -> Option<LayoutFrame> {
        let backgrounds = &style.backgrounds;
        let clips = backgrounds.layers.iter().map(|layer| layer.clip);
        let widest = clips
            .chain([backgrounds.color_clip])
            .min_by_key(|clip| match clip {
                ComputedBackgroundBox::Border | ComputedBackgroundBox::Text => 0,
                ComputedBackgroundBox::Padding => 1,
                ComputedBackgroundBox::Content => 2,
            })?;
        let is_whole = matches!(
            widest,
            ComputedBackgroundBox::Border | ComputedBackgroundBox::Text
        );
        let profile = ComputedStyleProfile::RuntimeRootHtmlTextPaintV1;
        let border = super::border::for_box(profile, style).ok().flatten();
        let hides = border.is_none_or(|border| {
            let sides = [border.top(), border.right(), border.bottom(), border.left()];
            sides
                .into_iter()
                .all(|side| side.width_css_px() == 0.0 || side.hides_background())
        });
        self.area(
            node,
            match is_whole {
                true if hides => ComputedBackgroundBox::Padding,
                _ => widest,
            },
        )
    }

    /// 상자의 테두리나 안쪽 여백, 내용의 범위입니다.
    fn area(&self, node: NodeId, part: ComputedBackgroundBox) -> Option<LayoutFrame> {
        let frame = self.layout.frames.get(&node)?;
        let edges = self.layout.used_box_edges.get(&node);
        let edges = edges.copied().unwrap_or_default();
        let (border, padding) = (edges.border, edges.padding);
        let [top, right, bottom, left] = match part {
            ComputedBackgroundBox::Border | ComputedBackgroundBox::Text => [0.0; 4],
            ComputedBackgroundBox::Padding => {
                [border.top, border.right, border.bottom, border.left]
            }
            ComputedBackgroundBox::Content => [
                border.top + padding.top,
                border.right + padding.right,
                border.bottom + padding.bottom,
                border.left + padding.left,
            ],
        };
        Some(LayoutFrame {
            x: frame.x + left,
            y: frame.y + top,
            width: frame.width - left - right,
            height: frame.height - top - bottom,
        })
    }

    /// 자식이 `area`를 불투명하게 가리는지 확인합니다.
    fn is_hidden(&self, parent: HostNodeHandle, area: LayoutFrame, depth: usize) -> bool {
        if depth == 0 {
            return false;
        }
        for child in self.document.children(parent).into_iter().flatten() {
            let node = child.id();
            let (Some(style), Some(frame)) =
                (self.styles.get(&node), self.layout.frames.get(&node))
            else {
                continue;
            };
            if !is_candidate(style, *frame) {
                continue;
            }
            // 자식의 위나 왼쪽이 드러났으면 뒤에 있는 자식도 가리지 못한다고 본다.
            if frame.x > area.x + SLACK || frame.y > area.y + SLACK {
                return false;
            }
            if !holds(*frame, area) {
                continue;
            }
            let opaque = opaque_part(style).and_then(|part| self.area(node, part));
            if opaque.is_some_and(|opaque| holds(opaque, area))
                || self.is_hidden(child, area, depth - 1)
            {
                return true;
            }
        }
        false
    }
}

/// 배치 결과의 소수는 1/64px 단위이다.
const SLACK: f32 = 1.0 / 128.0;

/// `outer`가 `inner`를 모두 담는지 확인합니다.
fn holds(outer: LayoutFrame, inner: LayoutFrame) -> bool {
    outer.x <= inner.x + SLACK
        && outer.y <= inner.y + SLACK
        && outer.x + outer.width >= inner.x + inner.width - SLACK
        && outer.y + outer.height >= inner.y + inner.height - SLACK
}

/// 자르거나 변환하거나 반투명하거나 자리를 옮긴 자식은 살피지 않습니다.
fn is_candidate(style: &ComputedElementStyle, frame: LayoutFrame) -> bool {
    let is = |name: &str, value: &str| style.properties.get(name).is_some_and(|it| it == value);
    let is_visible = |overflow: Option<ComputedCssOverflow>| {
        overflow.is_none_or(|overflow| overflow == ComputedCssOverflow::Visible)
    };
    let is_opaque = style
        .stacking_opacity
        .is_none_or(|opacity| opacity.value() >= 1.0);
    frame.width > 0.0
        && frame.height > 0.0
        && !is("visibility", "hidden")
        && !is("visibility", "collapse")
        && !is("isolation", "isolate")
        && !(is("display", "inline") && !style.is_atomic_inline)
        && style.layout_position == ComputedCssPosition::Static
        && style.clip_path.is_none()
        && style.color_filters.is_empty()
        && style.transform.is_none()
        && is_opaque
        && is_visible(style.layout_overflow_x)
        && is_visible(style.layout_overflow_y)
}

/// 빈틈없이 불투명하게 칠하는 가장 넓은 범위입니다.
fn opaque_part(style: &ComputedElementStyle) -> Option<ComputedBackgroundBox> {
    if style.corner_radii.is_some() || style.native_button.is_some() {
        return None;
    }
    let backgrounds = &style.backgrounds;
    let is_solid = matches!(
        style.background_paint,
        Some(ComputedBackgroundPaint::Opaque(_))
    );
    let color = is_solid.then_some(backgrounds.color_clip);
    let images = backgrounds.layers.iter().filter(|layer| {
        layer.repeat == [ComputedBackgroundRepeat::Repeat; 2] && matches!(&layer.image, spinon_style::ComputedBackgroundImage::Gradient(gradient) if is_opaque_gradient(gradient))
    });
    let parts = images.map(|layer| layer.clip).chain(color);
    let parts = parts.filter(|part| *part != ComputedBackgroundBox::Text);
    parts.min_by_key(|part| match part {
        ComputedBackgroundBox::Border => 0,
        ComputedBackgroundBox::Padding => 1,
        _ => 2,
    })
}

fn is_opaque_gradient(gradient: &ComputedGradient) -> bool {
    let is_opaque =
        |color: &ComputedBackgroundPaint| matches!(color, ComputedBackgroundPaint::Opaque(_));
    gradient.stops.iter().all(|stop| {
        stop.color.as_ref().is_none_or(is_opaque)
            && stop.between.iter().all(|(_, color)| is_opaque(color))
    })
}
