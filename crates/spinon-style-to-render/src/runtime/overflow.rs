use std::collections::BTreeMap;

mod clip_path;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::LayoutOutput;
use spinon_render::{
    CssAxisClip, CssClip, CssRect, CssSize, RuntimeMover, RuntimeRoundedClip, RuntimeScrollBox,
    RuntimeScrollBoxes, RuntimeStickyBox, RuntimeTransformedBox,
};

use super::{
    scroll_extent::ScrollExtents,
    sticky::{StickyPlace, contracted, edges_of, padding_of},
};
use spinon_style::{
    ComputedCssOverflow, ComputedCssOverscrollBehavior, ComputedCssPosition, ComputedElementStyle,
    ComputedStyleProfile,
};
use spinon_style_to_layout::{StyleLayoutOutput, overflow_applies_to_viewport};

/// 기본 HTML 화면에서 `visible`이 아닌 `overflow`가 그림과 입력을 자르는 범위입니다. 스크롤 상자의 내용은 자르는 범위를
/// 스크롤 상자에 따로 적습니다.
/// 자손은 부모가 아니라 자신의 기준 상자에서 범위를 물려받습니다. 그래서 절대 위치 상자는 자신과 기준
/// 상자 사이에 있는 요소의 `overflow`에는 잘리지 않습니다. `clip-path`는 기준과 관계없이 자손도 자릅니다.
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
    /// 내용을 움직이는 상자. 바깥 상자가 안쪽 상자보다 앞에 있다.
    movers: Vec<Mover>,
    /// 요소의 상자를 움직이는 상자의 번호
    moved_boxes: BTreeMap<NodeId, u32>,
    /// 요소의 내용을 움직이는 상자의 번호
    moved_contents: BTreeMap<NodeId, u32>,
}

/// 내용을 움직이는 상자와, 바깥 좌표에서 내용을 자르는 범위입니다.
#[derive(Clone, Copy, Debug)]
struct Mover {
    node: NodeId,
    parent: Option<u32>,
    clip: CssClip,
    kind: MoverKind,
}

#[derive(Clone, Copy, Debug)]
enum MoverKind {
    /// 스크롤하거나 넘친 내용을 자르는 상자
    Scroll {
        port: CssRect,
        is_scrollable: [bool; 2],
        is_contained: [bool; 2],
        is_round: bool,
    },
    /// 창의 가장자리에 붙는 상자. `container`는 상자를 담은 블록이다.
    Sticky { container: NodeId },
    /// 옮기거나 키운 상자
    Transform,
}

/// 요소가 물려주는 직사각형 범위와 둥근 영역, 내용을 움직이는 상자의 번호입니다. 범위에는 그 상자의 안쪽에서 자른
/// 것만 넣습니다.
#[derive(Clone, Copy, Default)]
struct Clip {
    area: CssClip,
    rounded: Option<u32>,
    mover: Option<u32>,
}

