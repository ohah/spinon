use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

use spinon_core::NodeId as SpinonNodeId;
use spinon_text_layout::{
    ParagraphInput, TextIntrinsicInlineSizes, TextIntrinsicLogicalSizes, TextLayoutEngine,
    TextLayoutSnapshot,
};
use taffy::{
    AvailableSpace, BlockContext, Cache, CacheTree, CoreStyle, DetailedLayoutInfo, Display, Layout,
    LayoutBlockContainer, LayoutContainingBlock, LayoutFlexboxContainer,
    LayoutInput as TaffyLayoutInput, LayoutOutput as TaffyLayoutOutput, LayoutPartialTree,
    MaybeResolve, NodeId as TaffyNodeId, Point, RequestedAxis, RunMode, Size, SizingMode,
    TraversePartialTree, compute_block_layout, compute_cached_layout, compute_flexbox_layout,
    compute_grid_layout, compute_hidden_layout, compute_leaf_layout, compute_oof_layout,
    compute_root_layout, compute_with_preferred_ratio,
};

use self::intrinsic_measurements::GridItemIntrinsicMetadata;
use self::replaced_sizing::{ReplacedSizingInput, resolve_used_size};
use crate::{
    LayoutCalcId, LayoutCssMathValue, LayoutError, LayoutInput, LayoutIntrinsicMeasurementSource,
    LayoutPosition, LayoutStyle, PositionedContainingBlockOwner, RootSizingPolicy, TextFlowItem,
    TextParagraphInput,
    compact_taffy_style::CompactTaffyStyle,
    grid_placement::normalize_grid_layout,
    intrinsic_size::IntrinsicInputs,
    positioning::collect_positioned_owners,
    taffy_style::{PositionMode, to_taffy_style, viewport_block_containing_style},
};

mod flex_text;
#[path = "calc_tree/grid.rs"]
mod grid;
mod grid_baseline;
mod inline_boxes;
mod inline_containers;
mod inline_relative;
#[path = "calc_tree/intrinsic_measurements.rs"]
mod intrinsic_measurements;
#[path = "calc_tree/out_of_flow.rs"]
mod out_of_flow;
pub(crate) mod partial;
#[path = "calc_tree/replaced_sizing.rs"]
mod replaced_sizing;
#[path = "calc_tree/text.rs"]
mod text;
mod text_width;

#[cfg(test)]
pub(crate) use self::intrinsic_measurements::{
    fail_next_grid_item_intrinsic_input_reservation, fail_next_intrinsic_measurement_reservation,
};

/// Taffy stores calc handles in the low three tag bits, so every owner is eight-byte aligned.
#[repr(align(8))]
struct CalcOwner {
    value: LayoutCssMathValue,
    image_dimension: bool,
}

struct Node {
    spinon_node: Option<SpinonNodeId>,
    flex_paragraph: bool,
    flex_grid: bool,
    /// 트랙의 수를 배치한 뒤에 검사할 Grid인지
    auto_repeat_grid: bool,
    /// `position:relative`로 옮긴 거리
    relative: Point<f32>,
    /// `inline-block` 안에서 바깥 글에 맞추는 줄의 자리입니다. 글 사이에 상자가 있을 때만 구합니다.
    line_y: Option<f32>,
    children: Vec<TaffyNodeId>,
    style: CompactTaffyStyle,
    replaced_sizing: Option<ReplacedSizingInput>,
    cache: Cache,
    layout: Layout,
    flex_line: u32,
    hoisted_children: Vec<TaffyNodeId>,
    detailed_layout_info: DetailedLayoutInfo<String>,
}

impl Node {
    fn prepare_replaced_item(&mut self, parent: &LayoutStyle) {
        let Some(image) = self.replaced_sizing.as_mut() else {
            return;
        };
        image.grid_item = parent.display == crate::LayoutDisplay::Grid;
        if image.style.aspect_ratio.is_none() {
            return;
        }
        // 부모가 한 축의 크기를 확정하는 경우에는 원래 비율을 대체 요소 측정에만 남긴다.
        // Taffy에서 먼저 비율을 적용하면 Flex 분배 전 높이가 고정되거나 Grid 늘이기가 빠진다.
        let defer = if image.grid_item {
            image.style.align_self == crate::LayoutAlignSelf::Stretch
                && image.style.height == crate::LayoutDimension::Auto
        } else {
            let cross = match parent.flex_direction {
                crate::FlexDirection::Row | crate::FlexDirection::RowReverse => image.style.height,
                crate::FlexDirection::Column | crate::FlexDirection::ColumnReverse => {
                    image.style.width
                }
            };
            cross == crate::LayoutDimension::Auto
        };
        // Taffy는 두 축이 지정된 경우에도 제한을 반대 축에 전이한다.
        // 기본 HTML 이미지만 직접 계산하고 Grid 트랙 측정에는 비율을 남긴다.
        // 계산 결과가 테두리와 안쪽 여백의 합보다 작으면 외곽 크기를 먼저 확정한다.
        let needs_border_box = image.root_html_image
            && image.style.box_sizing == crate::LayoutBoxSizing::BorderBox
            && [image.style.width, image.style.height]
                .into_iter()
                .any(|axis| matches!(axis, crate::LayoutDimension::Calc(_)));
        if defer || image.has_html_size_limits || needs_border_box {
            self.style.disable_aspect_ratio();
        }
    }

    fn new(
        children: Vec<TaffyNodeId>,
        style: CompactTaffyStyle,
        replaced_sizing: Option<ReplacedSizingInput>,
        order: u32,
        spinon_node: Option<SpinonNodeId>,
    ) -> Self {
        Self {
            spinon_node,
            flex_paragraph: false,
            flex_grid: false,
            auto_repeat_grid: false,
            relative: Point::ZERO,
            line_y: None,
            children,
            style,
            replaced_sizing,
            cache: Cache::new(),
            layout: Layout::with_order(order),
            flex_line: 0,
            hoisted_children: Vec::new(),
            detailed_layout_info: DetailedLayoutInfo::None,
        }
    }
}

