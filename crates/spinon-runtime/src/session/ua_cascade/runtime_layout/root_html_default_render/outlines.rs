//! 줄 안에 놓인 요소를 두르는 아우트라인입니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::NodeId;
use spinon_layout::{LayoutFrame, TextLayoutSnapshot};
use spinon_render::{CssRect, RuntimeOutline};
use spinon_style::ComputedElementStyle;
use spinon_style_to_layout::StyleLayoutOutput;
use spinon_style_to_render::{RootHtmlOverflowClips, root_html_outline};

use super::{RuntimeLayoutFailure, layout_failure, property};

/// 보이는 인라인 요소에 아우트라인이 있는지 여부입니다.
pub(super) fn is_outlined_inline(
    style: &ComputedElementStyle,
) -> Result<bool, RuntimeLayoutFailure> {
    Ok(style.outline.is_some()
        && property(style, "display")? == "inline"
        && property(style, "visibility")? == "visible")
}

/// 요소마다 두를 영역입니다. 요소가 놓인 줄마다 하나씩 있고, 안에 놓인 상자도 넣습니다.
#[derive(Default)]
pub(super) struct Areas(BTreeMap<NodeId, Area>);

struct Area {
    /// 요소가 놓인 문단을 담은 요소. 자르는 범위를 정한다.
    container: NodeId,
    rects: Vec<CssRect>,
}

impl Areas {
    /// 문단에서 한 번에 그리는 부분의 영역을 모읍니다. `layer`가 있으면 그 층이고, `layout`에는 그 층의 인라인 상자만
    /// 있습니다. `origin`은 옮긴 거리를 더한 문단의 왼쪽 위입니다.
    pub(super) fn collect(
        &mut self,
        container: NodeId,
        layout: &TextLayoutSnapshot,
        layer: Option<NodeId>,
        origin: [f32; 2],
        outlined: &BTreeSet<NodeId>,
        frames: &BTreeMap<NodeId, LayoutFrame>,
    ) -> Result<(), RuntimeLayoutFailure> {
        let mut add = |node: NodeId, [x, y, width, height]: [f32; 4]| {
            let rect = CssRect::new(x, y, width, height).map_err(|error| failure(node, error))?;
            let area = self.0.entry(node).or_insert_with(|| Area {
                container,
                rects: Vec::new(),
            });
            area.rects.push(rect);
            Ok::<_, RuntimeLayoutFailure>(())
        };
        // 바깥 요소의 선은 층을 이룬 안쪽 요소까지 두른다.
        let mut ancestors = layout.sources.iter().map(|source| &source.inline_ancestors);
        let around = ancestors.find_map(|ancestors| {
            let index = ancestors.iter().position(|node| Some(*node) == layer)?;
            Some(&ancestors[..index])
        });
        for item in &layout.inline_boxes {
            let outer = around.filter(|_| Some(item.node) == layer);
            let nodes = outer.unwrap_or_default().iter().chain([&item.node]);
            for node in nodes.filter(|node| outlined.contains(node)) {
                let rect = item.rect;
                let (x, y) = (origin[0] + rect.x, origin[1] + rect.y);
                add(*node, [x, y, rect.width, rect.height])?;
            }
        }
        if layer.is_some() {
            // 글 사이의 상자는 문단의 나머지와 함께 모두 셌다.
            return Ok(());
        }
        for placed in &layout.placed_boxes {
            let mut sources = layout.sources.iter();
            let source = sources.find(|source| source.node == placed.node);
            let ancestors = source
                .into_iter()
                .flat_map(|source| &source.inline_ancestors);
            for node in ancestors.filter(|node| outlined.contains(node)) {
                if let Some(frame) = frames.get(&placed.node) {
                    add(*node, [frame.x, frame.y, frame.width, frame.height])?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn into_outlines(
        mut self,
        output: &StyleLayoutOutput,
        clips: &RootHtmlOverflowClips,
    ) -> Result<Vec<RuntimeOutline>, RuntimeLayoutFailure> {
        let mut outlines = Vec::with_capacity(self.0.len());
        for style in output.computed_styles.elements.iter() {
            let Some(area) = self.0.remove(&style.node_id) else {
                continue;
            };
            let outline = root_html_outline(style, area.rects);
            if let Some(outline) = outline.map_err(|error| failure(style.node_id, error))? {
                let rounded = clips.rounded_contents(area.container);
                outlines.push(outline.with_clip(clips.contents(area.container), rounded));
            }
        }
        Ok(outlines)
    }
}

fn failure(node: NodeId, error: impl ToString) -> RuntimeLayoutFailure {
    layout_failure(
        "unsupported_root_html_default_render_outline",
        Some(node.get()),
        Some(error.to_string()),
    )
}
