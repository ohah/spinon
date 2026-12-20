use spinon_core::NodeId;
use spinon_layout::{LayoutFrame, LayoutOutput, LayoutUsedBoxEdges};
use spinon_style::{ComputedCssPosition, ComputedCssSpacingValue, ComputedElementStyle};

use super::{StyleRenderError, validate_frame};

pub(super) struct BlockFlow {
    owner: NodeId,
    frame: LayoutFrame,
    edges: LayoutUsedBoxEdges,
}

fn is_block(style: &ComputedElementStyle) -> bool {
    matches!(
        style.properties.get("display").map(String::as_str),
        Some("block" | "flow-root")
    )
}

impl BlockFlow {
    pub(super) fn new(
        owner: NodeId,
        style: &ComputedElementStyle,
        frame: LayoutFrame,
        edges: LayoutUsedBoxEdges,
    ) -> Option<Self> {
        is_block(style).then_some(Self {
            owner,
            frame,
            edges,
        })
    }

    /// 직접 자식의 정상 위치에서만 끝 패딩을 셉니다.
    /// 상대 이동과 손자가 만드는 추가 넘침은 실제 프레임으로 따로 계산합니다.
    pub(super) fn content_end(
        &self,
        child: NodeId,
        style: &ComputedElementStyle,
        layout: &LayoutOutput,
    ) -> Result<(Option<f32>, Option<f32>), StyleRenderError> {
        if !is_block(style)
            || !matches!(
                style.layout_position,
                ComputedCssPosition::Static
                    | ComputedCssPosition::Relative
                    | ComputedCssPosition::Sticky
            )
        {
            return Ok((None, None));
        }
        let flow = |id| {
            let frame = layout
                .flow_frames
                .get(&id)
                .copied()
                .ok_or(StyleRenderError::MissingLayoutFrame(id))?;
            validate_frame(id, frame)?;
            Ok::<_, StyleRenderError>(frame)
        };
        let parent = flow(self.owner)?;
        let normal = flow(child)?;
        let margin = style.layout_spacing.margin;
        let end = |offset: f32, start: f32, size: f32, margin, padding: f32| {
            let ComputedCssSpacingValue::LengthPx(margin) = margin else {
                return Ok(None);
            };
            if margin < 0. {
                return Ok(None);
            }
            let edge = offset + start + size + margin + padding;
            if !edge.is_finite() || padding < 0. {
                return Err(StyleRenderError::InvalidFrame(child));
            }
            Ok(Some(edge))
        };
        Ok((
            end(
                self.frame.x - parent.x,
                normal.x,
                normal.width,
                margin.right,
                self.edges.padding.right,
            )?,
            end(
                self.frame.y - parent.y,
                normal.y,
                normal.height,
                margin.bottom,
                self.edges.padding.bottom,
            )?,
        ))
    }
}