/// Taffy 0.15.0의 공개 고수준 tree resolver는 calc를 0으로 반환합니다.
/// 이 tree는 동일한 Taffy Flex·Block 알고리즘을 사용하면서 owned expression만 해석합니다.
pub(super) struct CalcLayoutTree {
    nodes: Vec<Node>,
    partial: Option<Box<partial::Pass>>,
    grid_lines: grid_baseline::GridLines,
    pub(super) baseline_paths: Vec<bool>,
    pub(super) engine_ids: BTreeMap<SpinonNodeId, TaffyNodeId>,
    layout_children: BTreeMap<SpinonNodeId, Vec<SpinonNodeId>>,
    viewport_children: Vec<SpinonNodeId>,
    viewport_root: Option<TaffyNodeId>,
    calc_values: HashMap<*const (), Arc<CalcOwner>>,
    calc_error: RefCell<Option<LayoutError>>,
    text_layout_engine: Option<RefCell<TextLayoutEngine>>,
    text_paragraphs: HashMap<TaffyNodeId, ParagraphInput>,
    text_flow_nodes: BTreeMap<SpinonNodeId, Vec<(usize, TaffyNodeId)>>,
    /// 글 사이에 놓은 상자마다 그 상자가 든 문단입니다. 기본 HTML에서만 씁니다.
    box_paragraphs: HashMap<TaffyNodeId, TaffyNodeId>,
    /// 글 사이에 놓은 `button`입니다.
    inline_buttons: HashSet<TaffyNodeId>,
    /// 블록마다, 그 안의 글 사이에서 흐름을 벗어난 상자입니다. 기본 HTML에서만 씁니다.
    anchored_boxes: HashMap<TaffyNodeId, Vec<out_of_flow::AnchoredBox>>,
    /// 문단마다 `position:relative`로 옮긴 인라인 요소입니다. 기본 HTML에서만 씁니다.
    moved_inlines: HashMap<TaffyNodeId, inline_relative::MovedInlines>,
    /// 절대 위치 상자의 기준이 되는 인라인 요소입니다. 기본 HTML에서만 씁니다.
    inline_containers: inline_containers::InlineContainers,
    /// 절대 위치 상자의 기준 상자를 Taffy가 찾습니다.
    native_positions: bool,
    text_layouts: RefCell<HashMap<TaffyNodeId, BTreeMap<u32, TextLayoutSnapshot>>>,
    text_intrinsic_layouts: RefCell<HashMap<TaffyNodeId, TextIntrinsicInlineSizes>>,
    text_intrinsic_logical_layouts: RefCell<HashMap<TaffyNodeId, TextIntrinsicLogicalSizes>>,
    grid_item_intrinsic_metadata: BTreeMap<SpinonNodeId, GridItemIntrinsicMetadata>,
    record_intrinsic_measurements: bool,
    intrinsic_measurements: RefCell<Vec<crate::LayoutIntrinsicMeasurement>>,
}

impl CalcLayoutTree {
    pub(super) fn new(
        input: &LayoutInput,
        index: &BTreeMap<SpinonNodeId, usize>,
        postorder: &[SpinonNodeId],
        intrinsic: IntrinsicInputs<'_>,
        text_layout_engine: Option<&TextLayoutEngine>,
    ) -> Result<Self, LayoutError> {
        Self::new_with_inset_mode(
            input,
            index,
            postorder,
            intrinsic,
            false,
            text_layout_engine,
        )
    }

    pub(super) fn new_flow_only(
        input: &LayoutInput,
        index: &BTreeMap<SpinonNodeId, usize>,
        postorder: &[SpinonNodeId],
        intrinsic: IntrinsicInputs<'_>,
        text_layout_engine: Option<&TextLayoutEngine>,
    ) -> Result<Self, LayoutError> {
        Self::new_with_inset_mode(input, index, postorder, intrinsic, true, text_layout_engine)
    }

