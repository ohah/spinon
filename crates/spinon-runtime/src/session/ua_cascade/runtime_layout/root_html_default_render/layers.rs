//! 문단의 나머지와 따로 그리는 인라인 요소와, 쌓임 맥락을 만드는 요소를 가립니다.

use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use spinon_layout::TextLayoutSnapshot;
use spinon_style::ComputedElementStyle;
use spinon_style_to_render::InlineLayers;

use super::{RuntimeLayoutFailure, inline_paint::GlyphPlace, layout_failure, property};

/// 요소가 쌓임 맥락을 만드는지 여부입니다.
pub(super) fn forms_context(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    style: &ComputedElementStyle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<bool, RuntimeLayoutFailure> {
    let parent = match snapshot.parent(handle) {
        Some(HostParent::Node(parent)) => styles.get(&parent.id()),
        _ => None,
    };
    let is_item = match parent {
        Some(parent) => matches!(property(parent, "display")?, "flex" | "grid"),
        None => false,
    };
    spinon_style_to_render::forms_context(style, is_item).map_err(|error| {
        layout_failure(
            "root_html_paint_failed",
            Some(style.node_id.get()),
            Some(error.to_string()),
        )
    })
}

/// `layer`에서 그리지 않는 글자입니다. `layer`가 없으면 문단의 나머지입니다.
pub(super) fn glyphs_outside(
    layout: &TextLayoutSnapshot,
    layers: &InlineLayers,
    layer: Option<NodeId>,
) -> Vec<GlyphPlace> {
    let mut outside = Vec::new();
    for (run_index, run) in layout.runs.iter().enumerate() {
        for (glyph_index, glyph) in run.glyphs.iter().enumerate() {
            let source = glyph.sources.first();
            let around = source.and_then(|source| layers.around(&source.inline_ancestors));
            if around != layer {
                outside.push((run_index, glyph_index));
            }
        }
    }
    outside
}
