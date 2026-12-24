use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::LayoutOutput;
use spinon_render::{CssAxisClip, CssClip, CssRect, RuntimeRoundedClip};
use spinon_style::{
    ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle, ComputedStyleProfile,
};
use spinon_style_to_layout::{StyleLayoutOutput, overflow_applies_to_viewport};

/// 기본 HTML 화면에서 `overflow:hidden`이 그림과 입력을 자르는 범위입니다.
/// 자손은 부모가 아니라 자신의 기준 상자에서 범위를 물려받습니다. 그래서 절대 위치 상자는 자신과 기준
/// 상자 사이에 있는 요소에 잘리지 않습니다.
#[derive(Clone, Debug, Default)]
pub struct RootHtmlOverflowClips {
    /// 상자 자신까지 포함해 내용을 자르는 범위
    contents: BTreeMap<NodeId, CssClip>,
    /// 조상이 상자의 배경, 테두리와 이미지를 자르는 범위
    boxes: BTreeMap<NodeId, CssClip>,
    /// 모서리가 둥근 영역. 바깥 영역이 안쪽 영역보다 앞에 있다.
    rounded: Vec<RuntimeRoundedClip>,
    /// 상자 자신까지 포함해 내용을 자르는 둥근 영역의 번호
    rounded_contents: BTreeMap<NodeId, u32>,
    /// 조상이 상자를 자르는 둥근 영역의 번호
    rounded_boxes: BTreeMap<NodeId, u32>,
}

/// 요소가 물려주는 직사각형 범위와 둥근 영역의 번호입니다.
#[derive(Clone, Copy, Default)]
struct Clip {
    area: CssClip,
    rounded: Option<u32>,
}

/// 자손이 기준 상자에 따라 물려받는 범위입니다. 화면을 기준으로 하는 `fixed`는 잘리지 않습니다.
#[derive(Clone, Copy, Default)]
struct Inherited {
    in_flow: Clip,
    absolute: Clip,
}

impl RootHtmlOverflowClips {
    pub fn new(
        document: &HostDocumentSnapshot,
        root: HostNodeHandle,
        output: &StyleLayoutOutput,
    ) -> Result<Self, StyleRenderError> {
        if output.computed_styles.profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
            return Err(StyleRenderError::UnsupportedRuntimeProfile);
        }
        let styles = crate::adapter::indexed_styles(&output.computed_styles)?;
        Self::from_styles(document, root, &styles, &output.layout)
    }

    pub(super) fn from_styles(
        document: &HostDocumentSnapshot,
        root: HostNodeHandle,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> Result<Self, StyleRenderError> {
        let style_of = |node: NodeId| {
            styles
                .get(&node)
                .copied()
                .ok_or(StyleRenderError::MissingComputedStyle(node))
        };
        let root_style = style_of(root.id())?;
        let mut clips = Self::default();
        let mut pending = vec![(root, Inherited::default())];
        while let Some((handle, inherited)) = pending.pop() {
            let node = handle.id();
            let style = style_of(node)?;
            let display = style.properties.get("display").map(String::as_str);
            if display == Some("none") {
                continue;
            }
            let outer = match style.layout_position {
                ComputedCssPosition::Fixed => Clip::default(),
                ComputedCssPosition::Absolute => inherited.absolute,
                _ => inherited.in_flow,
            };
            let mut inner = outer;
            if let Some(clip) = outer.rounded {
                clips.rounded_boxes.insert(node, clip);
            }
            if matches!(display, Some("block" | "flex" | "grid")) {
                clips.boxes.insert(node, outer.area);
                // 화면에 적용되는 값은 문서를 스크롤하는 방법만 정하고 자기 내용을 자르지 않는다.
                if !overflow_applies_to_viewport(document, root, root_style, node) {
                    let own = own_clip(node, style, layout)?;
                    inner.area = outer.area.intersect(own);
                    let clip = rounded_clip(node, style, own, layout, outer.rounded)?;
                    if let Some(clip) = clip {
                        let index = u32::try_from(clips.rounded.len());
                        inner.rounded =
                            Some(index.map_err(|_| StyleRenderError::PaintOrderOverflow)?);
                        clips.rounded.push(clip);
                    }
                }
            }
            clips.contents.insert(node, inner.area);
            let inherited = Inherited {
                in_flow: inner,
                absolute: match style.layout_position {
                    ComputedCssPosition::Static => inherited.absolute,
                    _ => inner,
                },
            };
            if let Some(clip) = inner.rounded {
                clips.rounded_contents.insert(node, clip);
            }
            pending.extend(
                document
                    .children(handle)
                    .into_iter()
                    .flatten()
                    .filter(|child| styles.contains_key(&child.id()))
                    .map(|child| (child, inherited)),
            );
        }
        Ok(clips)
    }

    pub(super) fn boxes(&self, node: NodeId) -> CssClip {
        self.boxes.get(&node).copied().unwrap_or_default()
    }

    /// 요소가 직접 가진 글자를 자르는 범위입니다. 익명 텍스트 항목은 소유 요소의 범위를 씁니다.
    pub fn contents(&self, owner: NodeId) -> CssClip {
        self.contents.get(&owner).copied().unwrap_or_default()
    }

    pub(super) fn rounded_boxes(&self, node: NodeId) -> Option<u32> {
        self.rounded_boxes.get(&node).copied()
    }

    /// 요소가 직접 가진 글자를 둥글게 자르는 영역의 번호입니다.
    pub fn rounded_contents(&self, owner: NodeId) -> Option<u32> {
        self.rounded_contents.get(&owner).copied()
    }

    pub(super) fn into_rounded(self) -> Vec<RuntimeRoundedClip> {
        self.rounded
    }
}