    fn new_with_inset_mode(
        input: &LayoutInput,
        index: &BTreeMap<SpinonNodeId, usize>,
        postorder: &[SpinonNodeId],
        intrinsic: IntrinsicInputs<'_>,
        flow_only: bool,
        text_layout_engine: Option<&TextLayoutEngine>,
    ) -> Result<Self, LayoutError> {
        let text_layout_engine = text_layout_engine.cloned().map(RefCell::new);
        let text_intrinsic_layouts = RefCell::new(HashMap::new());
        let mut calc_owners = BTreeMap::<LayoutCalcId, Arc<CalcOwner>>::new();
        for value in &input.css_math {
            use crate::LayoutCssMathProperty::{
                Height, MaxHeight, MaxWidth, MinHeight, MinWidth, Width,
            };
            let image_dimension = matches!(
                value.property,
                Width | Height | MinWidth | MinHeight | MaxWidth | MaxHeight
            ) && intrinsic.decoded_image(value.node_id);
            calc_owners.insert(
                value.id,
                Arc::new(CalcOwner {
                    value: value.clone(),
                    image_dimension,
                }),
            );
        }
        let calc_handles = calc_owners
            .iter()
            .map(|(id, owner)| (*id, Arc::as_ptr(owner).cast::<()>()))
            .collect::<BTreeMap<_, _>>();
        let calc_values = calc_handles
            .iter()
            .map(|(id, pointer)| (*pointer, Arc::clone(&calc_owners[id])))
            .collect::<HashMap<_, _>>();

        let mut engine_ids = BTreeMap::new();
        for (position, external_id) in postorder.iter().copied().enumerate() {
            u32::try_from(position).map_err(|_| LayoutError::TooManyNodes)?;
            let engine_id = TaffyNodeId::from(position);
            if usize::from(engine_id) != position {
                return Err(LayoutError::TooManyNodes);
            }
            engine_ids.insert(external_id, engine_id);
        }
        let mut next_synthetic_position = postorder.len();
        let mut text_paragraphs = HashMap::new();
        let mut text_flow_nodes = BTreeMap::new();
        let mut synthetic_paragraph_styles = Vec::new();
        for (&owner, text_input) in &input.text_paragraphs {
            let paragraphs = match text_input {
                // 블록의 내용 정렬은 자식을 옮긴다. 글자만 있으면 옮길 문단을 자식으로 둔다.
                // 인라인 요소를 옮긴 거리의 백분율은 블록의 안쪽 크기에서 구하므로 이때도 자식으로 둔다.
                TextParagraphInput::Paragraph(paragraph)
                    if aligns_block_content(&input.nodes[index[&owner]].style)
                        || inline_relative::has_moved(input, paragraph) =>
                {
                    vec![(0, paragraph)]
                }
                TextParagraphInput::Paragraph(paragraph)
                | TextParagraphInput::AnonymousGridText { paragraph, .. } => {
                    text_paragraphs.insert(engine_ids[&owner], paragraph.clone());
                    continue;
                }
                TextParagraphInput::Flow(flow) => flow
                    .items
                    .iter()
                    .enumerate()
                    .filter_map(|(item_index, item)| match item {
                        TextFlowItem::Paragraph(paragraph) => Some((item_index, paragraph)),
                        TextFlowItem::Block(_) | TextFlowItem::OutOfFlow(_) => None,
                    })
                    .collect(),
            };
            let mut flow_nodes = Vec::with_capacity(paragraphs.len());
            for (item_index, paragraph) in paragraphs {
                let engine_id = checked_taffy_id(next_synthetic_position)?;
                let order = u32::try_from(next_synthetic_position)
                    .map_err(|_| LayoutError::TooManyNodes)?;
                next_synthetic_position = next_synthetic_position
                    .checked_add(1)
                    .ok_or(LayoutError::TooManyNodes)?;
                text_paragraphs.insert(engine_id, paragraph.clone());
                synthetic_paragraph_styles.push((engine_id, owner, order));
                flow_nodes.push((item_index, engine_id));
            }
            text_flow_nodes.insert(owner, flow_nodes);
        }

        let mut layout_children = input
            .nodes
            .iter()
            .map(|node| (node.id, node.children.clone()))
            .collect::<BTreeMap<_, _>>();
        let normalized_grid = normalize_grid_layout(input, index)?;
        let mut viewport_children = Vec::new();
        let native_positions = intrinsic.is_root_html();
        if !flow_only && !native_positions {
            reparent_out_of_flow_children(
                input,
                index,
                postorder,
                &mut layout_children,
                &mut viewport_children,
            )?;
        }
        let grid_item_intrinsic_metadata =
            self::intrinsic_measurements::grid_item_metadata(input, index, flow_only);

        let mut anchored_boxes = HashMap::<_, Vec<_>>::new();
        let mut nodes: Vec<Node> = Vec::with_capacity(next_synthetic_position + 1);
        for (position, external_id) in postorder.iter().copied().enumerate() {
            let source = &input.nodes[index[&external_id]];
            let mut children = Vec::new();
            if let Some(TextParagraphInput::Flow(flow)) = input.text_paragraphs.get(&external_id) {
                for (item_index, item) in flow.items.iter().enumerate() {
                    match item {
                        TextFlowItem::Paragraph(_) => {
                            let Some((_, engine_id)) = text_flow_nodes[&external_id]
                                .iter()
                                .find(|(flow_item_index, _)| *flow_item_index == item_index)
                            else {
                                return Err(LayoutError::UnsupportedTextParagraph {
                                    node: external_id,
                                    reason: "anonymous paragraph의 합성 Taffy node가 없습니다",
                                });
                            };
                            children.push(*engine_id);
                        }
                        TextFlowItem::Block(child) => children.push(engine_ids[child]),
                        TextFlowItem::OutOfFlow(anchor) => {
                            let child = engine_ids[&anchor.node];
                            children.push(child);
                            let mut paragraphs = text_flow_nodes[&external_id].iter();
                            let paragraph =
                                paragraphs.find(|(index, _)| Some(*index) == anchor.paragraph);
                            let boxes = anchored_boxes.entry(engine_ids[&external_id]);
                            boxes.or_default().push(out_of_flow::AnchoredBox {
                                child,
                                paragraph: paragraph.map(|(_, id)| *id),
                                anchor: anchor.clone(),
                            });
                        }
                    }
                }
            } else {
                if let Some(paragraphs) = text_flow_nodes.get(&external_id) {
                    children.extend(paragraphs.iter().map(|(_, engine_id)| *engine_id));
                }
                children.extend(
                    layout_children[&external_id]
                        .iter()
                        .map(|child| engine_ids[child]),
                );
            }
            if matches!(
                source.style.display,
                crate::LayoutDisplay::Flex | crate::LayoutDisplay::Grid
            ) && !matches!(
                input.text_paragraphs.get(&external_id),
                Some(TextParagraphInput::Flow(_))
            ) {
                // CSS order 값이 같으면 원본 순서를 유지하도록 안정 정렬합니다. 기본 HTML의 절대 위치
                // 자식은 CSS대로 order를 0으로 보고 그리는 순서를 정합니다.
                children.sort_by_key(|child| {
                    let child_id = postorder[usize::from(*child)];
                    let position = CoreStyle::position(&nodes[usize::from(*child)].style);
                    if native_positions && position.is_out_of_flow() {
                        0
                    } else {
                        input.nodes[index[&child_id]].style.order
                    }
                });
            }
            let positioning = input
                .positioning
                .get(&external_id)
                .copied()
                .unwrap_or_default();
            if matches!(
                source.style.display,
                crate::LayoutDisplay::Grid | crate::LayoutDisplay::Flex
            ) {
                for &child in &children {
                    let item = &mut nodes[usize::from(child)];
                    item.prepare_replaced_item(&source.style);
                }
            }
            let replaced_sizing = intrinsic
                .snapshot()
                .and_then(|snapshot| snapshot.sizes().get(&external_id).copied())
                .map(|natural| {
                    ReplacedSizingInput::new(
                        external_id,
                        source.style,
                        natural,
                        matches!(intrinsic, IntrinsicInputs::RootHtml(_)),
                    )
                });
            let style = to_taffy_style(
                external_id,
                source.style,
                replaced_sizing.is_some(),
                positioning,
                PositionMode::new(native_positions, flow_only),
                &calc_handles,
                crate::taffy_style::GridTaffyStyleInput {
                    container: input.grid_containers.get(&external_id),
                    expanded_rows: normalized_grid
                        .expanded_rows
                        .get(&external_id)
                        .map(Vec::as_slice),
                    expanded_columns: normalized_grid
                        .expanded_columns
                        .get(&external_id)
                        .map(Vec::as_slice),
                    item: normalized_grid.item_placements.get(&external_id),
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_cyclic_percentage_auto_repeat: input
                        .grid_containers
                        .get(&external_id)
                        .is_some_and(|container| {
                            crate::grid::fixture_cyclic_percentage_auto_repeat_trace_scene(
                                input, source, container,
                            )
                        }),
                },
            )?;
            let order = u32::try_from(position).map_err(|_| LayoutError::TooManyNodes)?;
            let mut node = Node::new(children, style, replaced_sizing, order, Some(external_id));
            node.auto_repeat_grid = input
                .grid_containers
                .get(&external_id)
                .is_some_and(crate::grid::repeats_automatically);
            nodes.push(node);
        }

        let mut box_paragraphs = HashMap::new();
        let flows = input.text_paragraphs.values();
        let flows = flows.filter_map(|text| match text {
            TextParagraphInput::Flow(flow) => Some(flow),
            _ => None,
        });
        let inline_buttons = flows.flat_map(|flow| &flow.buttons);
        let inline_buttons = inline_buttons.map(|id| engine_ids[id]).collect();
        for (engine_id, owner, order) in synthetic_paragraph_styles {
            let style = to_taffy_style(
                owner,
                LayoutStyle {
                    display: crate::LayoutDisplay::Block,
                    ..LayoutStyle::default()
                },
                false,
                crate::LayoutPositioning::default(),
                PositionMode::new(native_positions, flow_only),
                &calc_handles,
                crate::taffy_style::GridTaffyStyleInput {
                    container: None,
                    expanded_rows: None,
                    expanded_columns: None,
                    item: None,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_cyclic_percentage_auto_repeat: false,
                },
            )?;
            if usize::from(engine_id) != nodes.len() {
                return Err(LayoutError::TooManyNodes);
            }
            let paragraph = &text_paragraphs[&engine_id];
            let sources = paragraph.sources.iter();
            let boxes = sources.filter(|source| {
                let size = paragraph.boxes.get(&source.node);
                size.is_some_and(|size| !size.is_break)
            });
            let boxes: Vec<_> = boxes.map(|source| engine_ids[&source.node]).collect();
            box_paragraphs.extend(boxes.iter().map(|&item| (item, engine_id)));
            nodes.push(Node::new(boxes, style, None, order, Some(paragraph.node)));
        }

        let needs_viewport_containing_block = !native_positions
            && (input.root_sizing == RootSizingPolicy::BlockFormatting
                || input
                    .positioning
                    .get(&input.root)
                    .is_some_and(|positioning| positioning.position == LayoutPosition::Relative)
                || !viewport_children.is_empty());
        let viewport_root = if needs_viewport_containing_block {
            let position = nodes.len();
            let engine_id = checked_taffy_id(position)?;
            let order = u32::try_from(position).map_err(|_| LayoutError::TooManyNodes)?;
            let mut root_children = Vec::with_capacity(viewport_children.len() + 1);
            root_children.push(engine_ids[&input.root]);
            root_children.extend(viewport_children.iter().map(|id| engine_ids[id]));
            nodes.push(Node::new(
                root_children,
                viewport_block_containing_style(input.viewport),
                None,
                order,
                None,
            ));
            Some(engine_id)
        } else {
            None
        };

        let moved_inlines = inline_relative::collect(input, &text_paragraphs, &calc_handles)?;
        let inline_containers = if native_positions {
            inline_containers::InlineContainers::collect(input, &text_paragraphs, &anchored_boxes)
        } else {
            Default::default()
        };
        let mut tree = Self {
            nodes,
            partial: None,
            grid_lines: grid_baseline::GridLines::default(),
            baseline_paths: Vec::new(),
            engine_ids,
            layout_children,
            viewport_children,
            viewport_root,
            calc_values,
            calc_error: RefCell::new(None),
            text_layout_engine,
            text_paragraphs,
            text_flow_nodes,
            box_paragraphs,
            inline_buttons,
            anchored_boxes,
            moved_inlines,
            inline_containers,
            native_positions,
            text_layouts: RefCell::new(HashMap::new()),
            text_intrinsic_layouts,
            text_intrinsic_logical_layouts: RefCell::new(HashMap::new()),
            grid_item_intrinsic_metadata,
            record_intrinsic_measurements: !flow_only,
            intrinsic_measurements: RefCell::new(Vec::new()),
        };
        tree.baseline_paths = crate::flex_baseline::baseline_paths(input, index, postorder, &tree);
        if !tree.text_paragraphs.is_empty() || !input.grid_containers.is_empty() {
            flex_text::mark_paragraphs(
                &mut tree.nodes,
                &tree.text_paragraphs,
                &mut tree.grid_lines,
                |node| tree.baseline_paths[index[&node]],
                |node| crate::grid::is_css_grid(input, node),
            );
        }
        Ok(tree)
    }

