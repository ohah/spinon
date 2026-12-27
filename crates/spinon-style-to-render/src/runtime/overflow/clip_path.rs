//! 한 상자의 도형을 상자 자신과 자손이 물려받는 모든 잘림 범위에 더합니다.

use super::{
    Clip, Inherited, LayoutOutput, NodeId, RuntimeRoundedClip, StyleRenderError, list_index,
};
use spinon_render::{CssRect, RuntimeCornerRadii};
use spinon_style::ComputedClipPath;

pub(super) fn apply(
    clips: &mut Vec<RuntimeRoundedClip>,
    node: NodeId,
    layout: &LayoutOutput,
    path: &ComputedClipPath,
    outer: &mut Clip,
    inherited: &mut Inherited,
) -> Result<(), StyleRenderError> {
    let frame = layout
        .frames
        .get(&node)
        .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
    let shape = path
        .resolve_css_px([frame.width, frame.height])
        .ok_or_else(|| StyleRenderError::UnsupportedComputedValue {
            node,
            property: "clip-path",
            value: "표현할 수 없는 도형".into(),
        })?;
    let [x, y, w, h] = shape.bounds;
    let bounds = CssRect::new(frame.x + x, frame.y + y, w, h)
        .map_err(|_| StyleRenderError::InvalidFrame(node))?;
    let radii = RuntimeCornerRadii::new(shape.radii)?;
    let mut append = |parent| {
        let index = list_index(clips.len())?;
        let clip = RuntimeRoundedClip::new(bounds, radii, [0.; 4], parent)?;
        clips.push(clip.with_scroll_box(outer.mover));
        Ok::<_, StyleRenderError>(Some(index))
    };

    // 도형은 기준 상자를 바꾸지 않는다. 기준이 달라서 뛰어넘은 overflow를 되살리지 않도록
    // 부모 영역이 같을 때만 같은 번호를 물려준다.
    let parent = outer.rounded;
    outer.rounded = append(parent)?;
    for target in [&mut inherited.absolute, &mut inherited.fixed] {
        target.rounded = if target.rounded == parent {
            outer.rounded
        } else {
            append(target.rounded)?
        };
    }
    Ok(())
}
