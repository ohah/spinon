use std::collections::{BTreeMap, BTreeSet};

use super::overflow::is_scroll_container;
use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_layout::{LayoutFrame, LayoutOutput, LayoutTextSnapshot, LayoutUsedBoxEdges};
use spinon_render::RuntimePage;
use spinon_style::{
    ComputedBlockKind, ComputedCssOverflow, ComputedCssPosition, ComputedElementStyle,
    CssPlaneTransform,
};
use spinon_style_to_layout::overflow_applies_to_viewport;

/// 왼쪽, 위, 오른쪽, 아래 끝입니다. 단위는 CSS px입니다.
type Area = [f32; 4];

/// 문서에 놓인 요소와 이름 없는 글자의 차례입니다. 앞에 있는 요소가 뒤에 있는 요소를 담습니다.
struct Item {
    node: NodeId,
    /// 넘친 부분을 넘겨받는 상자의 번호. 절대 위치 상자는 자신의 기준 상자에 넘긴다.
    container: Option<usize>,
    /// 부모와 함께 흐르는 상자이면 부모의 번호
    in_flow: Option<usize>,
    area: Option<Area>,
    /// 변환한 상자이면 자리를 옮길 변환
    transform: Option<CssPlaneTransform>,
    /// 넘친 부분을 자르는 상자이면 그 안쪽의 범위
    scrolled: Option<ScrolledArea>,
    /// 스크롤 창을 만들지 않고 자를 축입니다.
    clip_axes: [bool; 2],
    /// 흐름을 따라 놓인 마지막 자식
    last_child: Option<LastChild>,
}

/// 부모와 여백을 합칠 수 있는, 흐름을 따라 놓인 마지막 자식입니다.
#[derive(Clone, Copy)]
struct LastChild {
    /// 아래에 남은 여백. 양수와 음수를 따로 모은다.
    margin: [f32; 2],
    bottom: f32,
    /// 높이가 있는 자식이 하나라도 있는지 여부
    has_height: bool,
}

/// 화면과 스크롤 상자를 움직일 수 있는 범위입니다.
pub(super) struct ScrollExtents {
    pub(super) page: RuntimePage,
    /// 넘친 부분을 자르는 상자마다, 스크롤해서 볼 수 있는 왼쪽, 위, 오른쪽, 아래 끝(CSS px)
    pub(super) boxes: BTreeMap<NodeId, Area>,
}