    pub(super) fn engine_id(&self, id: SpinonNodeId) -> TaffyNodeId {
        self.engine_ids[&id]
    }

    pub(super) fn root_engine_id(&self, id: SpinonNodeId) -> TaffyNodeId {
        self.viewport_root.unwrap_or_else(|| self.engine_id(id))
    }

    pub(super) fn layout_children(&self, id: SpinonNodeId) -> &[SpinonNodeId] {
        &self.layout_children[&id]
    }

    pub(super) fn root_children(&self, id: SpinonNodeId) -> Vec<SpinonNodeId> {
        if self.viewport_root.is_some() {
            let mut children = Vec::with_capacity(self.viewport_children.len() + 1);
            children.push(id);
            children.extend(self.viewport_children.iter().copied());
            children
        } else {
            vec![id]
        }
    }

    pub(super) fn compute_layout(&mut self, root: TaffyNodeId, available: Size<AvailableSpace>) {
        compute_root_layout(self, root, available);
    }

    pub(super) fn take_calc_error(&mut self) -> Option<LayoutError> {
        self.calc_error.get_mut().take()
    }

    /// 상자의 왼쪽 위에서 잰, Grid의 행과 열이 차지한 왼쪽, 위, 오른쪽, 아래 끝입니다.
    pub(super) fn grid_area(&self, id: SpinonNodeId) -> Option<[f32; 4]> {
        let node = self.node(self.engine_id(id));
        let DetailedLayoutInfo::Grid(info) = &node.detailed_layout_info else {
            return None;
        };
        let ends = |tracks: &taffy::DetailedGridTracksInfo<String>| {
            // 행이나 열이 하나도 없는 축에는 선만 하나 있다.
            let line = tracks.empty_axis_line.map(|line| [line; 2]);
            let (first, last) = (tracks.positions.first(), tracks.positions.last());
            // 오른쪽에서 왼쪽으로 쓰면 첫 열이 가장 오른쪽에 있다.
            let ends = first.zip(last);
            let ends =
                ends.map(|(first, last)| [first.start.min(last.start), first.end.max(last.end)]);
            ends.or(line)
        };
        let ([left, right], [top, bottom]) = (ends(&info.columns)?, ends(&info.rows)?);
        Some([left, top, right, bottom])
    }

