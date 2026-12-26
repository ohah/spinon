//! 배경을 글자로 오려 내는 요소와, 그 요소마다 쓸 글자를 찾습니다. CSS의 `background-clip:text`입니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use spinon_layout::TextLayoutSnapshot;
use spinon_render::RuntimeTextInk;
use spinon_style::{ComputedBackgroundBox, ComputedCssPosition, ComputedElementStyle};

use super::{RuntimeLayoutFailure, inline_paint::GlyphPlace, layout_failure};

/// 배경을 오려 낼 글을 찾을 때 보는 요소입니다.
#[derive(Default)]
pub(super) struct ClipText {
    /// 배경의 한 층이라도 글자로 오려 내는 요소
    owners: BTreeSet<NodeId>,
    /// 흐름을 벗어나서, 바깥 요소의 배경을 드러내지 않는 상자
    detached: BTreeSet<NodeId>,
    /// 옮기거나 키운 상자
    transformed: BTreeSet<NodeId>,
}

impl ClipText {
    pub(super) fn add(&mut self, style: &ComputedElementStyle) {
        let backgrounds = &style.backgrounds;
        let mut clips = backgrounds.layers.iter().map(|layer| layer.clip);
        let is_text = |clip| clip == ComputedBackgroundBox::Text;
        if is_text(backgrounds.color_clip) || clips.any(is_text) {
            self.owners.insert(style.node_id);
        }
        if matches!(
            style.layout_position,
            ComputedCssPosition::Absolute | ComputedCssPosition::Fixed
        ) {
            self.detached.insert(style.node_id);
        }
        if style.transform.is_some() {
            self.transformed.insert(style.node_id);
        }
    }

    /// 상자 `element`에 든 글이 드러내는 배경의 주인을 안쪽부터 찾습니다.
    pub(super) fn around(
        &self,
        snapshot: &HostDocumentSnapshot,
        handles: &BTreeMap<NodeId, HostNodeHandle>,
        element: NodeId,
    ) -> Result<Vec<NodeId>, RuntimeLayoutFailure> {
        let mut found = Vec::new();
        if self.owners.is_empty() {
            return Ok(found);
        }
        let mut is_transformed = false;
        let mut next = Some(element);
        while let Some(node) = next {
            if self.owners.contains(&node) {
                if is_transformed {
                    // Chrome은 변환하기 전의 자리에서 배경을 드러낸다. 그 자리의 글은 그려 두지 않았다.
                    return Err(layout_failure(
                        "unsupported_root_html_default_render_style",
                        Some(node.get()),
                        Some("background-clip: text (변환한 자손)".to_owned()),
                    ));
                }
                found.push(node);
            }
            if self.detached.contains(&node) {
                break;
            }
            is_transformed |= self.transformed.contains(&node);
            let parent = handles.get(&node).and_then(|node| snapshot.parent(*node));
            next = match parent {
                Some(HostParent::Node(parent)) => Some(parent.id()),
                _ => None,
            };
        }
        Ok(found)
    }

    /// 글자 하나가 드러내는 배경의 주인입니다. `outer`는 문단을 담은 상자에서 찾은 것입니다.
    pub(super) fn of_glyph(
        &self,
        outer: &[NodeId],
        layout: &TextLayoutSnapshot,
        (run, glyph): GlyphPlace,
    ) -> Vec<NodeId> {
        let mut found = outer.to_vec();
        if let Some(source) = layout.runs[run].glyphs[glyph].sources.first() {
            let inner = source.inline_ancestors.iter();
            found.extend(inner.filter(|node| self.owners.contains(node)));
        }
        found
    }
}

/// 배경의 주인마다 글자와 선의 번호를 모읍니다. 선에는 픽셀을 덮은 비율이 있습니다.
pub(super) fn inks(
    glyphs: impl IntoIterator<Item = Vec<NodeId>>,
    rects: impl IntoIterator<Item = (Vec<NodeId>, u8)>,
) -> Vec<RuntimeTextInk> {
    let mut found = BTreeMap::<NodeId, RuntimeTextInk>::new();
    let mut add = |owner: NodeId, glyph: Option<u32>, rect: Option<(u32, u8)>| {
        let ink = found.entry(owner).or_insert_with(|| RuntimeTextInk {
            owner,
            glyphs: Vec::new(),
            rects: Vec::new(),
        });
        ink.glyphs.extend(glyph);
        ink.rects.extend(rect);
    };
    for (index, owners) in (0..).zip(glyphs) {
        for owner in owners {
            add(owner, Some(index), None);
        }
    }
    for (index, (owners, covered)) in (0..).zip(rects) {
        for owner in owners {
            add(owner, None, Some((index, covered)));
        }
    }
    found.into_values().collect()
}