/// 둥근 상자가 내용을 자르는 영역입니다. 모서리가 각지면 없습니다.
fn rounded_clip(
    node: NodeId,
    style: &ComputedElementStyle,
    own: CssClip,
    layout: &LayoutOutput,
    parent: Option<u32>,
) -> Result<Option<RuntimeRoundedClip>, StyleRenderError> {
    if own == CssClip::unconstrained() {
        return Ok(None);
    }
    let (Some(frame), Some(edges)) = (layout.frames.get(&node), layout.used_box_edges.get(&node))
    else {
        return Err(StyleRenderError::MissingLayoutFrame(node));
    };
    let frame = CssRect::new(frame.x, frame.y, frame.width, frame.height)
        .map_err(|_| StyleRenderError::InvalidFrame(node))?;
    let radii = super::border::corner_radii(style, frame)?;
    if radii.is_zero() {
        return Ok(None);
    }
    let border = edges.border;
    let insets = [border.top, border.right, border.bottom, border.left];
    Ok(Some(RuntimeRoundedClip::new(frame, radii, insets, parent)?))
}

/// 요소의 `overflow`가 정한 안쪽 여백 상자입니다. `visible`인 축은 제한하지 않습니다.
fn own_clip(
    node: NodeId,
    style: &ComputedElementStyle,
    layout: &LayoutOutput,
) -> Result<CssClip, StyleRenderError> {
    let hidden = |value: Option<ComputedCssOverflow>, property| match value {
        Some(ComputedCssOverflow::Visible) => Ok(false),
        Some(ComputedCssOverflow::Hidden) => Ok(true),
        Some(value) => Err(StyleRenderError::UnsupportedComputedValue {
            node,
            property,
            value: format!("{value:?}"),
        }),
        None => Err(StyleRenderError::MissingComputedProperty { node, property }),
    };
    let x = hidden(style.layout_overflow_x, "overflow-x")?;
    let y = hidden(style.layout_overflow_y, "overflow-y")?;
    let mut clip = CssClip::unconstrained();
    if !x && !y {
        return Ok(clip);
    }
    let (Some(frame), Some(edges)) = (layout.frames.get(&node), layout.used_box_edges.get(&node))
    else {
        return Err(StyleRenderError::MissingLayoutFrame(node));
    };
    let border = edges.border;
    let axis = |min: f32, max: f32| CssAxisClip::new(min, max.max(min));
    if x {
        clip = clip.with_x(axis(
            frame.x + border.left,
            frame.x + frame.width - border.right,
        )?);
    }
    if y {
        clip = clip.with_y(axis(
            frame.y + border.top,
            frame.y + frame.height - border.bottom,
        )?);
    }
    Ok(clip)
}
