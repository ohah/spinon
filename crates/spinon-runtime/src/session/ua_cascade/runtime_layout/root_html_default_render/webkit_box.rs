//! `display:-webkit-box`인 상자에 그릴 수 있는 내용만 있는지 확인합니다.

use std::collections::BTreeMap;

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_style::{ComputedBlockKind, ComputedCssPosition, ComputedElementStyle};

use super::{RuntimeLayoutFailure, property, tree, unsupported_style};

/// 글과 글 사이에 놓는 것만 있어야 합니다.
///
/// 줄 수를 정한 상자에 블록이 있으면 Chrome은 블록 안의 줄까지 이어서 센다. 줄 수를 정하지 않은 상자에 블록이
/// 있으면 여백을 합치지 않고 쌓는다. 두 방법 모두 아직 없다.
pub(super) fn validate(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<(), RuntimeLayoutFailure> {
    let style = styles[&handle.id()];
    let failure = match (style.max_lines, style.block_kind) {
        (Some(lines), _) => ("-webkit-line-clamp", lines.to_string()),
        (None, ComputedBlockKind::WebkitBox) => ("display", "-webkit-box".to_owned()),
        (None, _) => return Ok(()),
    };
    let failure = || unsupported_style(style.node_id, failure.0, &failure.1);
    if tree::is_button(snapshot, handle) {
        return Err(failure());
    }
    let mut pending = vec![handle];
    while let Some(parent) = pending.pop() {
        for child in snapshot.children(parent).into_iter().flatten() {
            let Some(child_style) = styles.get(&child.id()) else {
                continue;
            };
            let display = property(child_style, "display")?;
            let is_out_of_flow = matches!(
                child_style.layout_position,
                ComputedCssPosition::Absolute | ComputedCssPosition::Fixed
            );
            match display {
                "none" => {}
                // 줄 수를 정하지 않은 상자에서는 원래 있던 자리가 글의 뒤가 아니라 상자의 처음이다.
                _ if is_out_of_flow && style.max_lines.is_some() => {}
                _ if is_out_of_flow => return Err(failure()),
                _ if child_style.is_atomic_inline => {}
                "inline" => pending.push(child),
                _ => return Err(failure()),
            }
        }
    }
    Ok(())
}
