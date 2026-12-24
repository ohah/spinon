use std::collections::{BTreeMap, BTreeSet};

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::{LayoutOutput, LayoutTextSnapshot};
use spinon_render::RuntimePage;
use spinon_style::{ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle};
use spinon_style_to_layout::overflow_applies_to_viewport;

/// 왼쪽, 위, 오른쪽, 아래 끝입니다. 단위는 CSS px입니다.
type Area = [f32; 4];

/// 문서에 놓인 요소와 이름 없는 글자의 차례입니다. 앞에 있는 요소가 뒤에 있는 요소를 담습니다.
struct Item {
    node: NodeId,
    /// 넘친 부분을 넘겨받는 상자의 번호. 절대 위치 상자는 자신의 기준 상자에 넘긴다.
    container: Option<usize>,
    area: Option<Area>,
    clips: bool,
}

/// 문서를 끝까지 스크롤했을 때 보이는 범위와, 스크롤해도 움직이지 않는 상자를 구합니다.
///
/// Chrome처럼 상자마다 자신과 자손을 합친 사각형을 만들어 기준 상자로 넘깁니다. 넘친 부분을 자르는 상자는
/// 자신만 넘기고, 너비나 높이가 없는 사각형은 넘기지 않습니다. 그림자와 아우트라인, 화면에 붙은 `fixed` 상자는
/// 세지 않습니다. 왼쪽과 위로 넘친 부분은 스크롤해도 볼 수 없습니다.
pub(super) fn page_extent(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    layout: &LayoutOutput,
) -> Result<RuntimePage, StyleRenderError> {
    let root_style = *styles
        .get(&root.id())
        .ok_or(StyleRenderError::MissingComputedStyle(root.id()))?;
    let mut fixed = BTreeSet::new();
    let mut items: Vec<Item> = Vec::new();
    // 흐름을 따라 놓인 자식과 절대 위치 자식의 기준 상자, 화면에 붙었는지 여부
    let mut pending = vec![(root, None, None, false)];
    while let Some((handle, in_flow, absolute, is_fixed)) = pending.pop() {
        let node = handle.id();
        let style = styles.get(&node).copied();
        let position = style.map(|style| style.layout_position);
        let is_fixed = is_fixed || position == Some(ComputedCssPosition::Fixed);
        let mut inherited = (in_flow, absolute);
        if is_fixed {
            fixed.insert(node);
        } else if let Some(frame) = layout.frames.get(&node)
            && style.is_none_or(|style| {
                style.properties.get("display").map(String::as_str) != Some("none")
            })
        {
            let area = [
                frame.x,
                frame.y,
                frame.x + frame.width,
                frame.y + frame.height,
            ];
            let clips = style.is_some_and(|style| {
                [style.layout_overflow_x, style.layout_overflow_y]
                    .contains(&Some(ComputedCssOverflow::Hidden))
                    && !overflow_applies_to_viewport(document, root, root_style, node)
            });
            let container = match position {
                Some(ComputedCssPosition::Absolute) => absolute,
                _ => in_flow,
            };
            let area = match style {
                Some(_) if clips => area,
                Some(_) => with_texts(node, area, layout)?,
                None => with_text(layout.text_layouts.get(&node), [frame.x, frame.y], area),
            };
            let index = items.len();
            items.push(Item {
                node,
                container,
                area: Some(area),
                clips,
            });
            inherited.0 = Some(index);
            if position != Some(ComputedCssPosition::Static) {
                inherited.1 = Some(index);
            }
        }
        let children = document.children(handle).into_iter().flatten();
        pending.extend(children.map(|child| (child, inherited.0, inherited.1, is_fixed)));
    }
    // `html`은 다른 상자와 달리 너비나 높이가 없어도 센다.
    let frame = layout.frames.get(&root.id());
    let frame = frame.ok_or(StyleRenderError::MissingLayoutFrame(root.id()))?;
    let mut extent = [frame.x + frame.width, frame.y + frame.height];
    for index in (0..items.len()).rev() {
        let Some(area) = items[index].area.take() else {
            continue;
        };
        if area[0] >= area[2] || area[1] >= area[3] {
            continue;
        }
        let container = items[index].container;
        match container.filter(|_| items[index].node != root.id()) {
            Some(container) if items[container].clips => {}
            Some(container) => {
                if let Some(outer) = &mut items[container].area {
                    *outer = joined(*outer, area);
                }
            }
            // 기준 상자가 없으면 문서 전체에서 놓였다. 화면의 왼쪽이나 위로 완전히 나간 상자는 스크롤해도
            // 볼 수 없으므로 다른 축에서도 세지 않는다.
            None if area[2] <= 0.0 || area[3] <= 0.0 => {}
            None => extent = [extent[0].max(area[2]), extent[1].max(area[3])],
        }
    }
    let axes = scrollable_axes(document, root, root_style, styles);
    Ok(RuntimePage::new(extent, axes, fixed)?)
}

