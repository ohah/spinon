use super::references::References;
use serde_json::{Value, json};
use spinon_core::{HostDocumentSnapshot, HostElement, HostNodeHandle, HostNodeKind, NodeId};

fn element(doc: &HostDocumentSnapshot, node: HostNodeHandle, name: &str) -> bool {
    matches!(doc.node(node).map(|n|n.kind()),Some(HostNodeKind::Element(e)) if e.local_name()==name)
}

fn label(element: &HostElement) -> Option<String> {
    element.attributes().iter().find_map(|(name, value)| {
        (name.namespace().is_none() && name.local_name() == "aria-label")
            .then(|| value.to_string_lossy())
    })
}

// 행 전체가 텍스트 또는 단일 텍스트 문단인 경우만 묶는다. 한 행이라도 상호작용
// 요소나 중첩 구조가 있으면 기존 순회를 유지해 편집기와 동작을 숨기지 않는다.
fn row(
    doc: &HostDocumentSnapshot,
    item: HostNodeHandle,
    names: &References<'_>,
    frame: &impl Fn(NodeId) -> Option<[f32; 4]>,
) -> Option<(bool, Value)> {
    let HostNodeKind::Element(li) = doc.node(item)?.kind() else {
        return None;
    };
    if li.local_name() != "li" {
        return None;
    }
    let mut children = doc.children(item)?;
    let first = children.next()?;
    let text = if element(doc, first, "p") && children.next().is_none() {
        first
    } else {
        item
    };
    if !doc
        .children(text)?
        .all(|h| matches!(doc.node(h).map(|n| n.kind()), Some(HostNodeKind::Text(_))))
    {
        return None;
    }
    let HostNodeKind::Element(content) = doc.node(text)?.kind() else {
        return None;
    };
    let name = names
        .name(li)
        .or_else(|| label(li))
        .or_else(|| {
            (text != item)
                .then(|| names.name(content).or_else(|| label(content)))
                .flatten()
        })
        .or_else(|| doc.text_content(text).map(|t| t.to_string_lossy()))?;
    if name.trim().is_empty() {
        return None;
    }
    let [x, y, width, height] = frame(text.id())?;
    Some((
        width > 0. && height > 0.,
        json!({"id":item.id().get(),"label":name,"x":x,"y":y,"width":width,"height":height}),
    ))
}

pub(super) fn control(
    doc: &HostDocumentSnapshot,
    list: HostNodeHandle,
    frame: &impl Fn(NodeId) -> Option<[f32; 4]>,
    names: &References<'_>,
) -> Option<Value> {
    let HostNodeKind::Element(ul) = doc.node(list)?.kind() else {
        return None;
    };
    let [x, y, width, height] = frame(list.id())?;
    let candidates: Vec<_> = doc
        .children(list)?
        .map(|item| row(doc, item, names, frame))
        .collect::<Option<_>>()?;
    let rows: Vec<_> = candidates
        .into_iter()
        .filter_map(|(visible, row)| visible.then_some(row))
        .collect();
    if width <= 0. || height <= 0. || rows.is_empty() {
        return None;
    }
    Some(
        json!({"id":list.id().get(),"kind":"ul","label":names.name(ul).or_else(|| label(ul)).unwrap_or_default(),
        "disabled":false,"x":x,"y":y,"width":width,"height":height,"items":rows}),
    )
}

#[cfg(test)]
mod tests;
