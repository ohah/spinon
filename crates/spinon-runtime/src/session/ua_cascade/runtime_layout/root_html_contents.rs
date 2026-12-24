use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_render::{RuntimePaintCommand, RuntimeRenderSnapshot, RuntimeRenderText};
use spinon_style::ComputedCssPosition;
use spinon_style_to_layout::StyleLayoutOutput;
use spinon_style_to_render::{RootHtmlOverflowClips, RootHtmlPaintStep, root_html_paint_steps};

use super::{RuntimeLayoutFailure, layout_failure};

/// 문단을 가리키는 노드와 그 문단에서 한 번에 그리는 부분입니다. 글 사이에 상자가 없는 문단은 0이고, 있으면
/// 앞에 놓인 상자의 개수에 1을 더합니다. 상자가 문단의 첫 노드이면 두 문단을 같은 노드가 가리킵니다.
pub(super) type TextPart = (NodeId, usize);

/// 장면에 넣을 글자와, 그리지 않을 상자입니다.
#[derive(Default)]
pub(super) struct Contents {
    /// 목록 항목의 표시. 항목의 내용보다 먼저 그린다.
    pub(super) markers: BTreeMap<NodeId, RuntimeRenderText>,
    /// 키에서 노드는 글자가 놓인 요소이거나, 블록과 섞인 글자의 첫 노드이다.
    pub(super) texts: BTreeMap<TextPart, RuntimeRenderText>,
    /// 줄을 줄이면서 숨긴 상자. 안에 든 상자와 글도 그리지 않고 입력도 받지 않는다. 따로 그리는 층은 남는다.
    pub(super) hidden_boxes: BTreeSet<NodeId>,
}

/// 글자를 장면에 넣고 상자, 이미지와 함께 Chrome과 같은 단계로 그리게 합니다.
///
/// 이미지는 `scene`에 미리 들어 있어야 합니다.
pub(super) fn attach(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    clips: &RootHtmlOverflowClips,
    scene: RuntimeRenderSnapshot,
    contents: Contents,
) -> Result<RuntimeRenderSnapshot, RuntimeLayoutFailure> {
    let failure = |error: String| layout_failure("root_html_paint_failed", None, Some(error));
    let Contents {
        mut markers,
        mut texts,
        hidden_boxes,
    } = contents;
    // 글은 자신을 담은 상자의 범위에 잘리므로 상자와 함께 숨는다.
    let scene = if hidden_boxes.is_empty() {
        scene
    } else {
        let hidden = hidden_nodes(snapshot, root, &layers(output), &hidden_boxes);
        scene.with_hidden_nodes(|node| hidden.contains(node))
    };
    let steps =
        root_html_paint_steps(snapshot, root, output).map_err(|e| failure(e.to_string()))?;
    let boxes: BTreeMap<NodeId, usize> = scene
        .boxes()
        .iter()
        .enumerate()
        .map(|(index, item)| (item.node_id(), index))
        .collect();
    let images: BTreeMap<NodeId, usize> = scene
        .images()
        .iter()
        .enumerate()
        .map(|(index, image)| (image.node_id(), index))
        .collect();
    let outlines: BTreeMap<NodeId, usize> = scene
        .outlines()
        .iter()
        .enumerate()
        .map(|(index, outline)| (outline.node_id(), index))
        .collect();
    let mut ordered = Vec::with_capacity(texts.len());
    let mut commands = Vec::with_capacity(boxes.len() + images.len() + texts.len());
    for step in steps {
        match step {
            // 크기가 0이거나 숨긴 상자는 장면에 없다.
            RootHtmlPaintStep::Box(node) => commands.extend(
                boxes
                    .get(&node)
                    .map(|&index| RuntimePaintCommand::DrawBox { index }),
            ),
            RootHtmlPaintStep::Content(node) => {
                if let Some(&index) = images.get(&node) {
                    commands.push(RuntimePaintCommand::DrawImage { index });
                }
                for text in [markers.remove(&node), texts.remove(&(node, 0))]
                    .into_iter()
                    .flatten()
                {
                    commands.push(RuntimePaintCommand::DrawText {
                        index: ordered.len(),
                    });
                    ordered.push(text);
                }
            }
            RootHtmlPaintStep::TextPart { paragraph, part } => {
                if let Some(text) = texts.remove(&(paragraph, part + 1)) {
                    commands.push(RuntimePaintCommand::DrawText {
                        index: ordered.len(),
                    });
                    ordered.push(text);
                }
            }
            // 색이 투명하거나 숨긴 요소의 선은 장면에 없다.
            RootHtmlPaintStep::Outline(node) => commands.extend(
                outlines
                    .get(&node)
                    .map(|&index| RuntimePaintCommand::DrawOutline { index }),
            ),
            RootHtmlPaintStep::BeginGroup { opacity } => {
                commands.push(RuntimePaintCommand::BeginGroup { opacity });
            }
            RootHtmlPaintStep::FillGroup(color) => {
                commands.push(RuntimePaintCommand::FillGroup { color });
            }
            RootHtmlPaintStep::EndGroup => commands.push(RuntimePaintCommand::EndGroup),
        }
    }
    let paragraphs = texts.keys().map(|(node, _)| node);
    if let Some(node) = markers.keys().chain(paragraphs).next() {
        return Err(layout_failure(
            "root_html_text_paint_step_missing",
            Some(node.get()),
            None,
        ));
    }
    let scene = scene
        .with_texts_and_paint_commands(ordered, commands)
        .map_err(|e| failure(e.to_string()))?;
    for text in scene.texts() {
        let owner = text.node_id();
        let clip = scene.boxes()[boxes[&owner]].clip_css_px();
        if text.clip_css_px() != clip.intersect(clips.contents(owner)) {
            return Err(layout_failure(
                "root_html_text_owner_clip_mismatch",
                Some(owner.get()),
                None,
            ));
        }
    }
    Ok(scene)
}

/// `position`이나 `opacity`로 층을 이루어 따로 그리는 요소입니다.
fn layers(output: &StyleLayoutOutput) -> BTreeSet<NodeId> {
    let styles = output.computed_styles.elements.iter();
    let layers = styles.filter(|style| {
        let opacity = style.properties.get("opacity").map(String::as_str);
        style.layout_position != ComputedCssPosition::Static || opacity != Some("1")
    });
    layers.map(|style| style.node_id).collect()
}

/// 숨긴 상자와, 그 안에 있어서 함께 그리지 않는 노드입니다. 안에 있는 층은 상자와 함께 숨지 않습니다.
fn hidden_nodes(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    layers: &BTreeSet<NodeId>,
    boxes: &BTreeSet<NodeId>,
) -> BTreeSet<NodeId> {
    let mut found = BTreeSet::new();
    let mut pending = vec![(root, false)];
    while let Some((handle, is_inside)) = pending.pop() {
        let node = handle.id();
        let is_inside = is_inside && !layers.contains(&node) || boxes.contains(&node);
        if is_inside {
            found.insert(node);
        }
        let children = snapshot.children(handle).into_iter().flatten();
        pending.extend(children.map(|child| (child, is_inside)));
    }
    found
}
