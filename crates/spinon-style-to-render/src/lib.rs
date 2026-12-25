//! S04 computed style과 layout 결과를 플랫폼 중립 RenderSnapshot으로 변환합니다.

mod adapter;
mod error;
mod runtime;
mod stacking;

#[cfg(test)]
mod tests;

pub use adapter::{
    CurrentLayoutInputs, FixtureNodeMapping, RenderFixtureProvenance,
    build_s04_static_render_snapshot,
};
pub use error::StyleRenderError;
pub use runtime::{
    InlineLayers, RootHtmlInlinePaint, RootHtmlOverflowClips, RootHtmlPaintStep,
    build_runtime_render_snapshot, build_runtime_render_snapshot_with_scroll_requests,
    forms_context, is_inline_layer, root_html_inline_paint, root_html_outline,
    root_html_paint_steps,
};
#[cfg(feature = "c13-1-overflow-clip-worker-test")]
pub use stacking::build_runtime_render_snapshot_with_overflow_clip_ancestry_allocation_failure;
pub use stacking::scroll::RuntimeScrollOffsetRequest;