/// 너비나 높이가 없는 사각형도 합칩니다.
fn joined(a: Area, b: Area) -> Area {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// 요소의 상자에 직접 놓인 글을 합칩니다.
fn with_texts(node: NodeId, area: Area, layout: &LayoutOutput) -> Result<Area, StyleRenderError> {
    let [x, y, ..] = area;
    let mut area = area;
    if let Some(text) = layout.text_layouts.get(&node) {
        let edges = layout.used_box_edges.get(&node);
        let edges = edges.ok_or(StyleRenderError::MissingLayoutFrame(node))?;
        let origin = [
            x + edges.border.left + edges.padding.left,
            y + edges.border.top + edges.padding.top,
        ];
        area = with_text(Some(text), origin, area);
    }
    for segment in layout.text_flow_layouts.get(&node).into_iter().flatten() {
        let origin = [x + segment.frame.x, y + segment.frame.y];
        area = with_text(Some(&segment.snapshot), origin, area);
    }
    Ok(area)
}

/// 문단의 줄과 인라인 요소를 합칩니다. 줄은 바깥 여백까지 넣은 내용의 너비만큼 차지합니다.
fn with_text(text: Option<&LayoutTextSnapshot>, [x, y]: [f32; 2], area: Area) -> Area {
    let Some(layout) = text.map(|text| &text.layout) else {
        return area;
    };
    let lines = layout.lines.iter().map(|line| {
        let right = line.visible_x + line.visible_width;
        let bottom = line.line_top + line.line_height;
        [line.visible_x, line.line_top, right, bottom]
    });
    let boxes = layout.inline_boxes.iter().map(|item| {
        let rect = item.rect;
        [rect.x, rect.y, rect.x + rect.width, rect.y + rect.height]
    });
    let visible = lines.chain(boxes);
    let visible = visible.filter(|area| area[0] < area[2] && area[1] < area[3]);
    visible.fold(area, |area, [left, top, right, bottom]| {
        joined(area, [x + left, y + top, x + right, y + bottom])
    })
}

/// 손가락으로 움직일 수 있는 축입니다. 화면에 적용되는 `overflow`가 `hidden`인 축은 움직이지 않습니다.
fn scrollable_axes(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    root_style: &ComputedElementStyle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> [bool; 2] {
    let children = document.children(root).into_iter().flatten();
    let nodes = std::iter::once(root).chain(children);
    let mut axes = [true; 2];
    for node in nodes.map(|handle| handle.id()) {
        if let Some(style) = styles.get(&node)
            && overflow_applies_to_viewport(document, root, root_style, node)
        {
            let overflow = [style.layout_overflow_x, style.layout_overflow_y];
            for (axis, overflow) in axes.iter_mut().zip(overflow) {
                *axis &= overflow != Some(ComputedCssOverflow::Hidden);
            }
        }
    }
    axes
}