/// 자손이 기준 상자에 따라 물려받는 범위입니다. 화면을 기준으로 하는 `fixed`는 잘리지 않습니다.
#[derive(Clone, Copy, Default)]
struct Inherited {
    in_flow: Clip,
    absolute: Clip,
    /// 변환한 조상이 있으면 `fixed`도 그 안에 놓인다.
    fixed: Clip,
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
        let has_sticky = styles
            .values()
            .any(|style| style.layout_position == ComputedCssPosition::Sticky);
        let mut clips = Self::default();
        // 요소와, 물려받는 범위, 요소를 담은 블록
        let mut pending = vec![(root, Inherited::default(), root.id())];
        while let Some((handle, inherited, container)) = pending.pop() {
            let node = handle.id();
            let style = style_of(node)?;
            let display = style.properties.get("display").map(String::as_str);
            if display == Some("none") {
                continue;
            }
            let mut outer = match style.layout_position {
                ComputedCssPosition::Fixed => inherited.fixed,
                ComputedCssPosition::Absolute => inherited.absolute,
                _ => inherited.in_flow,
            };
            if style.layout_position == ComputedCssPosition::Sticky {
                let kind = MoverKind::Sticky { container };
                outer = clips.moved_by(node, outer, kind)?;
            }
            if style.transform.is_some() {
                outer = clips.moved_by(node, outer, MoverKind::Transform)?;
            }
            let mut inherited = inherited;
            if let Some(path) = &style.clip_path {
                if handle == root {
                    return Err(StyleRenderError::UnsupportedComputedValue {
                        node,
                        property: "clip-path",
                        value: "문서 루트의 도형".into(),
                    });
                }
                clip_path::apply(
                    &mut clips.rounded,
                    node,
                    layout,
                    path,
                    &mut outer,
                    &mut inherited,
                )?;
            }
            let mut inner = outer;
            if let Some(clip) = outer.rounded {
                clips.rounded_boxes.insert(node, clip);
            }
            if let Some(scroll) = outer.mover {
                clips.moved_boxes.insert(node, scroll);
            }
            if matches!(display, Some("block" | "flex" | "grid")) {
                clips.boxes.insert(node, outer.area);
                // 화면에 적용되는 값은 문서를 스크롤하는 방법만 정하고 자기 내용을 자르지 않는다.
                if !overflow_applies_to_viewport(document, root, root_style, node) {
                    let own = own_clip(node, style, layout)?;
                    inner.area = outer.area.intersect(own);
                    let clip = rounded_clip(node, style, own, layout, outer.rounded)?;
                    let is_round = clip.is_some();
                    if let Some(clip) = clip {
                        inner.rounded = Some(list_index(clips.rounded.len())?);
                        clips.rounded.push(clip.with_scroll_box(outer.mover));
                    }
                    let (is_scrollable, is_contained) =
                        (scrollable_axes(style), contained_axes(style));
                    // 스크롤하지 않는 상자도 안에 있는 상자가 붙는 기준이 되고, 바깥이 움직이는 것을 막을 수 있다.
                    let is_listed =
                        has_sticky || is_scrollable != [false; 2] || is_contained != [false; 2];
                    if is_listed && is_scroll_container(style) {
                        let kind = MoverKind::Scroll {
                            port: padding_box(node, layout)?,
                            is_scrollable,
                            is_contained,
                            is_round,
                        };
                        inner = clips.moved_by(node, inner, kind)?;
                    }
                }
            }
            clips.contents.insert(node, inner.area);
            let inherited = Inherited {
                in_flow: inner,
                absolute: match style.layout_position {
                    ComputedCssPosition::Static if !style.holds_fixed(root.id()) => {
                        inherited.absolute
                    }
                    _ => inner,
                },
                fixed: if style.holds_fixed(root.id()) {
                    inner
                } else {
                    inherited.fixed
                },
            };
            if let Some(clip) = inner.rounded {
                clips.rounded_contents.insert(node, clip);
            }
            if let Some(scroll) = inner.mover {
                clips.moved_contents.insert(node, scroll);
                // 이름 없는 글자 항목에는 스타일이 없다.
                let children = document.children(handle).into_iter().flatten();
                let texts = children.map(|child| child.id());
                for text in texts.filter(|text| !styles.contains_key(text)) {
                    clips.moved_boxes.insert(text, scroll);
                    clips.moved_contents.insert(text, scroll);
                }
            }
            let children = document.children(handle).into_iter().flatten();
            let children = children.filter(|child| styles.contains_key(&child.id()));
            // 인라인 요소에 담긴 상자도 그 요소를 담은 블록에 담겨 있다.
            let container = if display == Some("inline") {
                container
            } else {
                node
            };
            let children = children.map(|child| (child, inherited, container));
            let children: Vec<_> = children.collect();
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

    /// `node`가 움직이는 내용이 물려받는 범위입니다. 지금까지 자른 범위는 함께 움직이지 않도록 상자에 적어 둡니다.
    fn moved_by(
        &mut self,
        node: NodeId,
        outer: Clip,
        kind: MoverKind,
    ) -> Result<Clip, StyleRenderError> {
        let index = list_index(self.movers.len())?;
        self.movers.push(Mover {
            node,
            parent: outer.mover,
            clip: outer.area,
            kind,
        });
        Ok(Clip {
            area: CssClip::unconstrained(),
            mover: Some(index),
            ..outer
        })
    }

    /// 내용을 움직이는 상자와, 상자마다 함께 움직이는 요소를 꺼냅니다.
    pub(super) fn scroll_boxes(
        &self,
        extents: &ScrollExtents,
        styles: &BTreeMap<NodeId, &ComputedElementStyle>,
        layout: &LayoutOutput,
        viewport: CssSize,
    ) -> Result<RuntimeScrollBoxes, StyleRenderError> {
        let reach_of = |node: NodeId| {
            let reach = extents.boxes.get(&node).copied();
            reach.ok_or(StyleRenderError::MissingLayoutFrame(node))
        };
        let movers = self.movers.iter().map(|mover| {
            let Mover {
                node,
                parent,
                clip,
                kind,
            } = *mover;
            match kind {
                MoverKind::Scroll {
                    port,
                    is_scrollable,
                    is_contained,
                    is_round,
                } => {
                    let reach = reach_of(node)?;
                    let item =
                        RuntimeScrollBox::new(node, parent, clip, port, reach, is_scrollable);
                    let item = item?.with_containment(is_contained);
                    Ok(RuntimeMover::Scroll(item.with_round_window(is_round)))
                }
                MoverKind::Sticky { container } => {
                    let place = StickyPlace {
                        node,
                        port: self.nearest_port(parent, layout, viewport)?,
                        container: match extents.boxes.get(&container) {
                            // 스크롤 상자가 바로 담으면 내용의 끝까지 갈 수 있다.
                            Some(reach) => *reach,
                            None => edges_of(padding_box(container, layout)?),
                        },
                        padding: padding_of(container, layout)?,
                    };
                    let [frame, bounds] = place.frame_and_bounds(styles, layout)?;
                    let limits = place.limits(styles)?;
                    let item = RuntimeStickyBox::new(parent, clip, frame, bounds, limits);
                    Ok::<_, StyleRenderError>(RuntimeMover::Sticky(item?))
                }
                MoverKind::Transform => {
                    let frame = layout.frames.get(&node);
                    let frame = frame.ok_or(StyleRenderError::MissingLayoutFrame(node))?;
                    let size = [frame.width, frame.height];
                    let style = styles.get(&node).and_then(|style| style.transform.as_ref());
                    let style = style.ok_or(StyleRenderError::MissingComputedStyle(node))?;
                    let transform = style.resolve_css_px(size);
                    let transform = transform.ok_or(StyleRenderError::InvalidFrame(node))?;
                    let item = RuntimeTransformedBox::new(
                        parent,
                        clip,
                        [frame.x, frame.y],
                        transform.matrix,
                        transform.shift,
                    )?;
                    let item = if style.is_promoted {
                        item.with_own_layer()
                    } else {
                        item
                    };
                    Ok(RuntimeMover::Transform(item))
                }
            }
        });
        Ok(RuntimeScrollBoxes::new(
            movers.collect::<Result<_, _>>()?,
            self.moved_boxes.clone(),
            self.moved_contents.clone(),
        )?)
    }

    /// `parent`부터 바깥으로 가면서 만나는 첫 스크롤 상자의, 안쪽 여백을 뺀 창입니다. 없으면 화면입니다.
    fn nearest_port(
        &self,
        parent: Option<u32>,
        layout: &LayoutOutput,
        viewport: CssSize,
    ) -> Result<[f32; 4], StyleRenderError> {
        let mut next = parent;
        while let Some(mover) = next.and_then(|index| self.movers.get(index as usize)) {
            if let MoverKind::Scroll { port, .. } = mover.kind {
                return Ok(contracted(edges_of(port), padding_of(mover.node, layout)?));
            }
            next = mover.parent;
        }
        Ok([0.0, 0.0, viewport.width(), viewport.height()])
    }

    pub(super) fn into_rounded(self) -> Vec<RuntimeRoundedClip> {
        self.rounded
    }
}

fn list_index(count: usize) -> Result<u32, StyleRenderError> {
    u32::try_from(count).map_err(|_| StyleRenderError::PaintOrderOverflow)
}

/// clip은 내용을 자르지만 sticky나 스크롤 연쇄의 기준을 만들지 않습니다.
pub(super) fn is_scroll_container(style: &ComputedElementStyle) -> bool {
    [style.layout_overflow_x, style.layout_overflow_y]
        .into_iter()
        .any(|axis| {
            matches!(
                axis,
                Some(
                    ComputedCssOverflow::Hidden
                        | ComputedCssOverflow::Scroll
                        | ComputedCssOverflow::Auto
                )
            )
        })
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
    // 한 축만 자를 때 다른 축을 둥근 사각형 안에 가두지 않습니다.
    if [style.layout_overflow_x, style.layout_overflow_y]
        .contains(&Some(ComputedCssOverflow::Visible))
    {
        return Ok(None);
    }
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
            ComputedCssOverflow::Hidden
            | ComputedCssOverflow::Scroll
            | ComputedCssOverflow::Auto
            | ComputedCssOverflow::Clip,
        ) => Ok(true),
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
