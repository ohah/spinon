use spinon_core::NodeId;
use spinon_layout::{LayoutError, LayoutIntrinsicSizeSnapshot};

use crate::StyleLayoutError;

pub(super) fn require_decoded_image(
    node: NodeId,
    intrinsic_sizes: Option<&LayoutIntrinsicSizeSnapshot>,
) -> Result<(), StyleLayoutError> {
    // 두 축을 CSS로 지정해도 아직 디코드하지 않은 이미지를 그릴 수 없습니다.
    let natural = intrinsic_sizes
        .and_then(|sizes| sizes.sizes().get(&node))
        .ok_or(LayoutError::MissingIntrinsicSize(node))?;
    if ![natural.width, natural.height]
        .iter()
        .all(|axis| axis.is_some_and(|v| v.is_finite() && v > 0.))
    {
        return Err(LayoutError::UnsupportedIntrinsicSizing {
            node,
            reason: "이미지의 크기 계산에는 디코드한 너비와 높이가 필요합니다",
        }
        .into());
    }
    Ok(())
}