    pub(super) fn take_grid_track_sizing_traces(
        &mut self,
    ) -> Result<Vec<crate::LayoutGridTrackSizingTrace>, LayoutError> {
        let mut traces = Vec::new();
        for node_index in 0..self.nodes.len() {
            let (Some(spinon_node), detailed_info) = ({
                let node = &mut self.nodes[node_index];
                (
                    node.spinon_node,
                    std::mem::replace(&mut node.detailed_layout_info, DetailedLayoutInfo::None),
                )
            }) else {
                continue;
            };
            let DetailedLayoutInfo::Grid(mut grid_info) = detailed_info else {
                continue;
            };
            let Some(trace) = grid_info.track_sizing_trace.take() else {
                continue;
            };
            match trace.failure {
                Some(taffy::GridTrackSizingTraceFailure::Allocation) => {
                    return Err(LayoutError::GridTrackSizingTraceAllocationFailure {
                        node: spinon_node,
                    });
                }
                Some(taffy::GridTrackSizingTraceFailure::TraceLimitExceeded) => {
                    // Track sizing has already produced the layout. A bounded diagnostic trace
                    // may be omitted without making the computed frames unusable.
                    continue;
                }
                None => {}
            }

            traces.try_reserve(1).map_err(|_| {
                LayoutError::GridTrackSizingTraceAllocationFailure { node: spinon_node }
            })?;
            let mut passes = Vec::new();
            passes.try_reserve_exact(trace.passes.len()).map_err(|_| {
                LayoutError::GridTrackSizingTraceAllocationFailure { node: spinon_node }
            })?;
            for pass in trace.passes {
                let mut stages = Vec::new();
                stages.try_reserve_exact(pass.stages.len()).map_err(|_| {
                    LayoutError::GridTrackSizingTraceAllocationFailure { node: spinon_node }
                })?;
                for stage in pass.stages {
                    let mut tracks = Vec::new();
                    tracks.try_reserve_exact(stage.tracks.len()).map_err(|_| {
                        LayoutError::GridTrackSizingTraceAllocationFailure { node: spinon_node }
                    })?;
                    tracks.extend(stage.tracks.into_iter().map(|track| {
                        crate::LayoutGridTrackSizingTrackState {
                            internal_index: track.internal_index,
                            is_gutter: track.is_gutter,
                            is_collapsed: track.is_collapsed,
                            base_size: track.base_size,
                            growth_limit: track.growth_limit,
                            infinitely_growable: track.infinitely_growable,
                        }
                    }));
                    stages.push(crate::LayoutGridTrackSizingStageTrace {
                        stage: match stage.stage {
                            taffy::GridTrackSizingStageKind::Initialize => {
                                crate::LayoutGridTrackSizingStageKind::Initialize
                            }
                            taffy::GridTrackSizingStageKind::IntrinsicItemBatch {
                                span,
                                crosses_flexible_track,
                            } => crate::LayoutGridTrackSizingStageKind::IntrinsicItemBatch {
                                span,
                                crosses_flexible_track,
                            },
                            taffy::GridTrackSizingStageKind::IntrinsicSizingComplete => {
                                crate::LayoutGridTrackSizingStageKind::IntrinsicSizingComplete
                            }
                            taffy::GridTrackSizingStageKind::MaximizeTracks => {
                                crate::LayoutGridTrackSizingStageKind::MaximizeTracks
                            }
                            taffy::GridTrackSizingStageKind::ExpandFlexibleTracks => {
                                crate::LayoutGridTrackSizingStageKind::ExpandFlexibleTracks
                            }
                            taffy::GridTrackSizingStageKind::StretchAutoTracks { applied } => {
                                crate::LayoutGridTrackSizingStageKind::StretchAutoTracks { applied }
                            }
                            taffy::GridTrackSizingStageKind::FixedTrackEarlyReturn => {
                                crate::LayoutGridTrackSizingStageKind::FixedTrackEarlyReturn
                            }
                        },
                        tracks,
                    });
                }
                let mut contributions = Vec::new();
                contributions
                    .try_reserve_exact(pass.contributions.len())
                    .map_err(|_| LayoutError::GridTrackSizingTraceAllocationFailure {
                        node: spinon_node,
                    })?;
                for contribution in pass.contributions {
                    let item = self
                        .nodes
                        .get(usize::from(contribution.item_node))
                        .and_then(|node| node.spinon_node)
                        .ok_or(LayoutError::GridTrackSizingTraceItemMissing {
                            node: spinon_node,
                            item_engine_id: u64::from(contribution.item_node),
                        })?;
                    contributions.push(crate::LayoutGridTrackSizingContributionTrace {
                        item,
                        kind: match contribution.kind {
                            taffy::GridTrackSizingContributionKind::Minimum => {
                                crate::LayoutGridTrackSizingContributionKind::Minimum
                            }
                            taffy::GridTrackSizingContributionKind::MinContent => {
                                crate::LayoutGridTrackSizingContributionKind::MinContent
                            }
                            taffy::GridTrackSizingContributionKind::MaxContent => {
                                crate::LayoutGridTrackSizingContributionKind::MaxContent
                            }
                        },
                        span: contribution.span,
                        crosses_flexible_track: contribution.crosses_flexible_track,
                        value: contribution.value,
                        minimum_source: contribution.minimum_source.map(|source| match source {
                            taffy::GridTrackSizingMinimumContributionSource::PreferredSize {
                                clamped_by_min_or_max,
                                fixed_track_sum,
                                fixed_gutter_sum,
                                fixed_track_limit,
                            } => crate::LayoutGridTrackSizingMinimumContributionSource::PreferredSize {
                                clamped_by_min_or_max,
                                fixed_track_sum,
                                fixed_gutter_sum,
                                fixed_track_limit,
                            },
                            taffy::GridTrackSizingMinimumContributionSource::SizingKeywordUsesMinContent => {
                                crate::LayoutGridTrackSizingMinimumContributionSource::SizingKeywordUsesMinContent
                            }
                            taffy::GridTrackSizingMinimumContributionSource::SpecifiedMinimum => {
                                crate::LayoutGridTrackSizingMinimumContributionSource::SpecifiedMinimum
                            }
                            taffy::GridTrackSizingMinimumContributionSource::OverflowAutomaticMinimum => {
                                crate::LayoutGridTrackSizingMinimumContributionSource::OverflowAutomaticMinimum
                            }
                            taffy::GridTrackSizingMinimumContributionSource::AutomaticMinimum {
                                spans_auto_min_track,
                                spans_multiple_tracks,
                                spans_flexible_max_track,
                                content_based,
                                is_compressible_replaced,
                                fixed_track_sum,
                                fixed_gutter_sum,
                                fixed_track_limit,
                            } => crate::LayoutGridTrackSizingMinimumContributionSource::AutomaticMinimum {
                                spans_auto_min_track,
                                spans_multiple_tracks,
                                spans_flexible_max_track,
                                content_based,
                                is_compressible_replaced,
                                fixed_track_sum,
                                fixed_gutter_sum,
                                fixed_track_limit,
                            },
                        }),
                    });
                }
                passes.push(crate::LayoutGridTrackSizingPassTrace {
                    sequence: pass.sequence,
                    axis: match pass.axis {
                        taffy::geometry::AbstractAxis::Inline => {
                            crate::LayoutGridTrackSizingAxis::Columns
                        }
                        taffy::geometry::AbstractAxis::Block => {
                            crate::LayoutGridTrackSizingAxis::Rows
                        }
                    },
                    stages,
                    contributions,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_phase: pass.fixture_phase.map(|phase| match phase {
                        taffy::compute::detailed_info::GridTrackSizingFixturePhase::IntrinsicMaxContent => {
                            crate::LayoutGridTrackSizingFixturePhase::IntrinsicMaxContent
                        }
                        taffy::compute::detailed_info::GridTrackSizingFixturePhase::FinalDefinite => {
                            crate::LayoutGridTrackSizingFixturePhase::FinalDefinite
                        }
                    }),
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_auto_repeat_count: pass.fixture_auto_repeat_count,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    auto_repeat_count: pass.auto_repeat_count,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    fixture_percentage_basis: pass.fixture_percentage_basis,
                });
            }
            let used_columns = crate::LayoutGridTrackSizingResolvedAxis {
                used_track_list: grid_info.columns.to_track_list_string(1.0),
                explicit_track_count: grid_info.columns.explicit_tracks,
                negative_implicit_track_count: grid_info.columns.negative_implicit_tracks,
                positive_implicit_track_count: grid_info.columns.positive_implicit_tracks,
                collapsed_track_indices: grid_info
                    .columns
                    .collapsed_tracks
                    .iter()
                    .flat_map(|range| range.clone())
                    .collect(),
            };
            let used_rows = crate::LayoutGridTrackSizingResolvedAxis {
                used_track_list: grid_info.rows.to_track_list_string(1.0),
                explicit_track_count: grid_info.rows.explicit_tracks,
                negative_implicit_track_count: grid_info.rows.negative_implicit_tracks,
                positive_implicit_track_count: grid_info.rows.positive_implicit_tracks,
                collapsed_track_indices: grid_info
                    .rows
                    .collapsed_tracks
                    .iter()
                    .flat_map(|range| range.clone())
                    .collect(),
            };
            traces.push(crate::LayoutGridTrackSizingTrace {
                node: spinon_node,
                passes,
                used_columns,
                used_rows,
            });
        }
        Ok(traces)
    }

