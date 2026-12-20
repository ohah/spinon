use super::{
    BTreeMap, GridContainerInput, LayoutDimension, LayoutStyle, NodeId, RuntimeGridNodes,
    StyleLayoutError,
};
use spinon_layout::{LayoutError, LayoutIntrinsicSizeSnapshot};

/// Flex 안의 Grid에 들어가는 정적 이미지에만 기존 대체 요소의 크기 계산을 허용합니다.
pub(super) fn validate(
    nodes: &RuntimeGridNodes,
    styles: &BTreeMap<NodeId, LayoutStyle>,
    grids: &BTreeMap<NodeId, GridContainerInput>,
    intrinsic_sizes: Option<&LayoutIntrinsicSizeSnapshot>,
) -> Result<(), StyleLayoutError> {
    // 같은 Grid의 셀 수만큼 트랙 목록을 다시 순회하지 않습니다.
    let mut checked = BTreeMap::new();
    for &node in &nodes.html_image_grid_items {
        let supported = nodes.grid_item_owners.get(&node).is_some_and(|owner| {
            *checked.entry(*owner).or_insert_with(|| {
                let (Some(grid), Some(style)) = (grids.get(owner), styles.get(owner)) else {
                    return false;
                };
                nodes.flex_baseline_grids.contains(owner) && grid.supports_flex_baselines(*style)
            })
        });
        if !supported {
            return Err(StyleLayoutError::UnsupportedComputedValue {
                node,
                property: "grid-item",
                value: "Grid 이미지는 Flex 안에서 행과 열이 고정 길이, 비율 또는 지원하는 내용 기반 크기일 때만 허용합니다".to_owned(),
            });
        }
        let style = styles.get(&node).ok_or(LayoutError::MissingStyle(node))?;
        for (property, size) in [("width", style.width), ("height", style.height)] {
            if !matches!(
                size,
                LayoutDimension::Auto
                    | LayoutDimension::Fixed(_)
                    | LayoutDimension::Percent(_)
                    | LayoutDimension::Calc(_)
            ) {
                return Err(StyleLayoutError::UnsupportedComputedValue {
                    node,
                    property,
                    value: "Grid 이미지의 축 크기는 auto, 고정 길이, 백분율 또는 길이·백분율 계산식이어야 합니다"
                        .to_owned(),
                });
            }
        }
        require_decoded_image(node, intrinsic_sizes)?;
    }
    Ok(())
}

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
