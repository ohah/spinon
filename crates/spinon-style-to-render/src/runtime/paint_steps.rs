use std::collections::BTreeMap;

use super::{HostDocumentSnapshot, HostNodeHandle, NodeId, StyleRenderError};
use spinon_core::HostNodeKind;
use spinon_layout::LayoutOutput;
use spinon_render::RuntimeSrgbColor;
use spinon_style::{ComputedElementStyle, ComputedStyleProfile};
use spinon_style_to_layout::StyleLayoutOutput;

mod inline_layers;
mod layers;
mod outlines;
mod split;
pub use inline_layers::InlineLayers;
use layers::Layers;
pub use layers::{forms_context, is_inline_layer};
use outlines::InlineOutlines;
use split::{Piece, SplitParagraphs, is_atomic};

/// 기본 HTML 화면에서 한 번에 그리는 부분입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RootHtmlPaintStep {
    /// 상자의 배경과 테두리. 글자를 감싼 이름 없는 상자는 첫 텍스트 노드나 `br`이 가리킵니다.
    Box(NodeId),
    /// 요소에 직접 놓인 글자나 이미지. 블록과 섞인 글자는 첫 텍스트 노드나 `br`이 가리킵니다.
    Content(NodeId),
    /// 글 사이에 상자가 있는 문단에서 상자 `part`개 뒤에 놓인 글자입니다. 문단은 첫 노드가 가리킵니다.
    TextPart {
        paragraph: NodeId,
        part: usize,
    },
    /// 층을 이룬 인라인 요소의 글자와 배경에서, 문단의 상자 `part`개 뒤에 놓인 부분입니다.
    LayerText {
        layer: NodeId,
        part: usize,
    },
    /// 요소를 두르는 아우트라인. 흐름을 따라 놓인 요소의 선은 글자와 이미지를 모두 그린 다음에 그립니다.
    Outline(NodeId),
    /// `EndGroup`까지 그린 것을 하나로 합친 뒤 이 불투명도로 섞습니다.
    BeginGroup {
        opacity: f32,
    },
    /// 묶음을 닫기 직전에 자손까지 합친 색에 적용합니다.
    FilterGroup(spinon_core::ColorFilter),
    /// 필터가 있거나 반투명한 `html`의 묶음에서 가장 먼저 칠하는 페이지의 배경입니다.
    FillGroup(RuntimeSrgbColor),
    EndGroup,
}

/// 겹쳐 쓸 수 있는 `opacity`와 `filter`의 단계입니다. 단계마다 화면 크기의 그림을 하나씩 만들므로 태블릿에서도
/// 메모리가 모자라지 않게 제한합니다.
const MAX_GROUP_DEPTH: usize = 8;

/// 배경과 내용을 그리는 순서를 구합니다.
///
/// [CSS 2 부록 E](https://www.w3.org/TR/CSS2/zindex.html#painting-order)에 따라 블록의 배경을
/// 모두 그린 뒤 글자와 이미지를 그립니다. Flex와 Grid의 항목은 이 내용 단계에서
/// 자손까지 한꺼번에 그립니다. 아우트라인은 내용 단계가 끝난 다음에 안쪽 요소부터 그립니다. `position`이나 `z-index`로 층을 이룬 요소는 자신이 속한 쌓임 맥락에서
/// 따로 그리고, `opacity`나 `filter`가 있으면 자손까지 한 묶음으로 섞습니다. 이 화면은 `float`를 받지
/// 않습니다.
pub fn root_html_paint_steps(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
) -> Result<Vec<RootHtmlPaintStep>, StyleRenderError> {
    if output.computed_styles.profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Err(StyleRenderError::UnsupportedRuntimeProfile);
    }
    let styles = crate::adapter::indexed_styles(&output.computed_styles)?;
    let mut steps = from_styles(document, root, &styles, &output.layout)?;
    let background = super::page_background(document, root, &output.computed_styles)?;
    if let Some(paint) = background.in_root_group
        && let Some(color) = super::computed_paint_to_runtime(paint)?.color()
    {
        steps.insert(1, RootHtmlPaintStep::FillGroup(color));
    }
    Ok(steps)
}

