use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::LayoutOutput;
use spinon_render::{
    CssAxisClip, CssClip, CssRect, RuntimeRoundedClip, RuntimeScrollBox, RuntimeScrollBoxes,
};

use super::scroll_extent::ScrollExtents;
use spinon_style::{
    ComputedCssOverflow, ComputedCssOverscrollBehavior, ComputedCssPosition, ComputedElementStyle,
    ComputedStyleProfile,
};
use spinon_style_to_layout::{StyleLayoutOutput, overflow_applies_to_viewport};

/// 기본 HTML 화면에서 `visible`이 아닌 `overflow`가 그림과 입력을 자르는 범위입니다. 스크롤 상자의 내용은 자르는 범위를
/// 스크롤 상자에 따로 적습니다.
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
    /// 스크롤 상자. 바깥 상자가 안쪽 상자보다 앞에 있다.
    scrolls: Vec<ScrollBox>,
    /// 요소의 상자를 움직이는 스크롤 상자의 번호
    scrolled_boxes: BTreeMap<NodeId, u32>,
    /// 요소의 내용을 움직이는 스크롤 상자의 번호
    scrolled_contents: BTreeMap<NodeId, u32>,
}

/// 스크롤 상자와, 바깥 좌표에서 내용을 자르는 범위입니다.
#[derive(Clone, Copy, Debug)]
struct ScrollBox {
    node: NodeId,
    parent: Option<u32>,
    clip: CssClip,
    port: CssRect,
    is_scrollable: [bool; 2],
    is_contained: [bool; 2],
}

/// 요소가 물려주는 직사각형 범위와 둥근 영역, 스크롤 상자의 번호입니다. 범위에는 그 스크롤 상자의 안쪽에서 자른 것만
/// 넣습니다.
#[derive(Clone, Copy, Default)]
struct Clip {
    area: CssClip,
    rounded: Option<u32>,
    scroll: Option<u32>,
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
            if let Some(scroll) = outer.scroll {
                clips.scrolled_boxes.insert(node, scroll);
            }
            if matches!(display, Some("block" | "flex" | "grid")) {
                clips.boxes.insert(node, outer.area);
                // 화면에 적용되는 값은 문서를 스크롤하는 방법만 정하고 자기 내용을 자르지 않는다.
                if !overflow_applies_to_viewport(document, root, root_style, node) {
                    let own = own_clip(node, style, layout)?;
                    inner.area = outer.area.intersect(own);
                    let clip = rounded_clip(node, style, own, layout, outer.rounded)?;
                    if let Some(clip) = clip {
                        inner.rounded = Some(list_index(clips.rounded.len())?);
                        clips.rounded.push(clip.with_scroll_box(outer.scroll));
                    }
                    let is_scrollable = scrollable_axes(style);
                    if is_scrollable != [false; 2] {
                        let scroll = ScrollBox {
                            node,
                            parent: outer.scroll,
                            clip: inner.area,
                            port: padding_box(node, layout)?,
                            is_scrollable,
                            is_contained: contained_axes(style),
                        };
                        inner.scroll = Some(list_index(clips.scrolls.len())?);
                        inner.area = CssClip::unconstrained();
                        clips.scrolls.push(scroll);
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
            if let Some(scroll) = inner.scroll {
                clips.scrolled_contents.insert(node, scroll);
                // 이름 없는 글자 항목에는 스타일이 없다.
                let children = document.children(handle).into_iter().flatten();
                let texts = children.map(|child| child.id());
                for text in texts.filter(|text| !styles.contains_key(text)) {
                    clips.scrolled_boxes.insert(text, scroll);
                    clips.scrolled_contents.insert(text, scroll);
                }
            }
            let children = document.children(handle).into_iter().flatten();
            let children = children.filter(|child| styles.contains_key(&child.id()));
            let children: Vec<_> = children.map(|child| (child, inherited)).collect();
            // 문서 순서로 꺼내도록 거꾸로 쌓는다.
            pending.extend(children.into_iter().rev());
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

    /// 스크롤 상자와, 상자마다 함께 움직이는 요소를 꺼냅니다.
    pub(super) fn scroll_boxes(
        &self,
        extents: &ScrollExtents,
    ) -> Result<RuntimeScrollBoxes, StyleRenderError> {
        let boxes = self.scrolls.iter().map(|scroll| {
            let reach = extents.boxes.get(&scroll.node);
            let reach = reach.ok_or(StyleRenderError::MissingLayoutFrame(scroll.node))?;
            let ScrollBox {
                node,
                parent,
                clip,
                port,
                is_scrollable,
                is_contained,
            } = *scroll;
            let item = RuntimeScrollBox::new(node, parent, clip, port, *reach, is_scrollable);
            Ok::<_, StyleRenderError>(item?.with_containment(is_contained))
        });
        Ok(RuntimeScrollBoxes::new(
            boxes.collect::<Result<_, _>>()?,
            self.scrolled_boxes.clone(),
            self.scrolled_contents.clone(),
        )?)
    }

    pub(super) fn into_rounded(self) -> Vec<RuntimeRoundedClip> {
        self.rounded
    }
}

fn list_index(count: usize) -> Result<u32, StyleRenderError> {
    u32::try_from(count).map_err(|_| StyleRenderError::PaintOrderOverflow)
}

/// 사용자가 손가락으로 움직일 수 있는 축입니다.
fn scrollable_axes(style: &ComputedElementStyle) -> [bool; 2] {
    [style.layout_overflow_x, style.layout_overflow_y].map(|overflow| {
        matches!(
            overflow,
            Some(ComputedCssOverflow::Auto | ComputedCssOverflow::Scroll)
        )
    })
}

/// 끝까지 움직였을 때 바깥 상자를 움직이지 않는 축입니다.
fn contained_axes(style: &ComputedElementStyle) -> [bool; 2] {
    let behaviors = [
        style.input_overscroll_behavior_x,
        style.input_overscroll_behavior_y,
    ];
    behaviors.map(|behavior| {
        matches!(
            behavior,
            Some(ComputedCssOverscrollBehavior::Contain | ComputedCssOverscrollBehavior::None)
        )
    })
}

/// 테두리의 안쪽입니다.
fn padding_box(node: NodeId, layout: &LayoutOutput) -> Result<CssRect, StyleRenderError> {
    let (Some(frame), Some(edges)) = (layout.frames.get(&node), layout.used_box_edges.get(&node))
    else {
        return Err(StyleRenderError::MissingLayoutFrame(node));
    };
    let border = edges.border;
    let [width, height] = [
        frame.width - border.left - border.right,
        frame.height - border.top - border.bottom,
    ];
    let [x, y] = [frame.x + border.left, frame.y + border.top];
    CssRect::new(x, y, width.max(0.0), height.max(0.0))
        .map_err(|_| StyleRenderError::InvalidFrame(node))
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
        Some(
            ComputedCssOverflow::Hidden | ComputedCssOverflow::Scroll | ComputedCssOverflow::Auto,
        ) => Ok(true),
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
