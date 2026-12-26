use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{
    HostDocumentSnapshot, HostElement, HostNodeHandle, HostNodeKind, HostParent, NodeId,
};
use spinon_style::{ComputedCssPosition as Position, ComputedElementStyle};

use super::super::{RuntimeLayoutFailure, layout_failure};
use super::style::{property, unsupported_style};

const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

pub(super) fn validate_root(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
) -> Result<(), RuntimeLayoutFailure> {
    let element = snapshot
        .node(root)
        .and_then(|node| match node.kind() {
            HostNodeKind::Element(element) => Some(element),
            HostNodeKind::Text(_) => None,
        })
        .ok_or_else(|| layout_failure("invalid_root_html", Some(root.id().get()), None))?;
    if element.namespace() != HTML_NAMESPACE || element.local_name() != "html" {
        return Err(layout_failure(
            "invalid_root_html",
            Some(root.id().get()),
            Some("documentElement must be HTML html".to_owned()),
        ));
    }
    Ok(())
}

pub(super) fn validate_visible_tree(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<BTreeSet<NodeId>, RuntimeLayoutFailure> {
    let mut pending = vec![(root, false)];
    let mut visible_elements = BTreeSet::new();
    while let Some((handle, ancestor_hidden)) = pending.pop() {
        let node = snapshot
            .node(handle)
            .ok_or_else(|| layout_failure("missing_node", Some(handle.id().get()), None))?;
        let HostNodeKind::Element(element) = node.kind() else {
            continue;
        };
        let style = styles.get(&handle.id()).copied().ok_or_else(|| {
            layout_failure("missing_computed_style", Some(handle.id().get()), None)
        })?;
        let display = property(style, "display")?;
        let hidden = ancestor_hidden || display == "none";
        if !hidden {
            visible_elements.insert(handle.id());
            if matches!(display, "flex" | "grid") {
                let writing_mode = property(style, "writing-mode")?;
                if writing_mode != "horizontal-tb" {
                    return Err(unsupported_style(handle.id(), "writing-mode", writing_mode));
                }
            }
            if element.namespace() != HTML_NAMESPACE {
                return Err(layout_failure(
                    "unsupported_visible_root_html_element",
                    Some(handle.id().get()),
                    Some(element.local_name().to_owned()),
                ));
            }
            if is_unsupported_html_element(element.local_name()) {
                return Err(layout_failure(
                    "unsupported_visible_root_html_element",
                    Some(handle.id().get()),
                    Some(element.local_name().to_owned()),
                ));
            }
            if display == "inline" && !is_supported_inline_element(element.local_name()) {
                return Err(layout_failure(
                    "unsupported_visible_root_html_inline_element",
                    Some(handle.id().get()),
                    Some(element.local_name().to_owned()),
                ));
            }
            validate_attributes(handle.id(), element, display == "inline")?;
        }
        if let Some(children) = snapshot.children(handle) {
            for child in children {
                pending.push((child, hidden));
            }
        }
    }
    Ok(visible_elements)
}

/// 줄 안의 요소를 기준으로 놓는 절대 위치 상자는 아직 배치할 수 없습니다.
pub(super) fn validate_containing_block(
    snapshot: &HostDocumentSnapshot,
    handle: HostNodeHandle,
    styles: &BTreeMap<NodeId, &ComputedElementStyle>,
) -> Result<(), RuntimeLayoutFailure> {
    let mut outer = snapshot.parent(handle);
    while let Some(HostParent::Node(parent)) = outer {
        let style = styles.get(&parent.id());
        if let Some(style) = style.filter(|style| style.layout_position != Position::Static) {
            let is_inline = !style.is_atomic_inline && property(style, "display")? == "inline";
            return match is_inline {
                true => Err(unsupported_style(
                    handle.id(),
                    "position",
                    "absolute (기준이 되는 요소가 display:inline)",
                )),
                false => Ok(()),
            };
        }
        outer = snapshot.parent(parent);
    }
    Ok(())
}

pub(super) fn is_button(snapshot: &HostDocumentSnapshot, handle: HostNodeHandle) -> bool {
    let kind = snapshot.node(handle).map(|node| node.kind());
    matches!(kind, Some(HostNodeKind::Element(element)) if element.namespace() == HTML_NAMESPACE && element.local_name() == "button")
}

/// 줄을 바꾸는 `br`인지 확인합니다.
pub(super) fn is_line_break(kind: &HostNodeKind) -> bool {
    matches!(kind, HostNodeKind::Element(element) if element.is_html_line_break())
}

/// `display`를 바꿔도 Chrome과 같은 모양을 그릴 수 없는 요소입니다.
fn is_unsupported_html_element(local_name: &str) -> bool {
    matches!(
        local_name,
        "area"
            | "audio"
            | "base"
            | "bdi"
            | "bdo"
            | "canvas"
            | "center"
            | "datalist"
            | "details"
            | "dialog"
            | "embed"
            | "fieldset"
            | "font"
            | "iframe"
            | "input"
            | "legend"
            | "link"
            | "marquee"
            | "meta"
            | "meter"
            | "nobr"
            | "noscript"
            | "object"
            | "optgroup"
            | "option"
            | "progress"
            | "q"
            | "rb"
            | "rp"
            | "rt"
            | "rtc"
            | "ruby"
            | "script"
            | "select"
            | "source"
            | "style"
            | "svg"
            | "textarea"
            | "track"
            | "video"
    )
}

/// 상자나 글꼴 말고는 기본 모양이 없는 인라인 요소입니다. 이름에 `-`가 있으면 사용자 정의 요소입니다.
fn is_supported_inline_element(local_name: &str) -> bool {
    matches!(
        local_name,
        "span"
            | "strong"
            | "b"
            | "br"
            | "button"
            | "em"
            | "i"
            | "abbr"
            | "big"
            | "cite"
            | "code"
            | "data"
            | "del"
            | "dfn"
            | "ins"
            | "kbd"
            | "label"
            | "mark"
            | "s"
            | "samp"
            | "small"
            | "strike"
            | "sub"
            | "sup"
            | "time"
            | "tt"
            | "u"
            | "var"
    ) || local_name.contains('-')
}

/// 그대로 두면 Chrome과 다르게 보이는 속성을 찾습니다.
fn validate_attributes(
    node: NodeId,
    element: &HostElement,
    inline: bool,
) -> Result<(), RuntimeLayoutFailure> {
    for (name, value) in element.attributes() {
        if name.namespace().is_some() {
            continue;
        }
        let value = value.to_string_lossy();
        let is = |keyword: &str| value.eq_ignore_ascii_case(keyword);
        let unsupported = match name.local_name() {
            // 글의 방향을 내용에서 정하거나 줄 안의 일부만 뒤집는 규칙은 아직 없다.
            "dir" => is("auto") || inline && (is("ltr") || is("rtl")),
            "hidden" => is("until-found"),
            // Chrome은 `title`이 있는 약어에 점선 밑줄을 긋는다.
            "title" => element.local_name() == "abbr",
            // 스타일 대신 모양을 정하던 오래된 속성이다. 무시하면 Chrome과 다르게 보인다.
            "align" | "color" | "noshade" | "size" | "width" => element.local_name() == "hr",
            _ => false,
        };
        if unsupported {
            return Err(layout_failure(
                "unsupported_visible_root_html_attribute",
                Some(node.get()),
                Some(format!("{}: {value}", name.local_name())),
            ));
        }
    }
    Ok(())
}

pub(super) fn collect_handles(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
) -> Result<BTreeMap<NodeId, HostNodeHandle>, RuntimeLayoutFailure> {
    let mut handles = BTreeMap::new();
    let mut pending = vec![root];
    while let Some(handle) = pending.pop() {
        if handles.insert(handle.id(), handle).is_some() {
            return Err(layout_failure(
                "duplicate_root_html_document_node",
                Some(handle.id().get()),
                None,
            ));
        }
        let node = snapshot
            .node(handle)
            .ok_or_else(|| layout_failure("missing_node", Some(handle.id().get()), None))?;
        if let Some(children) = snapshot.children(handle) {
            pending.extend(children);
        } else if !matches!(node.kind(), HostNodeKind::Text(_)) {
            return Err(layout_failure(
                "invalid_root_html_document_tree",
                Some(handle.id().get()),
                None,
            ));
        }
    }
    Ok(handles)
}
