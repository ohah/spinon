use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::LayoutOutput;
use spinon_render::{CssAxisClip, CssClip};
use spinon_style::{ComputedCssOverflow, ComputedElementStyle, ComputedStyleProfile};
use spinon_style_to_layout::{StyleLayoutOutput, overflow_applies_to_viewport};

/// 기본 HTML 화면에서 `overflow:hidden`이 그림과 입력을 자르는 범위입니다.
/// 이 화면은 `position`을 받지 않으므로 모든 자손이 부모의 범위를 물려받습니다.
#[derive(Clone, Debug, Default)]
pub struct RootHtmlOverflowClips {
    /// 상자 자신까지 포함해 내용을 자르는 범위
    contents: BTreeMap<NodeId, CssClip>,
    /// 조상이 상자의 배경, 테두리와 이미지를 자르는 범위
    boxes: BTreeMap<NodeId, CssClip>,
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
        let mut pending = vec![(root, CssClip::unconstrained())];
        while let Some((handle, outer)) = pending.pop() {
            let node = handle.id();
            let style = style_of(node)?;
            let display = style.properties.get("display").map(String::as_str);
            if display == Some("none") {
                continue;
            }
            let mut inner = outer;
            if matches!(display, Some("block" | "flex" | "grid")) {
                clips.boxes.insert(node, outer);
                let own = own_clip(node, style, layout)?;
                if !overflow_applies_to_viewport(document, root, root_style, node) {
                    inner = outer.intersect(own);
                }
            }
            clips.contents.insert(node, inner);
            pending.extend(
                document
                    .children(handle)
                    .into_iter()
                    .flatten()
                    .filter(|child| styles.contains_key(&child.id()))
                    .map(|child| (child, inner)),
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
