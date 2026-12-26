use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{
    DomString, HostDocumentSnapshot, HostElement, HostNodeHandle, HostNodeKind, NodeId,
};
use spinon_text_layout::{
    BOX_CHARACTER, InlineBoxStyle, InlineEdges, InlineRunStyle, MAX_INLINE_DEPTH, ParagraphBoxSize,
    ParagraphInput, ParagraphStyle, TextSource, VerticalAligns, WhiteSpaceMode,
};

use crate::{
    HostInlineBoxes, LayoutBlockKind, LayoutDisplay, LayoutError, LayoutGridItemTextSource,
    LayoutLengthPercentage, LayoutStyle, TextAnchor, TextDirection, TextFlowInput, TextFlowItem,
    TextParagraphDirection, TextParagraphInput,
};

mod anonymous_flex;
#[path = "text_paragraphs/anonymous_grid.rs"]
mod anonymous_grid;
#[path = "text_paragraphs/dom_traversal.rs"]
mod dom_traversal;

use dom_traversal::{collect_hidden_layout_nodes, collect_host_handles, is_hidden_by_ancestor};

#[derive(Default)]
pub(super) struct HostTextLayouts {
    pub inline_nodes: BTreeSet<NodeId>,
    pub text_source_nodes: BTreeSet<NodeId>,
    pub excluded_layout_nodes: BTreeSet<NodeId>,
    /// 블록 바로 아래의 인라인 요소마다, 그 안에서 흐름을 벗어나거나 글 사이에 놓인 상자를 문서 순서로
    /// 놓습니다.
    pub lifted: BTreeMap<NodeId, Vec<NodeId>>,
    pub paragraphs: BTreeMap<NodeId, ParagraphInput>,
    pub flows: BTreeMap<NodeId, TextFlowInput>,
    pub anonymous_flex_items: Vec<(NodeId, crate::LayoutNode)>,
    pub anonymous_grid_items: BTreeMap<NodeId, Vec<AnonymousGridTextItem>>,
}

pub(super) struct AnonymousGridTextItem {
    pub(super) anchor: NodeId,
    pub(super) source_nodes: Vec<LayoutGridItemTextSource>,
    pub(super) paragraph: ParagraphInput,
    pub(super) style: LayoutStyle,
}

