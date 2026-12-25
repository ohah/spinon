//! 스크롤해도 붙어 있는 상자가 벗어날 수 없는 범위와, 창에서 지켜야 하는 끝을 배치한 결과에서 구합니다.

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_layout::LayoutOutput;
use spinon_render::CssRect;
use spinon_style::{ComputedCssSpacingValue, ComputedElementStyle};
use spinon_style_to_layout::sticky_distances;

use crate::StyleRenderError;

/// 붙은 상자가 놓일 수 있는 자리를 정하는 값입니다. 끝은 왼쪽, 위, 오른쪽, 아래의 차례로 놓습니다.
pub(super) struct StickyPlace {
    pub(super) node: NodeId,
    /// 붙을 창
    pub(super) port: [f32; 4],
    /// 상자를 담은 블록의 테두리 안쪽
    pub(super) container: [f32; 4],
    /// 상자를 담은 블록의 안쪽 여백
    pub(super) padding: [f32; 4],
}

impl StickyPlace {
    /// 상자의 테두리와, 테두리가 벗어날 수 없는 범위입니다. 담은 블록의 내용 안에서 자신의 바깥 여백을 지킵니다.
    pub(super) fn frame_and_bounds(
        &self,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Result<[[f32; 4]; 2], StyleRenderError> {
        let node = self.node;
        let (Some(frame), Some(edges), Some(style)) = (
            layout.frames.get(&node),
            layout.used_box_edges.get(&node),
            styles.get(&node),
        ) else {
            return Err(StyleRenderError::MissingLayoutFrame(node));
        };
        let (used, own) = (edges.margin, &style.layout_spacing.margin);
        let sides = [
            (used.left, own.left),
            (used.top, own.top),
            (used.right, own.right),
            (used.bottom, own.bottom),
        ];
        // `auto`로 나눈 여백은 지키지 않아도 된다.
        let margin = sides.map(|(used, own)| match own {
            ComputedCssSpacingValue::Auto => 0.0,
            _ => used,
        });
        let frame = [
            frame.x,
            frame.y,
            frame.x + frame.width,
            frame.y + frame.height,
        ];
        let content = contracted(self.container, self.padding);
        Ok([frame, contracted(content, margin)])
    }

    /// 창에서 상자가 지켜야 하는 끝입니다. 정하지 않은 쪽에는 없습니다.
    pub(super) fn limits(
        &self,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    ) -> Result<[Option<f32>; 4], StyleRenderError> {
        let style = styles
            .get(&self.node)
            .ok_or(StyleRenderError::MissingComputedStyle(self.node))?;
        let size = [self.port[2] - self.port[0], self.port[3] - self.port[1]];
        let distances = sticky_distances(style, size)
            // 배치할 때 이미 확인한 값이다.
            .map_err(|_| StyleRenderError::UnsupportedComputedValue {
                node: self.node,
                property: "position",
                value: "sticky".to_owned(),
            })?;
        Ok([0, 1, 2, 3].map(|side| {
            let inward = if side < 2 { 1.0 } else { -1.0 };
            distances[side].map(|distance| self.port[side] + inward * distance)
        }))
    }
}

pub(super) fn edges_of(rect: CssRect) -> [f32; 4] {
    let (x, y) = (rect.x(), rect.y());
    [x, y, x + rect.width(), y + rect.height()]
}

/// 왼쪽, 위, 오른쪽, 아래의 안쪽 여백입니다.
pub(super) fn padding_of(
    node: NodeId,
    layout: &LayoutOutput,
) -> Result<[f32; 4], StyleRenderError> {
    let edges = layout.used_box_edges.get(&node);
    let padding = edges
        .ok_or(StyleRenderError::MissingLayoutFrame(node))?
        .padding;
    Ok([padding.left, padding.top, padding.right, padding.bottom])
}

/// 네 끝을 안쪽으로 옮긴 사각형입니다.
pub(super) fn contracted(edges: [f32; 4], by: [f32; 4]) -> [f32; 4] {
    [
        edges[0] + by[0],
        edges[1] + by[1],
        edges[2] - by[2],
        edges[3] - by[3],
    ]
}
