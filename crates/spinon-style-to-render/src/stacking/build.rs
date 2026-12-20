use super::*;

pub(super) fn build_runtime_render_snapshot_with_scroll_state_and_reserve<R: FallibleReserve>(
    document: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    current: CurrentLayoutInputs,
    previous_scroll_snapshot: Option<&RuntimeRenderSnapshot>,
    scroll_requests: &[RuntimeScrollOffsetRequest],
    reserve: &mut R,
) -> Result<RuntimeRenderSnapshot, StyleRenderError> {
    let styles = &output.computed_styles;
    if !is_runtime_stacking_profile(styles.profile) {
        return Err(StyleRenderError::UnsupportedRuntimeProfile);
    }
    if !styles.diagnostics.is_empty() {
        return Err(StyleRenderError::CascadeDiagnostics);
    }
    validate_viewport(styles.viewport)?;
    validate_viewport(current.viewport)?;
    validate_revisions(document, styles, output.layout.revision, current)?;
    if document.parent(root) != Some(HostParent::Root)
        || !document
            .node(root)
            .is_some_and(|node| matches!(node.kind(), HostNodeKind::Element(_)))
    {
        return Err(StyleRenderError::InvalidRoot);
    }

    let styles_by_node = indexed_styles(styles)?;
    validate_computed_stacking_values(&styles_by_node, styles.profile)?;
    if uses_overflow_clip_profile(styles.profile) {
        validate_computed_overflow_values(&styles_by_node)?;
    }
    let mut document_nodes = Vec::new();
    let mut parent_by_node = BTreeMap::new();
    let mut contexts = Vec::new();
    reserve.reserve(&mut contexts, 1, "root context")?;
    contexts.push(StackingContext {
        parent: None,
        ..StackingContext::default()
    });
    let mut paint_context_by_node = BTreeMap::new();
    let mut visited = BTreeSet::new();
    let mut next_tree_order = 0_u64;
    let mut visible_node_count = 0_usize;
    #[cfg(feature = "c12-5-sticky-fixture-test")]
    let mut sticky_node_count = 0_usize;
    let mut pending = Vec::new();
    reserve.reserve(&mut pending, 1, "document traversal")?;
    pending.push(PendingNode {
        handle: root,
        parent_context: 0,
        flow_context: 0,
        parent_is_flex: false,
        ancestor_display_none: false,
    });

    while let Some(work) = pending.pop() {
        if !visited.insert(work.handle.id()) {
            return Err(StyleRenderError::DuplicateDocumentNode(work.handle.id()));
        }
        let node = document
            .node(work.handle)
            .ok_or(StyleRenderError::InvalidRoot)?;
        if matches!(node.kind(), HostNodeKind::Text(_)) {
            if work.ancestor_display_none {
                continue;
            }
            return Err(StyleRenderError::UnsupportedTextNode(node.id()));
        }
        let style = styles_by_node
            .get(&node.id())
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(node.id()))?;
        if node.id() != root.id() {
            let parent = match document.parent(work.handle) {
                Some(HostParent::Node(parent)) => parent.id(),
                Some(HostParent::Root) | None => return Err(StyleRenderError::InvalidRoot),
            };
            parent_by_node.insert(node.id(), parent);
        }
        reserve.reserve(&mut document_nodes, 1, "document nodes")?;
        document_nodes.push(node.id());
        let display_suppressed = work.ancestor_display_none
            || style.properties.get("display").map(String::as_str) == Some("none");
        let display =
            style
                .properties
                .get("display")
                .ok_or(StyleRenderError::MissingComputedProperty {
                    node: node.id(),
                    property: "display",
                })?;
        if !matches!(display.as_str(), "block" | "flow-root" | "flex" | "none") {
            return Err(StyleRenderError::UnsupportedComputedValue {
                node: node.id(),
                property: "display",
                value: display.clone(),
            });
        }

        let visibility_hidden = style.stacking_visibility == Some(ComputedCssVisibility::Hidden);
        if visibility_hidden {
            validate_hidden_visibility(
                document,
                node.id(),
                work.handle,
                style,
                HiddenVisibilityValidation {
                    profile: styles.profile,
                    frames: &output.layout.frames,
                },
            )?;
        }

        if display_suppressed && styles.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
        {
            tree::validate_suppressed_frames(node.id(), &output.layout)?;
        }
        let mut child_context = work.parent_context;
        let mut child_flow_context = work.flow_context;
        if !display_suppressed {
            if !visibility_hidden {
                visible_node_count = visible_node_count
                    .checked_add(1)
                    .ok_or(StyleRenderError::PaintOrderOverflow)?;
            }
            let tree_order = next_tree_order;
            next_tree_order = next_tree_order
                .checked_add(1)
                .ok_or(StyleRenderError::PaintOrderOverflow)?;
            let position = style.layout_position;
            if position == ComputedCssPosition::Sticky
                && (!cfg!(feature = "c12-5-sticky-fixture-test")
                    || styles.profile != ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1)
            {
                return Err(StyleRenderError::UnsupportedComputedValue {
                    node: node.id(),
                    property: "position",
                    value: "sticky".to_owned(),
                });
            }
            #[cfg(feature = "c12-5-sticky-fixture-test")]
            if position == ComputedCssPosition::Sticky {
                sticky_node_count = sticky_node_count
                    .checked_add(1)
                    .ok_or(StyleRenderError::PaintOrderOverflow)?;
                if sticky_node_count > 1 {
                    return Err(StyleRenderError::UnsupportedComputedValue {
                        node: node.id(),
                        property: "position",
                        value: "multiple sticky boxes are outside C12.5".to_owned(),
                    });
                }
                if document
                    .children(work.handle)
                    .is_some_and(|mut children| children.next().is_some())
                {
                    return Err(StyleRenderError::UnsupportedComputedValue {
                        node: node.id(),
                        property: "position",
                        value: "sticky box must be a leaf".to_owned(),
                    });
                }
            }
            let is_flex_item = work.parent_is_flex
                && !matches!(
                    position,
                    ComputedCssPosition::Absolute | ComputedCssPosition::Fixed
                );
            if node.id() != root.id() {
                let opacity = style
                    .stacking_opacity
                    .ok_or(StyleRenderError::MissingComputedProperty {
                        node: node.id(),
                        property: "opacity",
                    })?
                    .value();
                let stack_level =
                    stacking_context_level(position, style.stacking_z_index, is_flex_item)?
                        .or_else(|| (opacity < 1.0).then_some(0));
                // auto인 위치 지정 박스와 Flex 항목은 일반 흐름 자손만 함께 그린다.
                let group_flow = styles.profile == ComputedStyleProfile::RuntimeBlockFlexStackingV1
                    && stack_level.is_none()
                    && (position != ComputedCssPosition::Static || is_flex_item)
                    && document
                        .children(work.handle)
                        .is_some_and(|mut children| children.next().is_some());
                if stack_level.is_some() || group_flow {
                    reserve.reserve(&mut contexts, 1, "stacking contexts")?;
                    let context_id = contexts.len();
                    let flex_flow = group_flow && position == ComputedCssPosition::Static;
                    let parent = if flex_flow {
                        work.flow_context
                    } else {
                        work.parent_context
                    };
                    contexts.push(StackingContext {
                        parent: Some(parent),
                        root: (!visibility_hidden).then_some(node.id()),
                        opacity: (opacity < 1.0).then_some(opacity),
                        ..StackingContext::default()
                    });
                    add_context(
                        &mut contexts[parent],
                        context_id,
                        stack_level.unwrap_or(0),
                        flex_flow,
                        tree_order,
                        reserve,
                    )?;
                    if !group_flow {
                        child_context = context_id;
                    }
                    child_flow_context = context_id;
                    if !visibility_hidden {
                        paint_context_by_node.insert(node.id(), context_id);
                    }
                } else if !visibility_hidden {
                    let paint_context = if position == ComputedCssPosition::Static {
                        work.flow_context
                    } else {
                        work.parent_context
                    };
                    add_node(
                        &mut contexts[paint_context],
                        node.id(),
                        tree_order,
                        position,
                        is_flex_item,
                        reserve,
                    )?;
                    paint_context_by_node.insert(node.id(), paint_context);
                }
            } else {
                // 루트 쌓임 맥락은 남겨 두고 숨겨진 루트의 그리기만 생략한다.
                contexts[0].root = (!visibility_hidden).then_some(node.id());
                let opacity = style
                    .stacking_opacity
                    .ok_or(StyleRenderError::MissingComputedProperty {
                        node: node.id(),
                        property: "opacity",
                    })?
                    .value();
                contexts[0].opacity = (opacity < 1.0).then_some(opacity);
                if !visibility_hidden {
                    paint_context_by_node.insert(node.id(), 0);
                }
            }
        }

        if document.children(work.handle).is_some() {
            let children = child_handles(document, work.handle, reserve)?;
            let ordered =
                ordered_children(document, node.id(), children, &styles_by_node, reserve)?;
            let parent_is_flex =
                !display_suppressed && root_display_is_flex(node.id(), &styles_by_node)?;
            reserve.reserve(&mut pending, ordered.len(), "document traversal")?;
            pending.extend(ordered.into_iter().rev().map(|handle| PendingNode {
                handle,
                parent_context: child_context,
                flow_context: child_flow_context,
                parent_is_flex,
                ancestor_display_none: display_suppressed,
            }));
        }
    }

    validate_style_node_set(&document_nodes, &styles_by_node)?;
    let mut paint_nodes = flatten_contexts(
        document_nodes.len(),
        visible_node_count,
        &mut contexts,
        output,
        reserve,
    )?;
    if uses_overflow_clip_profile(styles.profile) {
        paint_auto_positioned_subtrees(
            &document_nodes,
            &parent_by_node,
            &mut paint_nodes,
            &styles_by_node,
            reserve,
        )?;
    }
    validate_runtime_layout_nodes(
        &paint_nodes,
        &document_nodes,
        &output.layout.frames,
        &BTreeSet::new(),
    )?;
    let hit_test_order_by_node = if uses_overflow_clip_profile(styles.profile) {
        let mut hit_render_nodes = Vec::new();
        reserve.reserve(
            &mut hit_render_nodes,
            paint_nodes.len(),
            "hit-test render nodes",
        )?;
        for node_id in &paint_nodes {
            let frame = output
                .layout
                .frames
                .get(node_id)
                .copied()
                .ok_or(StyleRenderError::MissingLayoutFrame(*node_id))?;
            validate_runtime_frame(*node_id, frame)?;
            if frame.width != 0.0 && frame.height != 0.0 {
                hit_render_nodes.push(*node_id);
            }
        }
        Some(flatten_hit_test_order(
            &document_nodes,
            &parent_by_node,
            &hit_render_nodes,
            reserve,
        )?)
    } else {
        None
    };
    let viewport_css_px = CssSize::new(styles.viewport.width_css_px, styles.viewport.height_css_px)
        .map_err(|_| StyleRenderError::InvalidViewport)?;
    let current_source = current.revision.source();
    let (generation, document_revision, render_tree_revision) = match current_source {
        LayoutSourceRevision::HostDocument {
            generation,
            document,
            render_tree,
        } => (generation, document, render_tree),
        LayoutSourceRevision::Tree(_) => {
            return Err(StyleRenderError::SnapshotMismatch {
                field: "CurrentLayoutSourceRevision",
            });
        }
    };
    let scroll_context = if uses_overflow_clip_profile(styles.profile) {
        Some(RuntimeScrollGeometryContext {
            document,
            root,
            document_nodes: &document_nodes,
            parent_by_node: &parent_by_node,
            styles: &styles_by_node,
            output,
            viewport: styles.viewport,
        })
    } else {
        None
    };
    let scroll_state = reconcile_scroll_state(
        scroll_context.as_ref(),
        previous_scroll_snapshot,
        scroll_requests,
        generation,
        reserve,
    )?;
    let scroll_containers = scroll_state.containers;
    let scroll_state_revision = scroll_state.revision;
    let scroll_offsets = scroll_state.offsets;
    let key = RuntimeRenderKey::new(
        generation,
        document_revision,
        render_tree_revision,
        current.revision.style(),
        current.revision.environment(),
    )
    .with_intrinsic_size_revision(current.revision.intrinsic_size())
    .with_scroll_state_revision(scroll_state_revision);
    let mut boxes = Vec::new();
    reserve.reserve(&mut boxes, visible_node_count, "render boxes")?;
    let mut scroll_metadata = Vec::new();
    reserve.reserve(
        &mut scroll_metadata,
        visible_node_count,
        "scroll render metadata",
    )?;
    for node_id in paint_nodes {
        let frame = output
            .layout
            .frames
            .get(&node_id)
            .copied()
            .ok_or(StyleRenderError::MissingLayoutFrame(node_id))?;
        validate_runtime_frame(node_id, frame)?;
        if frame.width == 0.0 || frame.height == 0.0 {
            continue;
        }
        let style = styles_by_node
            .get(&node_id)
            .copied()
            .ok_or(StyleRenderError::MissingComputedStyle(node_id))?;
        let frame_css_px = CssRect::new(frame.x, frame.y, frame.width, frame.height)
            .map_err(|_| StyleRenderError::InvalidFrame(node_id))?;
        let paint = match style.background_paint {
            Some(paint) => runtime_paint(paint)?,
            None => return Err(StyleRenderError::MissingBackgroundColor(node_id)),
        };
        let border = match style.layout_border_paint {
            Some(border_paint) => RuntimeBorder::new(
                RuntimeBorderSide::new(style.layout_border.top, runtime_paint(border_paint.top)?)?,
                RuntimeBorderSide::new(
                    style.layout_border.right,
                    runtime_paint(border_paint.right)?,
                )?,
                RuntimeBorderSide::new(
                    style.layout_border.bottom,
                    runtime_paint(border_paint.bottom)?,
                )?,
                RuntimeBorderSide::new(
                    style.layout_border.left,
                    runtime_paint(border_paint.left)?,
                )?,
            ),
            None => RuntimeBorder::none(),
        };
        let paint_order =
            u32::try_from(boxes.len()).map_err(|_| StyleRenderError::PaintOrderOverflow)?;
        let hit_test_order = match &hit_test_order_by_node {
            Some(order_by_node) => order_by_node
                .get(&node_id)
                .copied()
                .ok_or(StyleRenderError::InvalidRoot)?,
            None => paint_order,
        };
        let (paint_clip, hit_test_clip, clip_layers) = if uses_overflow_clip_profile(styles.profile)
        {
            runtime_clips_for_node(
                node_id,
                &parent_by_node,
                &styles_by_node,
                output,
                &scroll_offsets,
                reserve,
            )?
        } else {
            (
                CssClip::unconstrained(),
                CssClip::unconstrained(),
                Vec::new(),
            )
        };
        let scroll_ancestors =
            scroll_ancestors_for_node(node_id, style, &parent_by_node, &scroll_offsets, reserve)?;
        boxes.push(
            RuntimeRenderBox::new(node_id, frame_css_px, paint, paint_order)
                .with_border(border)
                .with_hit_test_order(hit_test_order)
                .with_clip(paint_clip)
                .with_hit_test_clip(hit_test_clip),
        );
        let metadata =
            RuntimeScrollRenderMetadata::new(frame_css_px, scroll_ancestors.clone(), clip_layers);
        #[cfg(feature = "c12-5-sticky-fixture-test")]
        let metadata = if style.layout_position == ComputedCssPosition::Sticky {
            let context = sticky::StickyLayoutContext {
                parent_by_node: &parent_by_node,
                styles: &styles_by_node,
                output,
                scroll_containers: &scroll_containers,
                scroll_offsets: &scroll_offsets,
                scroll_ancestors: &scroll_ancestors,
            };
            let constraint = sticky::sticky_constraint_for_node(node_id, style, &context, reserve)?;
            metadata.with_sticky_constraint(constraint)
        } else {
            metadata
        };
        #[cfg(feature = "c13-3-gesture-fixture-test")]
        let metadata = if styles.profile == ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1 {
            metadata.with_touch_action_chain(touch_action_chain_for_node(
                node_id,
                &parent_by_node,
                &styles_by_node,
                &scroll_offsets,
                reserve,
            )?)
        } else {
            metadata
        };
        scroll_metadata.push(metadata);
    }

    let paint_commands =
        paint_commands_for_boxes(&boxes, &paint_context_by_node, &contexts, reserve)?;
    let snapshot = RuntimeRenderSnapshot::new_with_scroll_metadata_and_paint_commands(
        key,
        viewport_css_px,
        boxes,
        scroll_containers,
        scroll_metadata,
        paint_commands,
    )?;
    crate::runtime::attach_root_frame(snapshot, root, output)
}
