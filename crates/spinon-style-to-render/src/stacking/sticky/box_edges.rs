use spinon_layout::LayoutFrame;

use super::{
    ComputedCssSpacingValue, ComputedElementStyle, NodeId, StyleLayoutOutput, StyleRenderError,
    content_edge_inset, unsupported,
};

pub(super) fn validate(
    node: NodeId,
    style: &ComputedElementStyle,
    output: &StyleLayoutOutput,
    frame: LayoutFrame,
    content_width: f32,
) -> Result<(), StyleRenderError> {
    let used = output.layout.used_box_edges.get(&node).ok_or(
        StyleRenderError::MissingComputedProperty {
            node,
            property: "used padding and border edges",
        },
    )?;
    let p = style.layout_spacing.padding;
    let b = style.layout_border;
    let padding = used.padding;
    let border = used.border;
    // 세로 패딩도 부모 콘텐츠 너비를 기준으로 계산한다. 고정 거리는 스크롤 영역 기준이다.
    let side = |value, width: f32, used_padding: f32, used_width: f32| {
        let inset = content_edge_inset(node, "sticky box edges", used_width, used_padding)?;
        if used_width != width || (width > 0. && style.layout_border_paint.is_none()) {
            return Err(unsupported(node, "border", "inconsistent sticky border"));
        }
        let expected = match value {
            ComputedCssSpacingValue::LengthPx(px) => px,
            ComputedCssSpacingValue::Percentage(fraction) if fraction >= 0. => {
                fraction * content_width
            }
            _ => return Err(unsupported(node, "padding", "unsupported sticky padding")),
        };
        if !expected.is_finite() || expected < 0. || !matches_extent(used_padding, expected) {
            return Err(unsupported(node, "padding", "inconsistent sticky padding"));
        }
        Ok(inset)
    };
    let left = side(p.left, b.left, padding.left, border.left)?;
    let right = side(p.right, b.right, padding.right, border.right)?;
    let top = side(p.top, b.top, padding.top, border.top)?;
    let bottom = side(p.bottom, b.bottom, padding.bottom, border.bottom)?;
    for (sum, size) in [(left + right, frame.width), (top + bottom, frame.height)] {
        if !sum.is_finite() || !size.is_finite() || (sum > size && !matches_extent(sum, size)) {
            return Err(unsupported(
                node,
                "sticky box edges",
                "edges exceed border box",
            ));
        }
    }
    Ok(())
}

// 레이아웃에서 변의 합을 계산하는 순서에 따른 부동소수점 차이만 허용한다.
fn matches_extent(a: f32, b: f32) -> bool {
    (a - b).abs() <= 4. * f32::EPSILON * b.abs().max(1.)
}
