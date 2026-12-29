//! 한 제출 안에서만 ID 참조를 해석한다. 다른 제출의 이름과 분리된 노드는 사용하지 않는다.
use spinon_core::{
    AttributeName, DomString, HostDocumentSnapshot, HostElement, HostNodeHandle, HostNodeKind,
    NodeId,
};
use std::cell::{Cell, OnceCell};
use std::collections::BTreeMap;

// 문서 브리지에서 허용하는 단일 값과 문서 전체의 UTF-16 단위 수다.
// 같은 대상을 반복해서 가리켜도 이름 확장 비용이 참조 횟수와 본문 길이의 곱으로 커지지 않게 한다.
const VALUE_UNITS: usize = 1_048_576;
const DOCUMENT_UNITS: usize = 16_777_216;

pub(super) struct References<'a> {
    doc: &'a HostDocumentSnapshot,
    has_box: &'a dyn Fn(NodeId) -> bool,
    index: OnceCell<BTreeMap<&'a [u16], HostNodeHandle>>,
    remaining: Cell<usize>,
}

fn attr<'a>(element: &'a HostElement, key: &str) -> Option<&'a DomString> {
    element.attributes().get(&AttributeName::new(None, key)?)
}

fn space(unit: &u16) -> bool {
    matches!(*unit, 9 | 10 | 12 | 13 | 32)
}

impl<'a> References<'a> {
    pub(super) fn new(doc: &'a HostDocumentSnapshot, has_box: &'a dyn Fn(NodeId) -> bool) -> Self {
        Self {
            doc,
            has_box,
            index: OnceCell::new(),
            remaining: Cell::new(DOCUMENT_UNITS),
        }
    }

    fn ids(&self) -> &BTreeMap<&'a [u16], HostNodeHandle> {
        self.index.get_or_init(|| {
            let mut ids = BTreeMap::new();
            let mut stack: Vec<_> = self.doc.root_children().collect();
            stack.reverse();
            while let Some(node) = stack.pop() {
                if let Some(HostNodeKind::Element(el)) = self.doc.node(node).map(|n| n.kind()) {
                    if let Some(id) = attr(el, "id") {
                        ids.entry(id.code_units()).or_insert(node);
                    }
                    if let Some(children) = self.doc.children(node) {
                        let start = stack.len();
                        stack.extend(children);
                        stack[start..].reverse();
                    }
                }
            }
            ids
        })
    }

    pub(super) fn name(&self, element: &HostElement) -> Option<String> {
        let refs = attr(element, "aria-labelledby")?;
        let mut result = String::new();
        let mut budget = VALUE_UNITS.min(self.remaining.get());
        let initial = budget;
        let expanded = (|| {
            for key in refs.code_units().split(space).filter(|s| !s.is_empty()) {
                if let Some(&target) = self.ids().get(key) {
                    let start = result.len();
                    if start != 0 && !result.ends_with(' ') {
                        result.push(' ');
                    }
                    self.append(target, &mut result, &mut budget)?;
                    if result[start..].trim_matches(' ').is_empty() {
                        result.truncate(start);
                    }
                }
            }
            (!result.is_empty()).then_some(result)
        })();
        self.remaining
            .set(self.remaining.get() - (initial - budget));
        expanded
    }

    // 명시적으로 참조한 숨긴 레이블은 읽는다. 보이는 레이블에서 숨긴 자손은 제외한다.
    // 참조 대상의 aria-labelledby를 다시 따라가지 않아 자기 참조와 순환도 한 번만 처리한다.
    fn append(&self, root: HostNodeHandle, out: &mut String, budget: &mut usize) -> Option<()> {
        let hidden = !(self.has_box)(root.id());
        *budget = budget.checked_sub(1)?;
        let mut stack = vec![(root, false)];
        while let Some((node, separator)) = stack.pop() {
            let value = match self.doc.node(node)?.kind() {
                HostNodeKind::Text(text) => text,
                HostNodeKind::Element(el) => {
                    if el.namespace() != "http://www.w3.org/1999/xhtml"
                        || !matches!(
                            el.local_name(),
                            "div" | "span" | "p" | "img" | "input" | "button" | "a" | "ul" | "li"
                        )
                    {
                        continue;
                    }
                    if !hidden && node != root && !(self.has_box)(node.id()) {
                        continue;
                    }
                    let label = match attr(el, "aria-label") {
                        Some(s) if s.code_units().len() > *budget => return None,
                        Some(s) if s.is_only_collapsible_html_whitespace() => {
                            *budget -= s.code_units().len();
                            None
                        }
                        value => value,
                    };
                    if let Some(name) = label {
                        name
                    } else if el.local_name() == "img" {
                        let Some(alt) = attr(el, "alt") else { continue };
                        alt
                    } else if el.local_name() == "input" {
                        // 편집 중인 값과 placeholder를 다른 컨트롤에 전달하지 않는다.
                        continue;
                    } else {
                        *budget = budget.checked_sub(self.doc.node(node)?.children().len())?;
                        let start = stack.len();
                        for (i, child) in self.doc.children(node)?.enumerate() {
                            stack.push((child, (i == 0 && separator) || (hidden && i != 0)));
                        }
                        stack[start..].reverse();
                        continue;
                    }
                }
            };
            *budget = budget.checked_sub(value.code_units().len())?;
            if separator && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            for c in char::decode_utf16(value.code_units().iter().copied()) {
                let c = c.unwrap_or(char::REPLACEMENT_CHARACTER);
                if c.is_ascii_whitespace() {
                    if !out.ends_with(' ') {
                        out.push(' ');
                    }
                } else {
                    out.push(c);
                }
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests;