pub(super) fn collect(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, LayoutStyle>,
    paragraph_styles: &BTreeMap<NodeId, ParagraphStyle>,
    inline_run_styles: &BTreeMap<NodeId, InlineRunStyle>,
    allow_c11_4_anonymous_grid_text_items: bool,
    root_html_boxes: Option<&HostInlineBoxes>,
) -> Result<HostTextLayouts, LayoutError> {
    let allow_root_html_anonymous_text = root_html_boxes.is_some();
    let empty = HostInlineBoxes::default();
    let boxes = root_html_boxes.unwrap_or(&empty);
    let handles = collect_host_handles(snapshot, root)?;
    let mut result = HostTextLayouts::default();

    for (&paragraph_id, paragraph_style) in paragraph_styles {
        let Some(&paragraph_handle) = handles.get(&paragraph_id) else {
            return Err(LayoutError::UnknownTextParagraph(paragraph_id));
        };
        let paragraph_node = snapshot
            .node(paragraph_handle)
            .ok_or(LayoutError::InvalidHostDocumentRoot(paragraph_id))?;
        if !matches!(paragraph_node.kind(), HostNodeKind::Element(_)) {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph_id,
                reason: "paragraph owner가 element가 아닙니다",
            });
        }
        let layout_style = styles
            .get(&paragraph_id)
            .copied()
            .ok_or(LayoutError::MissingStyle(paragraph_id))?;
        if layout_style.display == LayoutDisplay::None {
            continue;
        }
        if layout_style.display == LayoutDisplay::Grid && allow_c11_4_anonymous_grid_text_items {
            if is_hidden_by_ancestor(snapshot, paragraph_handle, root, styles)? {
                continue;
            }
            let white_space_supported = if allow_root_html_anonymous_text {
                paragraph_style.white_space == WhiteSpaceMode::Normal
            } else {
                matches!(
                    paragraph_style.white_space,
                    WhiteSpaceMode::Normal
                        | WhiteSpaceMode::NoWrap
                        | WhiteSpaceMode::Pre
                        | WhiteSpaceMode::PreWithTabSize(_)
                        | WhiteSpaceMode::PreLine
                        | WhiteSpaceMode::PreWrap
                        | WhiteSpaceMode::BreakSpaces
                )
            };
            if !white_space_supported || layout_style.order != 0 {
                return Err(LayoutError::UnsupportedTextParagraph {
                    node: paragraph_id,
                    reason: if allow_root_html_anonymous_text {
                        "Root HTML default anonymous Grid text requires white-space:normal and order:0"
                    } else {
                        "C11.4 anonymous Grid text requires supported white-space mode and order:0"
                    },
                });
            }
            let mut inline_styles = BTreeMap::new();
            let mut collector = ParagraphSourceCollector {
                root_html: false,
                snapshot,
                styles,
                boxes,
                lifted: &mut result.lifted,
                inline_nodes: &mut result.inline_nodes,
                text_source_nodes: &mut result.text_source_nodes,
                excluded_layout_nodes: &mut result.excluded_layout_nodes,
                inline_styles: &mut inline_styles,
                buttons: BTreeSet::new(),
            };
            let items = anonymous_grid::collect_anonymous_grid_items(
                &mut collector,
                paragraph_handle,
                paragraph_id,
                layout_style,
                paragraph_style,
                allow_root_html_anonymous_text,
            )?;
            if !items.is_empty() {
                result.anonymous_grid_items.insert(paragraph_id, items);
            }
            continue;
        }
        let item_container = allow_root_html_anonymous_text
            && matches!(
                layout_style.display,
                LayoutDisplay::Flex | LayoutDisplay::Grid
            );
        if !item_container && layout_style.display != LayoutDisplay::Block {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph_id,
                reason: "paragraph owner는 display:block이어야 합니다",
            });
        }
        if is_hidden_by_ancestor(snapshot, paragraph_handle, root, styles)? {
            continue;
        }

        let mut inline_styles = BTreeMap::new();
        let mut collector = ParagraphSourceCollector {
            root_html: allow_root_html_anonymous_text,
            snapshot,
            styles,
            boxes,
            lifted: &mut result.lifted,
            inline_nodes: &mut result.inline_nodes,
            text_source_nodes: &mut result.text_source_nodes,
            excluded_layout_nodes: &mut result.excluded_layout_nodes,
            inline_styles: &mut inline_styles,
            buttons: BTreeSet::new(),
        };
        if item_container {
            for paragraph in
                anonymous_flex::collect(&mut collector, paragraph_handle, paragraph_style)?
            {
                let id = paragraph.node;
                result.anonymous_flex_items.push((
                    paragraph_id,
                    crate::LayoutNode {
                        id,
                        children: Vec::new(),
                        style: LayoutStyle {
                            display: LayoutDisplay::Block,
                            direction: layout_style.direction,
                            flex_shrink: 1.,
                            ..LayoutStyle::default()
                        },
                    },
                ));
                if result.paragraphs.insert(id, paragraph).is_some() {
                    return Err(LayoutError::DuplicateTextParagraph(id));
                }
            }
            continue;
        }
        let collected = collector.collect(
            paragraph_handle,
            paragraph_id,
            paragraph_style,
            inline_run_styles,
        )?;
        match collected {
            // Empty block elements have no text measure input. Keeping an empty paragraph
            // would make an auto-sized Grid item's stretched used width disagree with the
            // zero-width text measurement, even though the element has no text to shape.
            TextParagraphInput::Paragraph(paragraph) if paragraph.sources.is_empty() => {}
            TextParagraphInput::Paragraph(paragraph) => {
                result.paragraphs.insert(paragraph_id, paragraph);
            }
            TextParagraphInput::AnonymousGridText { .. } => {
                return Err(LayoutError::UnsupportedTextParagraph {
                    node: paragraph_id,
                    reason: "anonymous Grid text item cannot be nested in a text paragraph",
                });
            }
            TextParagraphInput::Flow(flow) => {
                result.flows.insert(paragraph_id, flow);
            }
        }
    }

    Ok(result)
}