/// 문서와 그 안의 스크롤 상자를 끝까지 스크롤했을 때 보이는 범위와, 스크롤해도 움직이지 않는 상자를 구합니다.
///
/// Chrome처럼 상자마다 자신과 자손을 합친 사각형을 만들어 기준 상자로 넘깁니다. 넘친 부분을 자르는 상자는
/// 자신만 넘기고, 너비나 높이가 없는 사각형은 넘기지 않습니다. 그림자와 아우트라인, 화면에 붙은 `fixed` 상자는
/// 세지 않습니다. 왼쪽과 위로 넘친 부분은 스크롤해도 볼 수 없습니다.
pub(super) fn scroll_extents(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    layout: &LayoutOutput,
) -> Result<ScrollExtents, StyleRenderError> {
    let root_style = *styles
        .get(&root.id())
        .ok_or(StyleRenderError::MissingComputedStyle(root.id()))?;
    let mut fixed = BTreeSet::new();
    let mut items: Vec<Item> = Vec::new();
    // 흐름을 따라 놓인 자식과 절대 위치 자식, 고정 자식의 기준 상자와, 화면에 붙었는지 여부
    let mut pending = vec![(root, [None; 3], false)];
    while let Some((handle, [in_flow, absolute, holder], mut is_fixed)) = pending.pop() {
        let node = handle.id();
        let style = styles.get(&node).copied();
        let position = style.map(|style| style.layout_position);
        // 변환한 상자 안에 있는 `fixed`는 화면이 아니라 그 상자에 붙는다.
        let is_held = position == Some(ComputedCssPosition::Fixed) && holder.is_some();
        let is_own_fixed = position == Some(ComputedCssPosition::Fixed) && !is_held;
        is_fixed |= is_own_fixed;
        if is_fixed {
            fixed.insert(node);
        }
        let mut inherited = [in_flow, absolute, holder];
        if let Some(frame) = layout.frames.get(&node)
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
            let local = style.filter(|style| {
                [style.layout_overflow_x, style.layout_overflow_y]
                    != [Some(ComputedCssOverflow::Visible); 2]
                    && !overflow_applies_to_viewport(document, root, root_style, node)
            });
            let clip_axes = local.map_or([false; 2], |style| {
                [style.layout_overflow_x, style.layout_overflow_y]
                    .map(|axis| axis == Some(ComputedCssOverflow::Clip))
            });
            let is_absolute = position == Some(ComputedCssPosition::Absolute) || is_held;
            let container = match position {
                _ if is_own_fixed => None,
                _ if is_held => holder,
                _ if is_absolute => absolute,
                _ => in_flow,
            };
            let mut scrolled = None;
            let mut whole = area;
            if let Some(style) = local.filter(|style| is_scroll_container(style)) {
                scrolled = Some(ScrolledArea::new(node, style, area, layout)?);
            } else if style.is_some() {
                whole = with_texts(node, area, layout)?;
            } else {
                let text = layout.text_layouts.get(&node);
                whole = with_text(text, [frame.x, frame.y], area, layout);
            }
            let index = items.len();
            items.push(Item {
                node,
                container,
                // 글 사이에 놓은 상자는 줄이 센다.
                in_flow: in_flow.filter(|_| {
                    let is_atomic = style.is_some_and(|style| style.is_atomic_inline);
                    !is_absolute && !is_own_fixed && !is_atomic
                }),
                // 화면에 붙은 상자는 문서를 넓히지 않지만 그 안의 상자는 스크롤할 수 있다.
                area: (!is_own_fixed).then_some(whole),
                transform: transform_of(style, area),
                scrolled,
                clip_axes,
                last_child: None,
            });
            let holds = style.is_some_and(|style| style.holds_fixed(root.id()));
            inherited[0] = Some(index);
            if holds || position != Some(ComputedCssPosition::Static) {
                inherited[1] = Some(index);
            }
            if holds {
                inherited[2] = Some(index);
            }
        } else if position == Some(ComputedCssPosition::Relative) {
            // 줄 안의 요소를 기준으로 놓은 상자는 그 요소를 담은 블록과 함께 스크롤한다.
            inherited[1] = in_flow;
        }
        let children = document.children(handle).into_iter().flatten();
        pending.extend(children.map(|child| (child, inherited, is_fixed)));
    }
    // `html`은 다른 상자와 달리 너비나 높이가 없어도 센다.
    let frame = layout.frames.get(&root.id());
    let frame = frame.ok_or(StyleRenderError::MissingLayoutFrame(root.id()))?;
    let mut extent = [frame.x + frame.width, frame.y + frame.height];
    let mut boxes = BTreeMap::new();
    for index in (0..items.len()).rev() {
        let node = items[index].node;
        if let Some(parent) = items[index].in_flow
            && let Some(frame) = layout.frames.get(&node)
            && let Some(edges) = layout.used_box_edges.get(&node)
        {
            let is_block = |node: NodeId| {
                let style = styles.get(&node);
                style.is_some_and(|style| {
                    style.properties.get("display").map(String::as_str) == Some("block")
                })
            };
            // Flex와 Grid의 항목은 여백을 자식과 합치지 않는다.
            let style = styles.get(&node).copied();
            let style = style.filter(|_| is_block(node) && is_block(items[parent].node));
            let flow = BlockFlow {
                node,
                frame,
                edges,
                last: items[index].last_child,
            };
            let (mut margin, has_height) = flow.end_margin(style, layout);
            let offset = layout.relative_offsets.get(&node).copied();
            let offset = offset.unwrap_or_default();
            let mut bottom = frame.y - offset[1] + frame.height;
            let parent = &mut items[parent];
            let content_top = parent.scrolled.as_ref().map(ScrolledArea::content_top);
            if !has_height {
                // 빈 블록은 앞에 있는 형제의 여백과 자신의 위아래 여백을 모두 합친 자리에 놓인다.
                let above = edges.margin.top;
                margin = merged(margin, [above.max(0.0), above.min(0.0)]);
                if let Some(last) = parent.last_child {
                    margin = merged(margin, last.margin);
                }
                let start = parent.last_child.map(|last| last.bottom);
                bottom = start.or(content_top).unwrap_or(bottom);
            }
            parent.last_child = Some(LastChild {
                margin,
                bottom,
                has_height: has_height || parent.last_child.is_some_and(|last| last.has_height),
            });
            if let Some(scrolled) = &mut parent.scrolled {
                let mut area = flow.margin_box(offset, margin);
                if !has_height {
                    area[3] = bottom + margin[0] + margin[1];
                }
                scrolled.add_in_flow(area);
            }
        }
        if let Some(scrolled) = items[index].scrolled.take() {
            boxes.insert(node, scrolled.finish());
        }
        let Some(mut area) = items[index].area.take() else {
            continue;
        };
        // 자식과 글자를 모두 모은 뒤 잘린 축만 자기 테두리의 범위로 되돌립니다.
        // 반대 축은 넘친 내용까지 바깥 스크롤 범위에 들어갑니다.
        let [clip_x, clip_y] = items[index].clip_axes;
        if clip_x || clip_y {
            let frame = layout
                .frames
                .get(&node)
                .ok_or(StyleRenderError::MissingLayoutFrame(node))?;
            if clip_x {
                area[0] = frame.x;
                area[2] = frame.x + frame.width;
            }
            if clip_y {
                area[1] = frame.y;
                area[3] = frame.y + frame.height;
            }
        }
        if let Some(transform) = items[index].transform {
            area = moved_area(transform, area);
        }
        if area[0] >= area[2] || area[1] >= area[3] {
            continue;
        }
        let container = items[index].container;
        match container.filter(|_| node != root.id()) {
            Some(container) => {
                let container = &mut items[container];
                if let Some(scrolled) = &mut container.scrolled {
                    scrolled.add(area);
                } else if let Some(outer) = &mut container.area {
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
    Ok(ScrollExtents {
        page: RuntimePage::new(extent, axes, fixed)?,
        boxes,
    })
}

/// 변환한 상자에서 문서의 자리를 옮기는 변환입니다. `frame`은 변환하기 전의 테두리 상자입니다.
fn transform_of(
    style: Option<&ComputedElementStyle>,
    [left, top, right, bottom]: Area,
) -> Option<CssPlaneTransform> {
    let transform = style?.transform.as_ref()?;
    let it = transform.resolve_css_px([right - left, bottom - top])?;
    let [x, y] = [left, top].map(f64::from);
    let [a, b, c, d] = it.matrix;
    let shift = [
        x - a * x - c * y + it.shift[0],
        y - b * x - d * y + it.shift[1],
    ];
    Some(CssPlaneTransform { shift, ..it })
}

/// 변환한 자리를 담는 가장 작은 사각형입니다.
fn moved_area(transform: CssPlaneTransform, [left, top, right, bottom]: Area) -> Area {
    let [a, b, c, d] = transform.matrix;
    let ends = [[left, top], [right, top], [right, bottom], [left, bottom]];
    let ends = ends.map(|end| {
        let [x, y] = end.map(f64::from);
        [
            (a * x + c * y + transform.shift[0]) as f32,
            (b * x + d * y + transform.shift[1]) as f32,
        ]
    });
    let least = |axis: usize| {
        ends.iter()
            .map(|end| end[axis])
            .fold(f32::INFINITY, f32::min)
    };
    let most = |axis: usize| {
        let ends = ends.iter().map(|end| end[axis]);
        ends.fold(f32::NEG_INFINITY, f32::max)
    };
    [least(0), least(1), most(0), most(1)]
}

/// 부모와 함께 흐르는 상자입니다.
struct BlockFlow<'a> {
    node: NodeId,
    frame: &'a LayoutFrame,
    edges: &'a LayoutUsedBoxEdges,
    last: Option<LastChild>,
}

impl BlockFlow<'_> {
    /// 여백까지 넣은, 흐름에서 차지한 자리입니다. `position:relative`로 옮긴 거리는 뺍니다. `end`는 아래에 남은
    /// 여백입니다.
    fn margin_box(&self, [x, y]: [f32; 2], end: [f32; 2]) -> Area {
        let (frame, margin) = (self.frame, self.edges.margin);
        let [left, top] = [frame.x - x, frame.y - y];
        let [width, height] = [frame.width, frame.height];
        // 음수 여백은 상자의 크기까지만 자리를 줄인다.
        [
            left - margin.left.max(-width),
            top - margin.top.max(-height),
            left + width + margin.right.max(-width),
            top + height + (end[0] + end[1]).max(-height),
        ]
    }

    /// 블록의 아래에 남는 여백과, 높이가 있는 블록인지 여부입니다. 마지막 자식의 아래 여백과 합쳐지면 둘을 함께
    /// 모읍니다. `style`은 여백을 이웃과 합치는 블록에만 있습니다.
    fn end_margin(
        &self,
        style: Option<&ComputedElementStyle>,
        layout: &LayoutOutput,
    ) -> ([f32; 2], bool) {
        let (frame, edges) = (self.frame, self.edges);
        let own = [edges.margin.bottom.max(0.0), edges.margin.bottom.min(0.0)];
        let Some(style) = style else {
            return (own, true);
        };
        let is_flow = style.block_kind == ComputedBlockKind::Flow && !is_scroll_container(style);
        let is_auto = style.properties.get("height").map(String::as_str) == Some("auto");
        let is_flat = edges.padding.bottom == 0.0 && edges.border.bottom == 0.0;
        let texts = layout
            .text_flow_layouts
            .get(&self.node)
            .into_iter()
            .flatten();
        let mut texts = texts.map(|segment| frame.y + segment.frame.y + segment.frame.height);
        // 마지막 자식의 뒤에 글이 있으면 자식의 여백은 블록의 안에 남는다.
        let last = self.last.filter(|last| {
            is_flow && is_auto && is_flat && !texts.any(|bottom| bottom > last.bottom)
        });
        let has_text = layout.text_layouts.contains_key(&self.node)
            || layout.text_flow_layouts.contains_key(&self.node);
        let has_height = frame.height > 0.0
            || !is_flow
            || has_text
            || self.last.is_some_and(|last| last.has_height);
        let margin = last.map_or(own, |last| merged(own, last.margin));
        (margin, has_height)
    }
}

/// 넘친 부분을 자르는 상자의 안쪽입니다.
struct ScrolledArea {
    /// 테두리의 안쪽. 스크롤하지 않았을 때 보이는 범위이다.
    port: Area,
    padding: Area,
    /// 스크롤해서 볼 수 있는 범위
    area: Area,
    in_flow: Option<Area>,
    is_grid: bool,
    /// 내용이 왼쪽과 위로 넘치는지 여부. 그쪽으로 스크롤하고 반대쪽은 볼 수 없다.
    is_reversed: [bool; 2],
}

impl ScrolledArea {
    fn new(
        node: NodeId,
        style: &ComputedElementStyle,
        [left, top, right, bottom]: Area,
        layout: &LayoutOutput,
    ) -> Result<Self, StyleRenderError> {
        let edges = layout.used_box_edges.get(&node);
        let edges = edges.ok_or(StyleRenderError::MissingLayoutFrame(node))?;
        let (border, padding) = (edges.border, edges.padding);
        let port = [
            left + border.left,
            top + border.top,
            right - border.right,
            bottom - border.bottom,
        ];
        let mut result = Self {
            port,
            padding: [padding.left, padding.top, padding.right, padding.bottom],
            area: port,
            in_flow: None,
            is_grid: false,
            is_reversed: is_reversed(style),
        };
        // 상자에 직접 놓인 글
        let origin = [port[0] + padding.left, port[1] + padding.top];
        let own = layout.text_layouts.get(&node).into_iter();
        let own = own.map(|text| (text, origin, None));
        let segments = layout.text_flow_layouts.get(&node).into_iter().flatten();
        let segments = segments.map(|segment| {
            let frame = segment.frame;
            let [x, y] = [left + frame.x, top + frame.y];
            // 블록과 섞인 글은 이름 없는 블록이 담는다.
            let block = [x, y, x + frame.width, y + frame.height];
            (
                &segment.snapshot,
                [x, y],
                segment.beside_block.then_some(block),
            )
        });
        for (text, [x, y], block) in own.chain(segments) {
            for [left, top, right, bottom] in text_areas(text, &layout.inline_offsets) {
                result.add([x + left, y + top, x + right, y + bottom]);
            }
            if let Some(block) = block {
                result.add_in_flow(block);
                continue;
            }
            for line in &text.layout.lines {
                let [left, top] = [x + line.visible_x, y + line.line_top];
                let right = left + line.visible_width;
                result.add_in_flow([left, top, right, top + line.line_height]);
            }
        }
        // Grid는 항목이 놓인 자리와 관계없이 행과 열이 차지한 자리를 센다.
        if let Some([x, y, end_x, end_y]) = layout.grid_areas.get(&node) {
            result.is_grid = true;
            result.in_flow = Some([left + x, top + y, left + end_x, top + end_y]);
        }
        Ok(result)
    }

    fn content_top(&self) -> f32 {
        self.port[1] + self.padding[1]
    }

    /// 스크롤해도 볼 수 없는 쪽으로는 넓히지 않습니다. 완전히 그쪽에 있으면 세지 않습니다.
    fn add(&mut self, area: Area) {
        let area = self.reachable(area);
        if area[0] < area[2] && area[1] < area[3] {
            self.area = joined(self.area, area);
        }
    }

    fn reachable(&self, area: Area) -> Area {
        let mut area = area;
        for (axis, is_reversed) in self.is_reversed.into_iter().enumerate() {
            if is_reversed {
                area[axis + 2] = area[axis + 2].min(self.port[axis + 2]);
            } else {
                area[axis] = area[axis].max(self.port[axis]);
            }
        }
        area
    }

    fn add_in_flow(&mut self, area: Area) {
        if self.is_grid {
            return;
        }
        self.in_flow = Some(self.in_flow.map_or(area, |known| joined(known, area)));
    }

    /// 흐름을 따라 놓인 내용의 둘레에는 안쪽 여백도 둡니다.
    fn finish(self) -> Area {
        let Some([left, top, right, bottom]) = self.in_flow else {
            return self.area;
        };
        let [across, above, after, below] = self.padding;
        let padded = [left - across, top - above, right + after, bottom + below];
        let area = joined(self.area, self.reachable(padded));
        // 넓이가 없는 내용은 스크롤해서 볼 것이 없다.
        match area[0] < area[2] && area[1] < area[3] {
            true => area,
            false => self.port,
        }
    }
}

/// 내용이 왼쪽과 위로 넘치는 상자인지 여부입니다.
fn is_reversed(style: &ComputedElementStyle) -> [bool; 2] {
    let is = |name: &str, value: &str| style.properties.get(name).is_some_and(|v| v == value);
    let is_flex = is("display", "flex");
    let is_rtl = is("direction", "rtl");
    let is_column = is("flex-direction", "column") || is("flex-direction", "column-reverse");
    let wraps_back = is_flex && is("flex-wrap", "wrap-reverse");
    [
        is_rtl != (is_flex && is("flex-direction", "row-reverse") || wraps_back && is_column),
        is_flex && is("flex-direction", "column-reverse") || wraps_back && !is_column,
    ]
}

/// 합쳐지는 여백입니다. 양수와 음수를 따로 모읍니다.
fn merged(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0].max(b[0]), a[1].min(b[1])]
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
        area = with_text(Some(text), origin, area, layout);
    }
    for segment in layout.text_flow_layouts.get(&node).into_iter().flatten() {
        let origin = [x + segment.frame.x, y + segment.frame.y];
        area = with_text(Some(&segment.snapshot), origin, area, layout);
    }
    Ok(area)
}

