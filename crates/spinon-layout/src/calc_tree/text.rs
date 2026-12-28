use std::collections::BTreeMap;

use spinon_core::{NodeId, WritingMode};
use spinon_text_layout::{
    FontRegistryRevision, TextIntrinsicInlineSizes, TextIntrinsicLogicalSizes, TextLayoutSnapshot,
};
use taffy::{AvailableSpace, NodeId as TaffyNodeId, Size};

use crate::{
    LayoutError, LayoutInput, LayoutIntrinsicMeasurementSource, LayoutTextFlowSegment,
    LayoutTextSnapshot, TextFlowItem, TextParagraphInput,
};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
use crate::{LayoutGridItemIntrinsicInput, LayoutGridItemIntrinsicSource, LayoutInputRevision};

use super::CalcLayoutTree;

pub(crate) type FinalTextLayouts = (
    BTreeMap<NodeId, LayoutTextSnapshot>,
    BTreeMap<NodeId, Vec<LayoutTextFlowSegment>>,
);

#[derive(Clone, Debug, PartialEq)]
pub(super) struct TextMeasureResult {
    pub(super) size: Size<f32>,
    pub(super) font_registry_revision: FontRegistryRevision,
    pub(super) source: LayoutIntrinsicMeasurementSource,
}

impl CalcLayoutTree {
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub(super) fn baseline_for_track_sizing_text(
        &self,
        node_id: TaffyNodeId,
        border_box_width: f32,
    ) -> Result<Option<(f32, f32)>, LayoutError> {
        let Some(spinon_node) = self.node(node_id).spinon_node else {
            return Ok(None);
        };
        let Some(metadata) = self.grid_item_intrinsic_metadata.get(&spinon_node) else {
            return Ok(None);
        };
        if !metadata.is_track_sizing
            || !(metadata.first_baseline_aligned || metadata.last_baseline_aligned)
        {
            return Ok(None);
        }
        let Some(paragraph) = self.text_paragraphs.get(&node_id).cloned() else {
            return Ok(None);
        };
        if !metadata.is_leaf
            || metadata.style.margin != crate::LayoutEdges::default()
            || metadata.style.border != crate::LayoutBorder::default()
            || metadata.style.padding != crate::LayoutEdges::default()
        {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: spinon_node,
                reason: if metadata.first_baseline_aligned {
                    "C11.4 Grid first-baseline text requires a direct leaf with zero box edges"
                } else {
                    "C11.4 Grid last-baseline text requires a direct leaf with zero box edges"
                },
            });
        }
        if paragraph.style.writing_mode != WritingMode::HorizontalTb {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph.node,
                reason: "C11.4 Grid baseline text requires horizontal-tb writing mode",
            });
        }
        if !border_box_width.is_finite() || border_box_width < 0.0 {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph.node,
                reason: "C11.4 Grid baseline text has an invalid measured width",
            });
        }

        let width_key = normalize_zero(border_box_width).to_bits();
        let cached = self
            .text_layouts
            .borrow()
            .get(&node_id)
            .and_then(|by_width| by_width.get(&width_key))
            .cloned();
        let snapshot = if let Some(snapshot) = cached {
            snapshot
        } else {
            let engine = self
                .text_layout_engine
                .as_ref()
                .ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
            let snapshot = engine
                .borrow_mut()
                .layout_paragraph(&paragraph, border_box_width)
                .map_err(LayoutError::TextLayout)?;
            self.text_layouts
                .borrow_mut()
                .entry(node_id)
                .or_default()
                .insert(width_key, snapshot.clone());
            snapshot
        };
        if snapshot.lines.is_empty()
            || (metadata.first_baseline_aligned && snapshot.lines.len() != 1)
        {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph.node,
                reason: if metadata.first_baseline_aligned {
                    "C11.4 Grid first-baseline text requires exactly one line"
                } else {
                    "C11.4 Grid last-baseline text requires at least one line"
                },
            });
        }
        let first = snapshot.lines.first().expect("line count checked").baseline;
        let last = snapshot.counted_lines().last();
        let last = last.expect("line count checked").baseline;
        for baseline in [first, last] {
            if !baseline.is_finite() || baseline < 0.0 || baseline > snapshot.height {
                return Err(LayoutError::UnsupportedTextParagraph {
                    node: paragraph.node,
                    reason: "C11.4 Grid baseline text has an invalid line baseline",
                });
            }
        }
        Ok(Some((first, last)))
    }

    /// 글이 놓인 줄이 있는지 여부입니다. 접힌 공백만 있으면 줄이 없습니다.
    pub(super) fn has_lines(&self, id: TaffyNodeId) -> bool {
        let layouts = self.text_layouts.borrow();
        let mut layouts = layouts
            .get(&id)
            .into_iter()
            .flat_map(|widths| widths.values());
        layouts.any(|layout| !layout.lines.is_empty())
    }

    pub(crate) fn final_text_layouts(
        &self,
        input: &LayoutInput,
    ) -> Result<FinalTextLayouts, LayoutError> {
        let mut result = BTreeMap::new();
        let mut flow_result = BTreeMap::new();
        let text_layouts = self.text_layouts.borrow();
        for (&engine_id, paragraph) in &self.text_paragraphs {
            if self
                .text_flow_nodes
                .values()
                .any(|segments| segments.iter().any(|(_, id)| *id == engine_id))
            {
                continue;
            }
            let layout = self
                .layout(engine_id)
                .ok_or(LayoutError::MissingComputedLayout(paragraph.node))?;
            let content_width = layout.size.width
                - layout.border.left
                - layout.border.right
                - layout.padding.left
                - layout.padding.right;
            let measured = text_layouts
                .get(&engine_id)
                .and_then(|by_width| measured_at(by_width, content_width));
            let snapshot = match measured {
                Some(snapshot) => snapshot.clone(),
                None => return Err(LayoutError::TextLayoutWidthMismatch(paragraph.node)),
            };
            // 상자가 문단보다 낮으면 글자는 상자 밖으로 넘친다. 문단의 줄 배치는 바꾸지 않는다.
            result.insert(
                paragraph.node,
                LayoutTextSnapshot {
                    revision: input.revision(),
                    input: paragraph.clone(),
                    layout: snapshot,
                },
            );
        }
        for (&owner, segments) in &self.text_flow_nodes {
            let mut owner_segments = Vec::with_capacity(segments.len());
            let beside_block = matches!(
                input.text_paragraphs.get(&owner),
                Some(TextParagraphInput::Flow(flow)) if flow
                    .items
                    .iter()
                    .filter(|item| !matches!(item, TextFlowItem::OutOfFlow(_)))
                    .nth(1)
                    .is_some()
            );
            for &(item_index, engine_id) in segments {
                let paragraph = &self.text_paragraphs[&engine_id];
                let layout = self
                    .layout(engine_id)
                    .ok_or(LayoutError::MissingComputedLayout(paragraph.node))?;
                let content_width = layout.size.width
                    - layout.border.left
                    - layout.border.right
                    - layout.padding.left
                    - layout.padding.right;
                let snapshot = text_layouts
                    .get(&engine_id)
                    .and_then(|by_width| measured_at(by_width, content_width))
                    .ok_or(LayoutError::TextLayoutWidthMismatch(owner))?;
                owner_segments.push(LayoutTextFlowSegment {
                    item_index,
                    beside_block,
                    frame: crate::LayoutFrame {
                        x: layout.location.x,
                        y: layout.location.y,
                        width: layout.size.width,
                        height: layout.size.height,
                    },
                    snapshot: LayoutTextSnapshot {
                        revision: input.revision(),
                        input: paragraph.clone(),
                        layout: snapshot.clone(),
                    },
                });
            }
            flow_result.insert(owner, owner_segments);
        }
        Ok((result, flow_result))
    }

    pub(super) fn measure_text(
        &self,
        node_id: TaffyNodeId,
        available_space: Size<AvailableSpace>,
    ) -> Result<TextMeasureResult, LayoutError> {
        let Some(paragraph) = self.text_paragraphs.get(&node_id).cloned() else {
            return Ok(TextMeasureResult {
                size: Size::ZERO,
                font_registry_revision: FontRegistryRevision::default(),
                source: LayoutIntrinsicMeasurementSource::Text {
                    font_registry_revision: FontRegistryRevision::default(),
                },
            });
        };
        let engine = self
            .text_layout_engine
            .as_ref()
            .ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
        if paragraph.style.writing_mode == WritingMode::VerticalRl {
            #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
            {
                if !matches!(available_space.width, AvailableSpace::Definite(_)) {
                    return Err(LayoutError::UnsupportedTextParagraph {
                        node: paragraph.node,
                        reason: "vertical Grid intrinsic row measurement requires a definite physical width",
                    });
                }
                let intrinsic_axis = match available_space.height {
                    // The admitted parent Grid is horizontal-tb, so a row probe is the
                    // vertical-rl paragraph's logical inline min/max-content query.
                    AvailableSpace::MinContent => Some(true),
                    AvailableSpace::MaxContent => Some(false),
                    AvailableSpace::Definite(_) => None,
                };
                if let Some(min_content) = intrinsic_axis {
                    let sizes = self.text_intrinsic_logical_sizes(node_id, paragraph.node)?;
                    let metadata = self
                        .grid_item_intrinsic_metadata
                        .get(&paragraph.node)
                        .ok_or(LayoutError::UnsupportedTextParagraph {
                            node: paragraph.node,
                            reason: "orthogonal intrinsic sizing requires direct Grid item metadata",
                        })?;
                    let source = LayoutGridItemIntrinsicSource::OrthogonalText {
                        min_content: sizes.min_content(),
                        max_content: sizes.max_content(),
                        child_writing_mode: sizes.writing_mode(),
                        parent_writing_mode: WritingMode::HorizontalTb,
                        text_orientation: sizes.text_orientation(),
                        font_registry_revision: sizes.font_registry_revision(),
                        font_registry_identity: sizes.clone(),
                    };
                    let contribution = LayoutGridItemIntrinsicInput {
                        grid_container: metadata.container,
                        node: paragraph.node,
                        source_order: metadata.source_order,
                        revision: LayoutInputRevision::default(),
                        source: source.clone(),
                        text_sources: metadata.text_sources.clone(),
                        item_style: metadata.style,
                    }
                    .contribution_input()?;
                    let (width, height) = if min_content {
                        (
                            contribution.width.min_content,
                            contribution.height.min_content,
                        )
                    } else {
                        (
                            contribution.width.max_content,
                            contribution.height.max_content,
                        )
                    };
                    let width = width.ok_or(LayoutError::UnsupportedTextParagraph {
                        node: paragraph.node,
                        reason: "orthogonal intrinsic physical width is missing",
                    })?;
                    let height = height.ok_or(LayoutError::UnsupportedTextParagraph {
                        node: paragraph.node,
                        reason: "orthogonal intrinsic physical height is missing",
                    })?;
                    return Ok(TextMeasureResult {
                        size: Size { width, height },
                        font_registry_revision: sizes.font_registry_revision(),
                        source: LayoutIntrinsicMeasurementSource::OrthogonalText {
                            min_content: sizes.min_content(),
                            max_content: sizes.max_content(),
                            child_writing_mode: sizes.writing_mode(),
                            parent_writing_mode: WritingMode::HorizontalTb,
                            text_orientation: sizes.text_orientation(),
                            font_registry_revision: sizes.font_registry_revision(),
                            font_registry_identity: sizes.clone(),
                        },
                    });
                }
            }
            #[cfg(not(feature = "c11-4-grid-track-sizing-fixture-test"))]
            return Err(LayoutError::UnsupportedTextParagraph {
                node: paragraph.node,
                reason: "vertical Grid intrinsic row measurement requires the C11.4 fixture feature",
            });
        }

        match available_space.width {
            AvailableSpace::Definite(width) => {
                let width = normalize_zero(width);
                let snapshot = engine
                    .borrow_mut()
                    .layout_paragraph(&paragraph, width)
                    .map_err(LayoutError::TextLayout)?;
                self.text_layouts
                    .borrow_mut()
                    .entry(node_id)
                    .or_default()
                    .insert(width.to_bits(), snapshot.clone());
                Ok(TextMeasureResult {
                    size: Size {
                        width: snapshot.width,
                        height: snapshot.height,
                    },
                    font_registry_revision: snapshot.font_registry_revision,
                    source: LayoutIntrinsicMeasurementSource::Text {
                        font_registry_revision: snapshot.font_registry_revision,
                    },
                })
            }
            AvailableSpace::MinContent | AvailableSpace::MaxContent => {
                let sizes = self.text_intrinsic_inline_sizes(node_id, paragraph.node)?;
                Ok(TextMeasureResult {
                    size: match available_space.width {
                        AvailableSpace::MinContent => Size {
                            width: sizes.min_content(),
                            height: sizes.min_content_height(),
                        },
                        AvailableSpace::MaxContent => Size {
                            width: sizes.max_content(),
                            height: sizes.max_content_height(),
                        },
                        AvailableSpace::Definite(_) => {
                            unreachable!("matched intrinsic width")
                        }
                    },
                    font_registry_revision: sizes.font_registry_revision(),
                    source: LayoutIntrinsicMeasurementSource::Text {
                        font_registry_revision: sizes.font_registry_revision(),
                    },
                })
            }
        }
    }

    pub(super) fn text_intrinsic_logical_sizes(
        &self,
        node_id: TaffyNodeId,
        owner: NodeId,
    ) -> Result<TextIntrinsicLogicalSizes, LayoutError> {
        if let Some(sizes) = self
            .text_intrinsic_logical_layouts
            .borrow()
            .get(&node_id)
            .cloned()
        {
            return Ok(sizes);
        }
        let Some(paragraph) = self.text_paragraphs.get(&node_id) else {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: owner,
                reason: "Grid text intrinsic input에 대응하는 paragraph가 없습니다",
            });
        };
        let engine = self
            .text_layout_engine
            .as_ref()
            .ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
        let sizes = engine
            .borrow_mut()
            .intrinsic_logical_sizes(paragraph)
            .map_err(LayoutError::TextLayout)?;
        self.text_intrinsic_logical_layouts
            .borrow_mut()
            .insert(node_id, sizes.clone());
        Ok(sizes)
    }

    pub(super) fn text_intrinsic_inline_sizes(
        &self,
        node_id: TaffyNodeId,
        owner: NodeId,
    ) -> Result<TextIntrinsicInlineSizes, LayoutError> {
        if let Some(sizes) = self.text_intrinsic_layouts.borrow().get(&node_id).cloned() {
            return Ok(sizes);
        }
        let Some(paragraph) = self.text_paragraphs.get(&node_id) else {
            return Err(LayoutError::UnsupportedTextParagraph {
                node: owner,
                reason: "Grid text intrinsic input에 대응하는 paragraph가 없습니다",
            });
        };
        let engine = self
            .text_layout_engine
            .as_ref()
            .ok_or(LayoutError::MissingTextLayoutEngine(paragraph.node))?;
        let sizes = engine
            .borrow_mut()
            .intrinsic_inline_sizes(paragraph)
            .map_err(LayoutError::TextLayout)?;
        self.text_intrinsic_layouts
            .borrow_mut()
            .insert(node_id, sizes.clone());
        Ok(sizes)
    }
}

