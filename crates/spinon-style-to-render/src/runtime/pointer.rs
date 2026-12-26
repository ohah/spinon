//! 요소의 `cursor`와 `pointer-events`를 읽습니다.

use std::collections::BTreeMap;

use spinon_core::NodeId;
use spinon_render::{RuntimeCursor, RuntimePointer};
use spinon_style::ComputedElementStyle;

use crate::StyleRenderError;

pub(super) fn pointer(
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<RuntimePointer, StyleRenderError> {
    let mut pointer = RuntimePointer::default();
    for (&node, style) in styles {
        let property = "cursor";
        let Some(value) = style.properties.get(property) else {
            return Err(StyleRenderError::MissingComputedProperty { node, property });
        };
        let cursor = RuntimeCursor::from_name(value).ok_or_else(|| {
            StyleRenderError::UnsupportedComputedValue {
                node,
                property,
                value: value.clone(),
            }
        })?;
        if cursor != RuntimeCursor::default() {
            pointer.cursors.insert(node, cursor);
        }
        if style.properties.get("pointer-events").map(String::as_str) == Some("none") {
            pointer.ignored.insert(node);
        }
    }
    Ok(pointer)
}