struct ParagraphSourceCollector<'a> {
    /// 기본 HTML의 문단입니다. Flex 자식을 받고, 인라인 요소의 이름은 런타임이 먼저 확인합니다.
    root_html: bool,
    snapshot: &'a HostDocumentSnapshot,
    styles: &'a BTreeMap<NodeId, LayoutStyle>,
    boxes: &'a HostInlineBoxes,
    lifted: &'a mut BTreeMap<NodeId, Vec<NodeId>>,
    inline_nodes: &'a mut BTreeSet<NodeId>,
    text_source_nodes: &'a mut BTreeSet<NodeId>,
    excluded_layout_nodes: &'a mut BTreeSet<NodeId>,
    inline_styles: &'a mut BTreeMap<NodeId, InlineBoxStyle>,
    /// 글 사이에 놓은 `button`
    buttons: BTreeSet<NodeId>,
}

impl ParagraphSourceCollector<'_> {
    fn is_supported_inline(&self, element: &HostElement) -> bool {
        element.namespace() == "http://www.w3.org/1999/xhtml"
            && (self.root_html
                || matches!(element.local_name(), "span" | "strong" | "b" | "em" | "i"))
    }

    fn collect(
        &mut self,
        paragraph: HostNodeHandle,
        paragraph_id: NodeId,
        paragraph_style: &ParagraphStyle,
        inline_run_styles: &BTreeMap<NodeId, InlineRunStyle>,
    ) -> Result<TextParagraphInput, LayoutError> {
        let children = self
            .snapshot
            .children(paragraph)
            .ok_or(LayoutError::InvalidHostDocumentRoot(paragraph_id))?
            .collect::<Vec<_>>();
        let mut items = Vec::new();
        let mut sources = Vec::new();
        let mut anchors = Vec::new();
        let mut has_block_child = false;
        // Chrome은 `-webkit-box`에 직접 놓인 공백만 있는 글을 그리지 않는다. 글이나 줄바꿈 바로 뒤에서만 그린다.
        let keeps_breaks = !matches!(
            paragraph_style.white_space,
            WhiteSpaceMode::Normal | WhiteSpaceMode::NoWrap
        );
        // 바로 앞에 있는 글이 공백으로 끝나는지 여부
        let mut previous_text = None;
        let drops_spaces = self
            .styles
            .get(&paragraph_id)
            .is_some_and(|style| style.block_kind == LayoutBlockKind::WebkitBox);

        for handle in children {
            let node = self
                .snapshot
                .node(handle)
                .ok_or(LayoutError::InvalidHostDocumentRoot(handle.id()))?;
            match node.kind() {
                HostNodeKind::Text(text)
                    if drops_spaces
                        && text.is_only_collapsible_html_whitespace()
                        && previous_text
                            .is_none_or(|ends_with_space| ends_with_space && !keeps_breaks) => {}
                HostNodeKind::Text(text) => {
                    let last = text.code_units().last().copied();
                    let last = DomString::from_utf16(last.as_slice());
                    previous_text = Some(last.is_only_collapsible_html_whitespace());
                    self.push_text(handle, Vec::new(), &mut sources)?;
                }
                HostNodeKind::Element(element) => {
                    let style = self
                        .styles
                        .get(&handle.id())
                        .copied()
                        .ok_or(LayoutError::MissingStyle(handle.id()))?;
                    if style.display == LayoutDisplay::None {
                        collect_hidden_layout_nodes(
                            self.snapshot,
                            handle,
                            self.styles,
                            self.excluded_layout_nodes,
                        )?;
                    } else if self.is_line_break(element) {
                        previous_text = Some(true);
                        self.push_line_break(handle.id(), Vec::new(), &mut sources);
                    } else if let Some(&is_inline_level) = self.boxes.out_of_flow.get(&handle.id())
                    {
                        // 흐름을 벗어난 상자는 앞뒤의 글을 나누지 않는다.
                        anchors.push(TextAnchor {
                            node: handle.id(),
                            paragraph: None,
                            preceding: sources.len(),
                            inline_ancestors: Vec::new(),
                            is_inline_level,
                            style: paragraph_style.clone(),
                        });
                    } else if self.boxes.atomic.contains(&handle.id()) {
                        previous_text = None;
                        self.push_box(handle.id(), element, Vec::new(), &mut sources);
                    } else if matches!(style.display, LayoutDisplay::Block | LayoutDisplay::Grid)
                        || (self.root_html && style.display == LayoutDisplay::Flex)
                    {
                        push_anonymous_paragraph(
                            &mut items,
                            paragraph_id,
                            paragraph_style,
                            &mut sources,
                            &mut anchors,
                            self.boxes,
                            self.inline_styles,
                            inline_run_styles,
                        );
                        items.push(TextFlowItem::Block(handle.id()));
                        has_block_child = true;
                    } else if self.is_supported_inline(element)
                        && style.display == LayoutDisplay::Inline
                    {
                        previous_text = None;
                        self.collect_inline_span(
                            handle,
                            paragraph_id,
                            paragraph_style,
                            &mut sources,
                            &mut anchors,
                        )?;
                    } else {
                        return Err(LayoutError::UnsupportedTextParagraph {
                            node: paragraph_id,
                            reason: "문단 안에서 지원하지 않는 자식 요소입니다",
                        });
                    }
                }
            }
        }

        push_anonymous_paragraph(
            &mut items,
            paragraph_id,
            paragraph_style,
            &mut sources,
            &mut anchors,
            self.boxes,
            self.inline_styles,
            inline_run_styles,
        );
        let holds_box = |item: &TextFlowItem| {
            matches!(item, TextFlowItem::OutOfFlow(_)) || item.boxes().next().is_some()
        };
        if has_block_child || items.iter().any(holds_box) {
            Ok(TextParagraphInput::Flow(TextFlowInput {
                owner: paragraph_id,
                buttons: std::mem::take(&mut self.buttons),
                items,
            }))
        } else {
            match items.pop() {
                Some(TextFlowItem::Paragraph(paragraph)) if items.is_empty() => {
                    Ok(TextParagraphInput::Paragraph(paragraph))
                }
                None => Ok(TextParagraphInput::Paragraph(ParagraphInput {
                    node: paragraph_id,
                    sources: Vec::new(),
                    style: paragraph_style.clone(),
                    boxes: Default::default(),
                    vertical_aligns: Default::default(),
                    inline_styles: BTreeMap::new(),
                    inline_run_styles: BTreeMap::new(),
                })),
                _ => Err(LayoutError::UnsupportedTextParagraph {
                    node: paragraph_id,
                    reason: "inline paragraph sequence가 비어 있거나 잘못되었습니다",
                }),
            }
        }
    }

    fn collect_inline_span(
        &mut self,
        span: HostNodeHandle,
        paragraph_id: NodeId,
        paragraph_style: &ParagraphStyle,
        sources: &mut Vec<TextSource>,
        anchors: &mut Vec<TextAnchor>,
    ) -> Result<(), LayoutError> {
        let mut pending = vec![(span, Vec::new())];
        while let Some((handle, ancestors)) = pending.pop() {
            let node = self
                .snapshot
                .node(handle)
                .ok_or(LayoutError::InvalidHostDocumentRoot(handle.id()))?;
            match node.kind() {
                HostNodeKind::Text(_) => self.push_text(handle, ancestors, sources)?,
                HostNodeKind::Element(element) => {
                    let style = self
                        .styles
                        .get(&handle.id())
                        .copied()
                        .ok_or(LayoutError::MissingStyle(handle.id()))?;
                    if style.display == LayoutDisplay::None {
                        collect_hidden_layout_nodes(
                            self.snapshot,
                            handle,
                            self.styles,
                            self.excluded_layout_nodes,
                        )?;
                        continue;
                    }
                    if self.is_line_break(element) {
                        self.push_line_break(handle.id(), ancestors, sources);
                        continue;
                    }
                    if let Some(&is_inline_level) = self.boxes.out_of_flow.get(&handle.id()) {
                        let lifted = self.lifted.entry(span.id()).or_default();
                        lifted.push(handle.id());
                        anchors.push(TextAnchor {
                            node: handle.id(),
                            paragraph: None,
                            preceding: sources.len(),
                            inline_ancestors: ancestors,
                            is_inline_level,
                            style: paragraph_style.clone(),
                        });
                        continue;
                    }
                    if self.boxes.atomic.contains(&handle.id()) {
                        let lifted = self.lifted.entry(span.id()).or_default();
                        lifted.push(handle.id());
                        self.push_box(handle.id(), element, ancestors, sources);
                        continue;
                    }
                    if !self.is_supported_inline(element) {
                        return Err(LayoutError::UnsupportedTextParagraph {
                            node: paragraph_id,
                            reason: "inline subtree는 지원하는 인라인 HTML 요소와 text만 포함할 수 있습니다",
                        });
                    }
                    if ancestors.len() >= MAX_INLINE_DEPTH {
                        return Err(LayoutError::UnsupportedTextParagraph {
                            node: paragraph_id,
                            reason: "인라인 요소를 512단계보다 깊게 중첩할 수 없습니다",
                        });
                    }
                    let Some(inline_style) = fixed_inline_box_style(style, self.root_html) else {
                        return Err(LayoutError::UnsupportedTextParagraph {
                            node: paragraph_id,
                            reason: "인라인 요소는 고정된 nonnegative px border/padding만 가질 수 있습니다",
                        });
                    };
                    if !inline_style_is_empty(inline_style) {
                        self.inline_styles.insert(handle.id(), inline_style);
                    }
                    self.inline_nodes.insert(handle.id());
                    let mut next_ancestors = ancestors;
                    next_ancestors.push(handle.id());
                    if self.root_html && self.has_no_inline_content(handle) {
                        // 글이 없어도 여백과 배경, 줄 높이가 있다.
                        sources.push(TextSource {
                            node: handle.id(),
                            inline_ancestors: next_ancestors.clone(),
                            text: String::new(),
                            is_line_break: false,
                        });
                    }
                    let children = self
                        .snapshot
                        .children(handle)
                        .ok_or(LayoutError::InvalidHostDocumentRoot(handle.id()))?;
                    for child in children.collect::<Vec<_>>().into_iter().rev() {
                        pending.push((child, next_ancestors.clone()));
                    }
                }
            }
        }
        Ok(())
    }

    /// 인라인 요소의 바로 아래에 글이나 요소, 글 사이의 상자가 없는지 여부입니다.
    fn has_no_inline_content(&self, handle: HostNodeHandle) -> bool {
        let mut children = self.snapshot.children(handle).into_iter().flatten();
        !children.any(|child| {
            let is_shown = |id: NodeId| {
                let style = self.styles.get(&id);
                style.is_some_and(|style| style.display != LayoutDisplay::None)
                    && !self.boxes.out_of_flow.contains_key(&id)
            };
            match self.snapshot.node(child).map(|node| node.kind()) {
                Some(HostNodeKind::Text(text)) => !text.code_units().is_empty(),
                Some(HostNodeKind::Element(_)) => is_shown(child.id()),
                _ => false,
            }
        })
    }

    /// 기본 HTML의 `br`입니다. 숨기지 않았으면 `display`와 관계없이 줄을 바꿉니다.
    fn is_line_break(&self, element: &HostElement) -> bool {
        self.root_html && element.is_html_line_break()
    }

    /// 글 사이의 상자는 문단에서 한 글자로 놓습니다. 크기는 배치할 때 정합니다.
    fn push_box(
        &mut self,
        node: NodeId,
        element: &HostElement,
        inline_ancestors: Vec<NodeId>,
        sources: &mut Vec<TextSource>,
    ) {
        if element.local_name() == "button" {
            self.buttons.insert(node);
        }
        sources.push(TextSource {
            node,
            inline_ancestors,
            text: BOX_CHARACTER.to_string(),
            is_line_break: false,
        });
    }

    /// 줄바꿈에는 자신의 스타일이 아니라 부모의 글꼴과 줄 높이를 씁니다.
    fn push_line_break(
        &mut self,
        node: NodeId,
        inline_ancestors: Vec<NodeId>,
        sources: &mut Vec<TextSource>,
    ) {
        self.inline_nodes.insert(node);
        sources.push(TextSource {
            node,
            inline_ancestors,
            text: "\n".to_owned(),
            is_line_break: true,
        });
    }

    fn push_text(
        &mut self,
        handle: HostNodeHandle,
        ancestors: Vec<NodeId>,
        sources: &mut Vec<TextSource>,
    ) -> Result<(), LayoutError> {
        let node = self
            .snapshot
            .node(handle)
            .ok_or(LayoutError::InvalidHostDocumentRoot(handle.id()))?;
        let HostNodeKind::Text(data) = node.kind() else {
            return Err(LayoutError::UnsupportedTextNode(handle.id()));
        };
        if !self.text_source_nodes.insert(handle.id()) {
            return Err(LayoutError::DuplicateTextParagraph(handle.id()));
        }
        let text = String::from_utf16(data.code_units())
            .map_err(|_| LayoutError::InvalidTextEncoding(handle.id()))?;
        if !text.is_empty() {
            sources.push(TextSource {
                is_line_break: false,
                node: handle.id(),
                inline_ancestors: ancestors,
                text,
            });
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn push_anonymous_paragraph(
    items: &mut Vec<TextFlowItem>,
    owner: NodeId,
    style: &ParagraphStyle,
    sources: &mut Vec<TextSource>,
    anchors: &mut Vec<TextAnchor>,
    boxes: &HostInlineBoxes,
    inline_styles: &BTreeMap<NodeId, InlineBoxStyle>,
    inline_run_styles: &BTreeMap<NodeId, InlineRunStyle>,
) {
    let mut style = style.clone();
    if items
        .iter()
        .any(|item| !matches!(item, TextFlowItem::OutOfFlow(_)))
    {
        // 들여쓰기는 블록의 첫 줄에만 적용한다. 블록 자식 뒤의 글자는 첫 줄이 아니다.
        style.text_indent = 0.0;
        style.text_indent_percent = 0.0;
    }
    let paragraph = (!sources.is_empty()).then_some(items.len());
    let mut anchors = std::mem::take(anchors);
    for anchor in &mut anchors {
        anchor.paragraph = paragraph;
    }
    if sources.is_empty() {
        items.extend(anchors.into_iter().map(TextFlowItem::OutOfFlow));
        return;
    }
    let mut sources = std::mem::take(sources);
    continue_after_breaks(&mut sources, &mut anchors);
    let owners = sources
        .iter()
        .flat_map(|source| source.inline_ancestors.iter().copied())
        .collect::<BTreeSet<_>>();
    let atomic = sources.iter().map(|source| source.node);
    let atomic: BTreeMap<_, _> = atomic
        .filter(|node| boxes.atomic.contains(node))
        .map(|node| (node, ParagraphBoxSize::default()))
        .collect();
    let is_inside = |node: &NodeId| owners.contains(node) || atomic.contains_key(node);
    let VerticalAligns { aligns, boxed } = &boxes.vertical_aligns;
    let aligns = aligns.iter().filter(|(node, _)| is_inside(node));
    let boxed = boxed.iter().filter(|node| is_inside(node));
    let mut paragraph = ParagraphInput {
        node: owner,
        vertical_aligns: VerticalAligns {
            aligns: aligns.map(|(&node, &align)| (node, align)).collect(),
            boxed: boxed.copied().collect(),
        },
        sources,
        style,
        inline_styles: inline_styles
            .iter()
            .filter(|(node, _)| owners.contains(node))
            .map(|(&node, &style)| (node, style))
            .collect(),
        inline_run_styles: inline_run_styles
            .iter()
            .filter(|(node, _)| is_inside(node))
            .map(|(&node, style)| (node, style.clone()))
            .collect(),
        boxes: atomic,
    };
    break_before_edges(&mut paragraph, &mut anchors);
    items.push(TextFlowItem::Paragraph(paragraph));
    items.extend(anchors.into_iter().map(TextFlowItem::OutOfFlow));
}

/// 요소의 글이 줄바꿈으로 끝나고 흐름을 벗어난 상자가 뒤따르면, 요소는 다음 줄에서도 한 자리를 차지합니다. 그 자리에 글이
/// 없는 요소를 넣어 줄 높이와 요소의 조각에 반영합니다.
fn continue_after_breaks(sources: &mut Vec<TextSource>, anchors: &mut [TextAnchor]) {
    for index in 0..anchors.len() {
        let at = anchors[index].preceding;
        let Some(&outer) = anchors[index].inline_ancestors.last() else {
            continue;
        };
        let is_inside = |source: &TextSource| source.inline_ancestors.contains(&outer);
        let is_after_break = sources[..at]
            .last()
            .is_some_and(|source| source.is_line_break && is_inside(source));
        if !is_after_break || sources[at..].iter().any(is_inside) {
            continue;
        }
        sources.insert(
            at,
            TextSource {
                node: outer,
                inline_ancestors: anchors[index].inline_ancestors.clone(),
                text: String::new(),
                is_line_break: false,
            },
        );
        for later in &mut anchors[index + 1..] {
            later.preceding += usize::from(later.preceding > at);
        }
    }
}

/// 글이 흐름을 벗어난 상자로 끝나고 뒤에 요소의 여백만 남으면, Chrome은 줄을 넘친 여백을 상자가 있던 자리에서 다음 줄로
/// 보냅니다. 여백의 뒤가 문단의 끝이거나 글 사이의 상자일 때만 그렇게 합니다. 같은 자리에서 나누도록 크기가 없는 상자를
/// 넣습니다.
fn break_before_edges(paragraph: &mut ParagraphInput, anchors: &mut [TextAnchor]) {
    for index in 0..anchors.len() {
        let TextAnchor {
            node,
            preceding: at,
            ..
        } = anchors[index];
        let owners = &anchors[index].inline_ancestors;
        let sources = &paragraph.sources;
        let follows_word = at.checked_sub(1).is_some_and(|before| {
            let last = sources[before].text.chars().next_back();
            last.is_some_and(|last| !last.is_whitespace())
        });
        if !follows_word {
            continue;
        }
        let rest = &sources[at..];
        let is_blank = |source: &TextSource| source.text.trim_ascii().is_empty();
        let ends = rest
            .iter()
            .all(|source| is_blank(source) && !source.is_line_break);
        let next = rest.iter().position(|source| !source.text.is_empty());
        let next = next.unwrap_or(rest.len());
        let meets_box = rest
            .get(next)
            .and_then(|source| paragraph.boxes.get(&source.node))
            .is_some_and(|size| !size.is_break);
        if !ends && !meets_box {
            continue;
        }
        // 상자와 다음 글 사이에서 끝나는 요소의 닫는 여백과, 그 사이에 있는 글이 없는 요소의 여백
        let is_rtl = paragraph.style.direction == spinon_text_layout::TextDirection::Rtl;
        let style = |node: &NodeId| paragraph.inline_styles.get(node);
        let closed = owners.iter().filter(|node| {
            !rest
                .iter()
                .any(|source| source.inline_ancestors.contains(node))
        });
        let closed = closed.filter_map(style).map(|style| match is_rtl {
            true => style.left_edge(),
            false => style.right_edge(),
        });
        let empties = rest[..next].iter().filter_map(|source| style(&source.node));
        let empties = empties.map(|style| style.left_edge() + style.right_edge());
        let width: f32 = closed.chain(empties).sum();
        if width <= 0.0 {
            continue;
        }
        let source = TextSource {
            node,
            inline_ancestors: owners.clone(),
            text: BOX_CHARACTER.to_string(),
            is_line_break: false,
        };
        paragraph.sources.insert(at, source);
        let size = ParagraphBoxSize {
            is_break: true,
            ..Default::default()
        };
        paragraph.boxes.insert(node, size);
        for later in &mut anchors[index + 1..] {
            later.preceding += usize::from(later.preceding > at);
        }
    }
}

/// 가로로 쓰는 기본 HTML에서는 인라인 요소의 위아래 여백이 배치에 영향을 주지 않습니다.
fn fixed_inline_box_style(style: LayoutStyle, root_html: bool) -> Option<InlineBoxStyle> {
    let margin = style.margin;
    if style.display != LayoutDisplay::Inline
        || !root_html
            && ![margin.top, margin.right, margin.bottom, margin.left]
                .into_iter()
                .all(zero_or_auto)
    {
        return None;
    }
    let border = style.border;
    if [border.top, border.right, border.bottom, border.left]
        .into_iter()
        .any(|edge| !edge.is_finite() || edge < 0.0)
    {
        return None;
    }
    let padding = style.padding;
    let edges = InlineEdges {
        top: fixed_nonnegative_px(padding.top)?,
        right: fixed_nonnegative_px(padding.right)?,
        bottom: fixed_nonnegative_px(padding.bottom)?,
        left: fixed_nonnegative_px(padding.left)?,
    };
    let inline = InlineBoxStyle {
        border: InlineEdges {
            top: normalize_zero(border.top),
            right: normalize_zero(border.right),
            bottom: normalize_zero(border.bottom),
            left: normalize_zero(border.left),
        },
        padding: edges,
        margin_left: fixed_margin(margin.left)?,
        margin_right: fixed_margin(margin.right)?,
        // 기본 HTML이 아닌 화면은 요소의 방향을 따로 받지 않는다.
        direction: match root_html {
            true if style.direction == TextDirection::Rtl => TextParagraphDirection::Rtl,
            true => TextParagraphDirection::Ltr,
            false => TextParagraphDirection::Auto,
        },
    };
    let sums = [
        inline.border.left + inline.padding.left + inline.margin_left,
        inline.border.right + inline.padding.right + inline.margin_right,
        inline.border.top + inline.padding.top,
        inline.border.bottom + inline.padding.bottom,
    ];
    sums.into_iter().all(f32::is_finite).then_some(inline)
}

fn zero_or_auto(value: LayoutLengthPercentage) -> bool {
    match value {
        LayoutLengthPercentage::Auto => true,
        LayoutLengthPercentage::LengthPx(value) => value == 0.0,
        LayoutLengthPercentage::Percentage(_) | LayoutLengthPercentage::Calc(_) => false,
    }
}

fn fixed_margin(value: LayoutLengthPercentage) -> Option<f32> {
    match value {
        LayoutLengthPercentage::Auto => Some(0.0),
        LayoutLengthPercentage::LengthPx(value) => value.is_finite().then(|| normalize_zero(value)),
        LayoutLengthPercentage::Percentage(_) | LayoutLengthPercentage::Calc(_) => None,
    }
}

fn fixed_nonnegative_px(value: LayoutLengthPercentage) -> Option<f32> {
    match value {
        LayoutLengthPercentage::LengthPx(value) if value.is_finite() && value >= 0.0 => {
            Some(normalize_zero(value))
        }
        LayoutLengthPercentage::Auto
        | LayoutLengthPercentage::LengthPx(_)
        | LayoutLengthPercentage::Percentage(_)
        | LayoutLengthPercentage::Calc(_) => None,
    }
}

fn normalize_zero(value: f32) -> f32 {
    if value == 0.0 { 0.0 } else { value }
}

fn inline_style_is_empty(style: InlineBoxStyle) -> bool {
    [
        style.border.top,
        style.border.right,
        style.border.bottom,
        style.border.left,
        style.padding.top,
        style.padding.right,
        style.padding.bottom,
        style.padding.left,
        style.margin_left,
        style.margin_right,
    ]
    .into_iter()
    .all(|edge| edge == 0.0)
}