    pub(super) fn layout(&self, id: TaffyNodeId) -> Option<Layout> {
        self.nodes.get(usize::from(id)).map(|node| node.layout)
    }

    pub(crate) fn layout_for(&self, id: SpinonNodeId) -> Option<Layout> {
        self.layout(self.engine_id(id))
    }

    pub(crate) fn flex_line(&self, id: SpinonNodeId) -> u32 {
        self.node(self.engine_id(id)).flex_line
    }

    fn node(&self, id: TaffyNodeId) -> &Node {
        &self.nodes[usize::from(id)]
    }

    fn node_mut(&mut self, id: TaffyNodeId) -> &mut Node {
        &mut self.nodes[usize::from(id)]
    }

    fn compute_child_layout_with_block_context(
        &mut self,
        node_id: TaffyNodeId,
        inputs: TaffyLayoutInput,
        mut block_context: Option<&mut BlockContext<'_>>,
    ) -> TaffyLayoutOutput {
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return compute_hidden_layout(self, node_id);
        }

        compute_cached_layout(self, node_id, inputs, |tree, node_id, inputs| {
            let display = tree.node(node_id).style.display();
            let has_children = tree.child_count(node_id) > 0;
            // 비율이 있는 상자는 크기를 먼저 재고 마지막에 한 번 배치한다.
            let resolves_height =
                display == Display::Grid || display == Display::Flex && has_children;
            let mut output = compute_with_preferred_ratio(
                tree,
                node_id,
                inputs,
                resolves_height,
                |tree, inputs, is_final| match (display, has_children) {
                    (Display::None, _) => compute_hidden_layout(tree, node_id),
                    (Display::Block, true) if tree.text_paragraphs.contains_key(&node_id) => {
                        tree.compute_paragraph_with_boxes(node_id, inputs)
                    }
                    (Display::Block, true) => {
                        let context = block_context.as_deref_mut().filter(|_| is_final);
                        compute_block_layout(tree, node_id, inputs, context)
                    }
                    (Display::FlowRoot, true) => compute_block_layout(tree, node_id, inputs, None),
                    (Display::Flex, true) => compute_flexbox_layout(tree, node_id, inputs),
                    (Display::Grid, _) => compute_grid_layout(tree, node_id, inputs),
                    (_, false) => tree.compute_leaf_child(node_id, inputs),
                },
            );

            tree.finish_child_layout(node_id, inputs, &mut output);
            output
        })
    }

    /// 배치를 마친 상자의 기준선과 문서 흐름에서 빠진 자식의 자리를 정한다. 재귀하는 함수의 스택을 늘리지
    /// 않도록 따로 둔다.
    #[inline(never)]
    fn finish_child_layout(
        &mut self,
        node_id: TaffyNodeId,
        inputs: TaffyLayoutInput,
        output: &mut TaffyLayoutOutput,
    ) {
        if self.node(node_id).replaced_sizing.is_some() {
            // 높이가 0인 이미지도 빈 블록이 아니므로 위아래 여백을 합치지 않는다.
            output.margins_can_collapse_through = false;
        }
        if output.margins_can_collapse_through && self.has_lines(node_id) {
            // `line-height:0`인 줄도 마찬가지이다.
            output.margins_can_collapse_through = false;
        }

        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        if let Some(spinon_node) = self.node(node_id).spinon_node
            && let Some(metadata) = self.grid_item_intrinsic_metadata.get(&spinon_node)
            && metadata.is_track_sizing
            && (metadata.first_baseline_aligned || metadata.last_baseline_aligned)
        {
            match self.baseline_for_track_sizing_text(node_id, output.size.width) {
                Ok(Some((first, last))) => {
                    output.baselines.first = Some(first);
                    output.baselines.last = Some(last);
                }
                Ok(None) => {}
                Err(error) => self.record_error(error),
            }
        }

        if inputs.run_mode == RunMode::PerformLayout && self.node(node_id).flex_paragraph {
            match self.flex_text_measurement(node_id, output.size.width, inputs.parent_size.width) {
                Ok(None) => {}
                Ok(Some(metrics)) => {
                    output.baselines.first = Some(metrics.first);
                    output.baselines.last = Some(metrics.last);
                }
                Err(error) => self.record_error(error),
            }
        }

        if inputs.run_mode == RunMode::PerformLayout {
            if self.node(node_id).flex_grid {
                match self.grid_lines_for_layout(node_id) {
                    Ok(lines) => output.baselines = lines,
                    Err(error) => self.record_error(error),
                }
            }
            self.grid_lines.measured(node_id, output.baselines);
            self.record_relative(node_id, inputs.parent_size);
            if self.child_count(node_id) == 0 {
                let width = Some(output.size.width);
                let height = inputs.parent_size.height;
                self.move_inlines(node_id, Size { width, height });
            }
            if !self.box_paragraphs.is_empty() {
                self.record_line_y(node_id, output);
            }
            if let Err(error) = self.place_anchored_boxes(node_id, inputs.parent_size.width, output)
            {
                self.record_error(error);
            }
            let in_inlines = self.place_in_inlines(node_id, output);
            compute_oof_layout(self, node_id, output);
            match in_inlines {
                Ok(placed) => self.add_hoisted_children(node_id, &placed),
                Err(error) => self.record_error(error),
            }
        }
    }

    /// 자식이 없는 상자와 문단, 이미지를 배치한다. 재귀하는 함수의 스택을 늘리지 않도록 따로 둔다.
    #[inline(never)]
    fn compute_leaf_child(
        &mut self,
        node_id: TaffyNodeId,
        mut inputs: TaffyLayoutInput,
    ) -> TaffyLayoutOutput {
        let mut style = self.node(node_id).style.clone();
        let inherent_size = inputs.sizing_mode == SizingMode::InherentSize;
        let parent_size = inputs.parent_size;
        let replaced_sizing = self.node(node_id).replaced_sizing.map(|mut image| {
            if !inherent_size {
                // Flex가 항목의 기본 크기를 잴 때는 그 축의 제한을 나중에 적용한다.
                // 다른 축의 제한은 비율을 거쳐 기본 크기를 바꾸므로 남긴다.
                let auto = crate::LayoutDimension::Auto;
                match inputs.axis {
                    RequestedAxis::Horizontal => {
                        (image.style.min_width, image.style.max_width) = (auto, auto);
                    }
                    RequestedAxis::Vertical => {
                        (image.style.min_height, image.style.max_height) = (auto, auto);
                    }
                    RequestedAxis::Both => {}
                }
            }
            if image.root_html_image {
                image.resolve_dimensions(
                    &style,
                    parent_size,
                    inherent_size && inputs.available_space.width == AvailableSpace::MinContent,
                    |handle, basis| self.resolve_calc_value(handle, basis),
                );
            }
            image
        });
        let used_replaced_size = if inherent_size {
            replaced_sizing.map(|input| {
                match resolve_used_size(
                    input.node,
                    input,
                    inputs.known_dimensions,
                    true,
                    parent_size,
                    inputs.available_space,
                ) {
                    Ok(size) => size,
                    Err(error) => {
                        self.record_error(error);
                        replaced_sizing::UsedReplacedSize {
                            content_width: 0.0,
                            content_height: 0.0,
                            width: 0.0,
                            height: 0.0,
                        }
                    }
                }
            })
        } else {
            None
        };
        if let Some(size) = used_replaced_size {
            style.set_used_replaced_border_box_size(size.width, size.height);
            inputs.known_dimensions = Size {
                width: Some(size.width),
                height: Some(size.height),
            };
        }
        let style_size = style
            .size()
            .maybe_resolve(inputs.parent_size, |value, basis| {
                self.resolve_calc_value(value, basis)
            });
        if style_size.width.is_some() && style_size.height.is_some() {
            // Taffy 0.15's leaf path treats the preferred ratio as a minimum for
            // height even when both CSS sizes are definite. CSS leaves both sizes
            // untouched in that case, so keep the leaf path but disable that
            // incompatible post-measure adjustment.
            style.disable_aspect_ratio();
        }
        let text_width_limits = if inherent_size {
            self.text_width_limits(&style, parent_size.width)
        } else {
            [None; 2]
        };
        compute_leaf_layout(
            inputs,
            &style,
            |value, basis| self.resolve_calc_value(value, basis),
            |known_dimensions, available_space| {
                if self.text_paragraphs.contains_key(&node_id) {
                    match self.measure_text_box(
                        node_id,
                        inputs.known_dimensions.width,
                        text_width_limits,
                        available_space,
                    ) {
                        Ok(measured) => {
                            if inherent_size {
                                self.record_intrinsic_measurement(
                                    node_id,
                                    measured.source,
                                    available_space,
                                    known_dimensions,
                                    parent_size,
                                    measured.size,
                                );
                            }
                            measured.size
                        }
                        Err(error) => {
                            self.record_error(error);
                            Size::ZERO
                        }
                    }
                } else {
                    replaced_sizing.map_or(Size::ZERO, |input| {
                        match resolve_used_size(
                            input.node,
                            input,
                            known_dimensions,
                            inherent_size,
                            parent_size,
                            available_space,
                        ) {
                            Ok(size) => {
                                let content_size = Size {
                                    width: size.content_width,
                                    height: size.content_height,
                                };
                                if inherent_size {
                                    self.record_intrinsic_measurement(
                                        node_id,
                                        LayoutIntrinsicMeasurementSource::Replaced {
                                            natural: input.natural,
                                        },
                                        available_space,
                                        known_dimensions,
                                        parent_size,
                                        content_size,
                                    );
                                }
                                content_size
                            }
                            Err(error) => {
                                self.record_error(error);
                                Size::ZERO
                            }
                        }
                    })
                }
            },
        )
    }

    fn record_error(&self, error: LayoutError) {
        let mut slot = self.calc_error.borrow_mut();
        if slot.is_none() {
            *slot = Some(error);
        }
    }
}

