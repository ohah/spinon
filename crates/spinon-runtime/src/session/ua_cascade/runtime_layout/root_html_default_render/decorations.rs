//! 글자에 긋는 선의 스타일을 읽고 문단마다 모읍니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent, NodeId};
use spinon_layout::{DecorationThickness, TextDecoration};
use spinon_render::RuntimeSrgbColor;
use spinon_style::ComputedElementStyle;

use super::super::{RuntimeLayoutFailure, layout_failure};
use super::style::{length_percentage, property, srgb_color, unsupported_style};

pub(super) type Decoration = TextDecoration<RuntimeSrgbColor>;

/// 요소가 자기 글자에 긋는 선을 읽습니다. 선이 없으면 `None`입니다.
pub(super) fn decoration(
    style: &ComputedElementStyle,
) -> Result<Option<Decoration>, RuntimeLayoutFailure> {
    let lines = property(style, "text-decoration-line")?;
    let has = |name| lines.split(' ').any(|line| line == name);
    let [underline, overline, line_through] = ["underline", "overline", "line-through"].map(has);
    if !underline && !overline && !line_through {
        return Ok(None);
    }
    let is_double = match property(style, "text-decoration-style")? {
        "solid" => false,
        "double" => true,
        value => {
            return Err(unsupported_style(
                style.node_id,
                "text-decoration-style",
                value,
            ));
        }
    };
    let thickness = match property(style, "text-decoration-thickness")? {
        "auto" => DecorationThickness::Auto,
        "from-font" => DecorationThickness::FromFont,
        value => {
            let [px, em] = length_percentage(value).ok_or_else(|| {
                unsupported_style(style.node_id, "text-decoration-thickness", value)
            })?;
            DecorationThickness::Length { px, em }
        }
    };
    let color = style.text_decoration_color.ok_or_else(|| {
        layout_failure(
            "missing_root_html_default_render_color",
            Some(style.node_id.get()),
            Some("text-decoration-color".to_owned()),
        )
    })?;
    Ok(Some(Decoration {
        underline,
        overline,
        line_through,
        is_double,
        thickness,
        color: srgb_color(style.node_id, color)?,
    }))
}

/// 문단을 담은 상자와 그 바깥의 요소가 긋는 선을 바깥 요소부터 모읍니다. `isolated`는 바깥의 선이 안쪽
/// 글자에 이어지지 않는 상자입니다.
pub(super) fn inherited(
    snapshot: &HostDocumentSnapshot,
    decorations: &BTreeMap<NodeId, Decoration>,
    isolated: &BTreeSet<NodeId>,
    owner: HostNodeHandle,
) -> Vec<Decoration> {
    let mut result = Vec::new();
    let mut next = Some(owner);
    while let Some(handle) = next.filter(|_| !decorations.is_empty()) {
        result.extend(decorations.get(&handle.id()));
        if isolated.contains(&handle.id()) {
            break;
        }
        next = match snapshot.parent(handle) {
            Some(HostParent::Node(parent)) => Some(parent),
            _ => None,
        };
    }
    result.reverse();
    result
}