enum Pending {
    Content(NodeId),
    TextPart(NodeId, usize),
    LayerText(NodeId, usize),
    Outline(NodeId),
    /// 자손의 배경과 내용을 다른 상자와 섞지 않는 항목. Flex와 Grid의 항목이거나 글 사이의 상자, 층이다.
    Item(HostNodeHandle),
    /// 자신의 상자를 그린 항목에서 흐름을 따라 놓인 자손
    Flow(HostNodeHandle),
    EndGroup(NodeId),
}

pub(super) fn from_styles(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
    layout: &LayoutOutput,
) -> Result<Vec<RootHtmlPaintStep>, StyleRenderError> {
    let text_blocks = super::text_block_frames(layout);
    let layers = Layers::collect(document, root, styles, layout)?;
    let split = SplitParagraphs::collect(document, root, styles, layout);
    let mut inline_outlines = InlineOutlines::collect(styles, layout);
    let mut steps = Vec::new();
    let mut pending = vec![Pending::Item(root)];
    let mut group_depth = 0;
    while let Some(next) = pending.pop() {
        let item = match next {
            Pending::EndGroup(node) => {
                if let Some(style) = styles.get(&node) {
                    steps.extend(
                        style
                            .color_filters
                            .iter()
                            .copied()
                            .map(RootHtmlPaintStep::FilterGroup),
                    );
                }
                steps.push(RootHtmlPaintStep::EndGroup);
                group_depth -= 1;
                continue;
            }
            Pending::Content(node) => {
                steps.push(RootHtmlPaintStep::Content(node));
                continue;
            }
            Pending::TextPart(paragraph, part) => {
                steps.push(RootHtmlPaintStep::TextPart { paragraph, part });
                continue;
            }
            Pending::LayerText(layer, part) => {
                steps.push(RootHtmlPaintStep::LayerText { layer, part });
                continue;
            }
            Pending::Outline(node) => {
                steps.push(RootHtmlPaintStep::Outline(node));
                continue;
            }
            Pending::Item(item) => {
                let opacity = opacity_of(item.id(), styles);
                let filtered = styles
                    .get(&item.id())
                    .is_some_and(|s| !s.color_filters.is_empty());
                if opacity < 1.0 || filtered {
                    if group_depth == MAX_GROUP_DEPTH {
                        return Err(StyleRenderError::UnsupportedComputedValue {
                            node: item.id(),
                            property: if filtered { "filter" } else { "opacity" },
                            value: format!("{MAX_GROUP_DEPTH}단계보다 깊게 겹친 묶음"),
                        });
                    }
                    group_depth += 1;
                    steps.push(RootHtmlPaintStep::BeginGroup { opacity });
                    pending.push(Pending::EndGroup(item.id()));
                }
                // 쌓임 맥락은 자신의 상자 위에 음수 층, 흐름을 따라 놓인 자손, 나머지 층을 차례로 놓는다.
                if makes_box(document, item, styles)? {
                    steps.push(RootHtmlPaintStep::Box(item.id()));
                }
                let [below, above] = layers.of(item.id());
                pending.extend(above.iter().rev().map(|&(_, layer)| Pending::Item(layer)));
                pending.push(Pending::Flow(item));
                pending.extend(below.iter().rev().map(|&(_, layer)| Pending::Item(layer)));
                continue;
            }
            Pending::Flow(item) => item,
        };
        let mut contents = pieces(split.layer(item.id()), &layers, |part| {
            Pending::LayerText(item.id(), part)
        });
        let mut outlines = Vec::new();
        let mut flow = vec![Visit::Enter(item)];
        while let Some(visit) = flow.pop() {
            let handle = match visit {
                Visit::Enter(handle) => handle,
                Visit::Leave(node) => {
                    inline_outlines.add(&mut outlines, node);
                    continue;
                }
            };
            let id = handle.id();
            if handle != item
                && let Some(paragraph) = split.starting_at(id)
            {
                let first = paragraph.first;
                let block = paragraph.block;
                let block = block.filter(|block| text_blocks.contains_key(block));
                steps.extend(block.map(RootHtmlPaintStep::Box));
                contents.extend(pieces(&paragraph.pieces, &layers, |part| {
                    Pending::TextPart(first, part)
                }));
            }
            if handle != item && (layers.contains(id) || is_atomic(id, styles)) {
                continue;
            }
            let node = document.node(handle).ok_or(StyleRenderError::InvalidRoot)?;
            let (display, is_text) = match node.kind() {
                HostNodeKind::Text(_) => (None, true),
                HostNodeKind::Element(element) => {
                    let style = styles
                        .get(&id)
                        .ok_or(StyleRenderError::MissingComputedStyle(id))?;
                    let display = style.properties.get("display").map(String::as_str);
                    (display, element.is_html_line_break())
                }
            };
            if display == Some("none") {
                continue;
            }
            // 줄바꿈은 텍스트처럼 이름 없는 상자를 대표할 수 있다.
            if is_text {
                let is_block = text_blocks.contains_key(&id) && !split.is_block_in_layer(id);
                if handle != item && is_block {
                    steps.push(RootHtmlPaintStep::Box(id));
                }
                contents.push(Pending::Content(id));
                continue;
            }
            if handle != item && matches!(display, Some("block" | "flex" | "grid")) {
                steps.push(RootHtmlPaintStep::Box(id));
            }
            contents.push(Pending::Content(id));
            if styles.get(&id).is_some_and(|style| style.outline.is_some()) {
                flow.push(Visit::Leave(id));
            }
            let children = painted_children(document, handle, display, layout);
            match display {
                Some("flex" | "grid") => {
                    let items = children.into_iter();
                    let items = items.filter(|child| !layers.contains(child.id()));
                    contents.extend(items.map(Pending::Item));
                }
                _ => flow.extend(children.into_iter().rev().map(Visit::Enter)),
            }
        }
        contents.extend(outlines.into_iter().map(Pending::Outline));
        pending.extend(contents.into_iter().rev());
    }
    Ok(steps)
}