/// 블록이 내용 전체를 한 묶음으로 옮기는지 확인한다.
fn aligns_block_content(style: &LayoutStyle) -> bool {
    style.display == crate::LayoutDisplay::Block
        && !matches!(
            style.align_content,
            None | Some(crate::LayoutAlignContent::Normal)
        )
}

fn checked_taffy_id(position: usize) -> Result<TaffyNodeId, LayoutError> {
    u32::try_from(position).map_err(|_| LayoutError::TooManyNodes)?;
    let engine_id = TaffyNodeId::from(position);
    if usize::from(engine_id) != position {
        return Err(LayoutError::TooManyNodes);
    }
    Ok(engine_id)
}

fn reparent_out_of_flow_children(
    input: &LayoutInput,
    index: &BTreeMap<SpinonNodeId, usize>,
    postorder: &[SpinonNodeId],
    children: &mut BTreeMap<SpinonNodeId, Vec<SpinonNodeId>>,
    viewport_children: &mut Vec<SpinonNodeId>,
) -> Result<(), LayoutError> {
    let owners = collect_positioned_owners(input, index);
    let mut source_parents = BTreeMap::new();
    for node in &input.nodes {
        for &child in &node.children {
            source_parents.insert(child, node.id);
        }
    }

    for &id in postorder {
        let Some(positioning) = input.positioning.get(&id) else {
            continue;
        };
        let destination = match positioning.position {
            LayoutPosition::Absolute => owners[&id],
            LayoutPosition::Fixed if owners[&id] == PositionedContainingBlockOwner::NoBox => {
                PositionedContainingBlockOwner::NoBox
            }
            LayoutPosition::Fixed => PositionedContainingBlockOwner::Viewport,
            LayoutPosition::Static | LayoutPosition::Relative => continue,
        };
        if destination == PositionedContainingBlockOwner::NoBox {
            continue;
        }
        let source_parent =
            source_parents
                .get(&id)
                .copied()
                .ok_or(LayoutError::UnsupportedPositioning {
                    node: id,
                    reason: "out-of-flow 노드의 원본 부모를 찾을 수 없습니다",
                })?;
        let destination_parent = match destination {
            PositionedContainingBlockOwner::Viewport => None,
            PositionedContainingBlockOwner::Node(owner) => Some(owner),
            PositionedContainingBlockOwner::NoBox => unreachable!(),
        };
        if destination_parent == Some(source_parent) {
            continue;
        }

        let source_children =
            children
                .get_mut(&source_parent)
                .ok_or(LayoutError::UnsupportedPositioning {
                    node: id,
                    reason: "out-of-flow 노드의 원본 layout parent가 없습니다",
                })?;
        let Some(source_position) = source_children.iter().position(|&child| child == id) else {
            return Err(LayoutError::UnsupportedPositioning {
                node: id,
                reason: "out-of-flow 노드를 원본 layout parent에서 찾을 수 없습니다",
            });
        };
        source_children.remove(source_position);
        if let Some(owner) = destination_parent {
            children
                .get_mut(&owner)
                .ok_or(LayoutError::UnsupportedPositioning {
                    node: id,
                    reason: "positioned containing block owner가 layout graph에 없습니다",
                })?
                .push(id);
        } else {
            viewport_children.push(id);
        }
    }
    Ok(())
}