/// 최종 너비에서 잰 문단을 찾는다. 안쪽 여백이 소수이면 빼는 순서에 따라 끝자리가
/// 달라지므로 1/64px보다 가까운 너비는 같은 너비로 본다.
pub(super) fn measured_at(
    by_width: &BTreeMap<u32, TextLayoutSnapshot>,
    width: f32,
) -> Option<&TextLayoutSnapshot> {
    by_width.get(&normalize_zero(width).to_bits()).or_else(|| {
        by_width
            .values()
            .find(|text| (text.available_width - width).abs() < 1. / 64.)
    })
}

fn normalize_zero(value: f32) -> f32 {
    if value == 0.0 { 0.0 } else { value }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::RefCell,
        collections::{BTreeMap, HashMap},
    };

    use spinon_core::NodeId;
    use spinon_text_layout::{
        ParagraphInput, ParagraphStyle, TextLayoutEngine, TextSource, WhiteSpaceMode, WordBreakMode,
    };
    use taffy::{AvailableSpace, NodeId as TaffyNodeId, Size};

    use super::super::intrinsic_measurements::GridItemIntrinsicMetadata;
    use super::super::{CalcLayoutTree, Node};

    const AHEM: &[u8] = include_bytes!("../../../../tests/fixtures/resources/c15/Ahem.ttf");

    #[test]
    fn grid_text_source_collection_needs_no_callback_and_keeps_definite_snapshot_separate() {
        let spinon_node = NodeId::new(10).unwrap();
        let grid_container = NodeId::new(12).unwrap();
        let mut text_engine = TextLayoutEngine::new_without_system_fonts();
        text_engine.register_font("Ahem", AHEM).unwrap();
        let paragraph = ParagraphInput {
            node: spinon_node,
            sources: vec![TextSource {
                is_line_break: false,
                node: NodeId::new(11).unwrap(),
                inline_ancestors: Vec::new(),
                text: "XX XXXXXXX".to_owned(),
            }],
            style: ParagraphStyle {
                overflow_wrap: Default::default(),
                writing_mode: spinon_core::WritingMode::HorizontalTb,
                text_orientation: spinon_core::TextOrientation::Mixed,
                font_family: "Ahem".to_owned(),
                font_size: 10.0,
                line_height: 10.0,
                white_space: WhiteSpaceMode::Normal,
                word_break: WordBreakMode::Normal,
                ..ParagraphStyle::default()
            },
            boxes: Default::default(),
            vertical_aligns: Default::default(),
            inline_styles: BTreeMap::new(),
            inline_run_styles: BTreeMap::new(),
        };
        let taffy_node = TaffyNodeId::from(0_usize);
        let item_style = crate::LayoutStyle::default();
        let compact_style = crate::taffy_style::to_taffy_style(
            spinon_node,
            item_style,
            false,
            crate::LayoutPositioning::default(),
            crate::taffy_style::PositionMode::Reparented,
            &BTreeMap::new(),
            crate::taffy_style::GridTaffyStyleInput {
                container: None,
                expanded_rows: None,
                expanded_columns: None,
                item: None,
                #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                fixture_cyclic_percentage_auto_repeat: false,
            },
        )
        .unwrap();
        let tree = CalcLayoutTree {
            partial: None,
            grid_lines: Default::default(),
            baseline_paths: Vec::new(),
            nodes: vec![Node::new(
                Vec::new(),
                compact_style,
                None,
                0,
                Some(spinon_node),
            )],
            engine_ids: BTreeMap::from([(spinon_node, taffy_node)]),
            layout_children: BTreeMap::new(),
            viewport_children: Vec::new(),
            viewport_root: None,
            calc_values: HashMap::new(),
            calc_error: RefCell::new(None),
            text_layout_engine: Some(RefCell::new(text_engine)),
            text_paragraphs: HashMap::from([(taffy_node, paragraph)]),
            text_flow_nodes: BTreeMap::new(),
            box_paragraphs: HashMap::new(),
            inline_buttons: Default::default(),
            anchored_boxes: HashMap::new(),
            moved_inlines: HashMap::new(),
            inline_containers: Default::default(),
            native_positions: false,
            text_layouts: RefCell::new(HashMap::new()),
            text_intrinsic_layouts: RefCell::new(HashMap::new()),
            text_intrinsic_logical_layouts: RefCell::new(HashMap::new()),
            grid_item_intrinsic_metadata: BTreeMap::from([(
                spinon_node,
                GridItemIntrinsicMetadata {
                    container: grid_container,
                    source_order: 2,
                    is_leaf: true,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    is_track_sizing: false,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    first_baseline_aligned: false,
                    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
                    last_baseline_aligned: false,
                    style: item_style,
                    text_sources: Vec::new(),
                },
            )]),
            record_intrinsic_measurements: true,
            intrinsic_measurements: RefCell::new(Vec::new()),
        };

        let inputs = tree
            .collect_grid_item_intrinsic_inputs(crate::LayoutInputRevision::default())
            .unwrap();
        assert!(tree.intrinsic_measurements.borrow().is_empty());
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].grid_container, grid_container);
        assert_eq!(inputs[0].node, spinon_node);
        assert_eq!(inputs[0].source_order, 2);
        let crate::LayoutGridItemIntrinsicSource::Text { sizes } = &inputs[0].source else {
            panic!("text grid item must retain its intrinsic source");
        };
        assert_eq!(
            (sizes.min_content(), sizes.min_content_height()),
            (70.0, 20.0)
        );
        assert_eq!(
            (sizes.max_content(), sizes.max_content_height()),
            (100.0, 10.0)
        );
        assert_eq!(sizes.font_registry_revision().0, 1);

        let min_content = tree
            .measure_text(
                taffy_node,
                Size {
                    width: AvailableSpace::MinContent,
                    height: AvailableSpace::MinContent,
                },
            )
            .unwrap();
        let max_content = tree
            .measure_text(
                taffy_node,
                Size {
                    width: AvailableSpace::MaxContent,
                    height: AvailableSpace::MaxContent,
                },
            )
            .unwrap();
        assert_eq!(
            (min_content.size.width, min_content.size.height),
            (70.0, 20.0)
        );
        assert_eq!(
            (max_content.size.width, max_content.size.height),
            (100.0, 10.0)
        );
        assert_eq!(
            min_content.font_registry_revision,
            max_content.font_registry_revision
        );
        assert!(tree.text_layouts.borrow().is_empty());
        assert_eq!(tree.text_intrinsic_layouts.borrow().len(), 1);

        let definite = tree
            .measure_text(
                taffy_node,
                Size {
                    width: AvailableSpace::Definite(30.0),
                    height: AvailableSpace::Definite(100.0),
                },
            )
            .unwrap();
        assert_eq!(definite.size.width, 70.0);
        assert_eq!(
            definite.font_registry_revision,
            min_content.font_registry_revision
        );
        assert!(tree.text_layouts.borrow()[&taffy_node].contains_key(&30.0_f32.to_bits()));
        assert_eq!(tree.text_intrinsic_layouts.borrow().len(), 1);
    }
}
