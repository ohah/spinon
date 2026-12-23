use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_render::{RuntimePaintCommand, RuntimeRenderSnapshot, RuntimeRenderText};
use spinon_style_to_layout::StyleLayoutOutput;
use spinon_style_to_render::{RootHtmlOverflowClips, RootHtmlPaintStep, root_html_paint_steps};

use super::{RuntimeLayoutFailure, layout_failure};

/// 글자를 장면에 넣고 상자, 이미지와 함께 Chrome과 같은 단계로 그리게 합니다.
///
/// `texts`의 키는 글자가 놓인 요소이거나, 블록과 섞인 글자의 첫 텍스트 노드나 `br`입니다.
/// 이미지는 `scene`에 미리 들어 있어야 합니다.
pub(super) fn attach(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    output: &StyleLayoutOutput,
    clips: &RootHtmlOverflowClips,
    scene: RuntimeRenderSnapshot,
    mut texts: BTreeMap<NodeId, RuntimeRenderText>,
) -> Result<RuntimeRenderSnapshot, RuntimeLayoutFailure> {
    let failure = |error: String| layout_failure("root_html_paint_failed", None, Some(error));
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
                if let Some(text) = texts.remove(&node) {
                    commands.push(RuntimePaintCommand::DrawText {
                        index: ordered.len(),
                    });
                    ordered.push(text);
                }
            }
        }
    }
    if let Some(node) = texts.keys().next() {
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