impl TraversePartialTree for CalcLayoutTree {
    type ChildIter<'a> = std::iter::Copied<std::slice::Iter<'a, TaffyNodeId>>;

    fn child_ids(&self, parent_node_id: TaffyNodeId) -> Self::ChildIter<'_> {
        self.node(parent_node_id).children.iter().copied()
    }

    fn child_count(&self, node_id: TaffyNodeId) -> usize {
        self.node(node_id).children.len()
    }

    fn get_child_id(&self, node_id: TaffyNodeId, child_index: usize) -> TaffyNodeId {
        self.node(node_id).children[child_index]
    }
}

impl LayoutPartialTree for CalcLayoutTree {
    type CoreContainerStyle<'a> = &'a CompactTaffyStyle;
    type CustomIdent = String;

    fn get_core_container_style(&self, node_id: TaffyNodeId) -> Self::CoreContainerStyle<'_> {
        &self.node(node_id).style
    }

    fn resolve_calc_value(&self, value: *const (), basis: f32) -> f32 {
        let Some(owner) = self.calc_values.get(&value) else {
            self.record_error(LayoutError::UnknownCssMathHandle);
            return 0.0;
        };
        match owner.value.resolve(basis) {
            // Flex가 비율을 반대 축에 적용하기 전에 이미지 자체 측정과 같은 단위를 쓴다.
            Ok(value) if owner.image_dimension => replaced_sizing::layout_unit(value),
            Ok(value) => value,
            Err(reason) => {
                self.record_error(owner.value.error(reason));
                0.0
            }
        }
    }

    fn set_unrounded_layout(&mut self, node_id: TaffyNodeId, layout: &Layout) {
        self.node_mut(node_id).layout = *layout;
    }

    fn compute_child_layout(
        &mut self,
        node_id: TaffyNodeId,
        inputs: TaffyLayoutInput,
    ) -> TaffyLayoutOutput {
        self.compute_child_layout_with_block_context(node_id, inputs, None)
    }
}

impl CacheTree for CalcLayoutTree {
    fn cache_get(
        &mut self,
        node_id: TaffyNodeId,
        input: &TaffyLayoutInput,
    ) -> Option<TaffyLayoutOutput> {
        self.node_mut(node_id)
            .cache
            .get(input)
            .or_else(|| self.reuse_layout(node_id, input))
    }

    fn cache_store(
        &mut self,
        node_id: TaffyNodeId,
        input: &TaffyLayoutInput,
        layout_output: TaffyLayoutOutput,
    ) {
        self.record_layout(node_id, input, &layout_output);
        self.node_mut(node_id).cache.store(input, layout_output);
    }

    fn cache_clear(&mut self, node_id: TaffyNodeId) {
        self.clear_partial_node(node_id);
        self.node_mut(node_id).cache.clear();
    }
}

impl LayoutContainingBlock for CalcLayoutTree {
    type OofItemStyle<'a> = &'a CompactTaffyStyle;

    fn get_oof_item_style(&self, node_id: TaffyNodeId) -> Self::OofItemStyle<'_> {
        &self.node(node_id).style
    }

    fn snap_inset(&self, inset: f32) -> f32 {
        if self.native_positions {
            self.truncated(inset)
        } else {
            inset
        }
    }

    fn clear_hoisted_children(&mut self, node_id: TaffyNodeId) {
        self.node_mut(node_id).hoisted_children.clear();
    }

    fn add_hoisted_children(&mut self, node_id: TaffyNodeId, hoisted: &[TaffyNodeId]) {
        self.node_mut(node_id)
            .hoisted_children
            .extend_from_slice(hoisted);
    }

    fn get_detailed_layout_info(
        &self,
        node_id: TaffyNodeId,
    ) -> &DetailedLayoutInfo<Self::CustomIdent> {
        &self.node(node_id).detailed_layout_info
    }
}

impl LayoutFlexboxContainer for CalcLayoutTree {
    type FlexboxContainerStyle<'a> = &'a CompactTaffyStyle;
    type FlexboxItemStyle<'a> = &'a CompactTaffyStyle;

    fn get_flexbox_container_style(&self, node_id: TaffyNodeId) -> Self::FlexboxContainerStyle<'_> {
        &self.node(node_id).style
    }

    fn get_flexbox_child_style(&self, child_node_id: TaffyNodeId) -> Self::FlexboxItemStyle<'_> {
        &self.node(child_node_id).style
    }

    fn set_flex_line(&mut self, child_node_id: TaffyNodeId, line: u32) {
        self.node_mut(child_node_id).flex_line = line;
    }
}

impl LayoutBlockContainer for CalcLayoutTree {
    type BlockContainerStyle<'a> = &'a CompactTaffyStyle;
    type BlockItemStyle<'a> = &'a CompactTaffyStyle;

    fn get_block_container_style(&self, node_id: TaffyNodeId) -> Self::BlockContainerStyle<'_> {
        &self.node(node_id).style
    }

    fn get_block_child_style(&self, child_node_id: TaffyNodeId) -> Self::BlockItemStyle<'_> {
        &self.node(child_node_id).style
    }

    fn compute_block_child_layout(
        &mut self,
        node_id: TaffyNodeId,
        inputs: TaffyLayoutInput,
        block_context: Option<&mut BlockContext<'_>>,
    ) -> TaffyLayoutOutput {
        self.compute_child_layout_with_block_context(node_id, inputs, block_context)
    }
}