/// 문단의 줄과 인라인 요소를 합칩니다. 줄은 바깥 여백까지 넣은 내용의 너비만큼 차지합니다.
fn with_text(
    text: Option<&LayoutTextSnapshot>,
    [x, y]: [f32; 2],
    area: Area,
    layout: &LayoutOutput,
) -> Area {
    let Some(text) = text else {
        return area;
    };
    text_areas(text, &layout.inline_offsets).fold(area, |area, [left, top, right, bottom]| {
        joined(area, [x + left, y + top, x + right, y + bottom])
    })
}

/// 문단의 줄과 인라인 요소가 차지한 자리입니다. 너비나 높이가 없는 것은 뺍니다.
/// 옮긴 인라인 요소는 줄에 원래 있던 자리와 옮긴 자리를 모두 셉니다.
fn text_areas<'a>(
    text: &'a LayoutTextSnapshot,
    offsets: &'a BTreeMap<NodeId, [f32; 2]>,
) -> impl Iterator<Item = Area> + 'a {
    let layout = &text.layout;
    let lines = layout.lines.iter().map(|line| {
        let right = line.visible_x + line.visible_width;
        let bottom = line.line_top + line.line_height;
        [line.visible_x, line.line_top, right, bottom]
    });
    let boxes = layout.inline_boxes.iter().map(move |item| {
        let rect = item.rect;
        let [x, y] = offsets.get(&item.node).copied().unwrap_or_default();
        let [left, top] = [rect.x + x, rect.y + y];
        [left, top, left + rect.width, top + rect.height]
    });
    let visible = lines.chain(boxes);
    visible.filter(|area| area[0] < area[2] && area[1] < area[3])
}

/// 손가락으로 움직일 수 있는 축입니다. 화면에 적용되는 `overflow`가 `hidden`이나 `clip`인 축은 움직이지 않습니다.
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
                *axis &= !matches!(
                    overflow,
                    Some(ComputedCssOverflow::Hidden | ComputedCssOverflow::Clip)
                );
            }
        }
    }
    axes
}