/// 문단의 조각을 그릴 차례로 바꿉니다. 층을 이룬 상자는 뺍니다.
fn pieces(pieces: &[Piece], layers: &Layers, text: impl Fn(usize) -> Pending) -> Vec<Pending> {
    let pieces = pieces.iter().filter_map(move |piece| match *piece {
        Piece::Text(part) => Some(text(part)),
        Piece::Box(handle) => (!layers.contains(handle.id())).then_some(Pending::Item(handle)),
    });
    pieces.collect()
}

/// 흐름을 따라 놓인 자손을 차례로 찾는 단계입니다.
enum Visit {
    Enter(HostNodeHandle),
    /// 자손을 모두 찾은, 아우트라인이 있는 요소
    Leave(NodeId),
}

/// 요소의 `opacity`입니다. 이름 없는 상자에는 없습니다.
fn opacity_of(node: NodeId, styles: &BTreeMap<NodeId, &ComputedElementStyle>) -> f32 {
    let opacity = styles.get(&node).and_then(|style| style.stacking_opacity);
    opacity.map_or(1.0, |opacity| opacity.value())
}

/// 그리는 순서로 놓은 자식입니다. Flex와 Grid는 `order`를 따릅니다.
fn painted_children(
    document: &HostDocumentSnapshot,
    parent: HostNodeHandle,
    display: Option<&str>,
    layout: &LayoutOutput,
) -> Vec<HostNodeHandle> {
    let mut children: Vec<_> = document.children(parent).into_iter().flatten().collect();
    if matches!(display, Some("flex" | "grid")) {
        // 배치하지 않은 공백 텍스트에는 순서가 없다.
        children.retain(|child| layout.flex_paint_order.contains_key(&child.id()));
        children.sort_by_key(|child| layout.flex_paint_order[&child.id()]);
    }
    children
}

/// 항목이 상자를 그리는지 확인합니다. Flex와 Grid에 직접 놓인 글자는 이름 없는 상자를 만듭니다.
fn makes_box(
    document: &HostDocumentSnapshot,
    item: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<bool, StyleRenderError> {
    let node = document.node(item).ok_or(StyleRenderError::InvalidRoot)?;
    let HostNodeKind::Element(element) = node.kind() else {
        return Ok(true);
    };
    let style = styles
        .get(&item.id())
        .ok_or(StyleRenderError::MissingComputedStyle(item.id()))?;
    let display = style.properties.get("display").map(String::as_str);
    Ok(display != Some("none")
        && (element.is_html_line_break() || matches!(display, Some("block" | "flex" | "grid"))))
}
