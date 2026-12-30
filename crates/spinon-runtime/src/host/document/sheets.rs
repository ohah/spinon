use super::{DocumentBatchOperation as Op, HostDocumentBridge};
use spinon_core::{HostNodeHandle, HostNodeKind, HostParent};
use std::collections::{BTreeMap, BTreeSet};

/// 조회한 연결에만 번호를 준다. 같은 본문을 대입하면 문서 번호가 같아도 시트는 교체된다.
#[derive(Debug, Default)]
pub(super) struct Sheets {
    next: u64,
    observed: BTreeMap<i32, u64>,
}

impl Sheets {
    pub(super) fn retire(&mut self, removed: &[i32]) {
        for id in removed {
            self.observed.remove(id);
        }
    }
}

impl HostDocumentBridge {
    pub(super) fn read_sheet(&mut self, id: i32, field: i32) -> Result<Option<Vec<u16>>, String> {
        if id == 0 && field == 0 {
            let ids = self.sheet_ids()?;
            return Ok(Some(
                serde_json::to_string(&ids)
                    .map_err(|e| e.to_string())?
                    .encode_utf16()
                    .collect(),
            ));
        }
        if id <= 0 || !matches!(field, 0 | 1) {
            return Err("시트 조회 번호가 잘못됐습니다".into());
        }
        let Some(token) = self.sheet_token(id)? else {
            return Ok(None);
        };
        if field == 0 {
            Ok(Some(token.to_string().encode_utf16().collect()))
        } else {
            self.sheet_rules(id).map(Some)
        }
    }

    fn is_sheet(&self, handle: HostNodeHandle) -> bool {
        matches!(self.document.node(handle).map(|node|node.kind()),Some(HostNodeKind::Element(element))
            if element.namespace()=="http://www.w3.org/1999/xhtml"
                && element.local_name()=="style" && crate::session::style_type_is_css(element))
    }

    /// 문서에 연결된 스타일 요소의 순서다. 아직 시트 객체를 요청하지 않은 노드도 포함한다.
    fn sheet_ids(&self) -> Result<Vec<i32>, String> {
        let mut ids = Vec::new();
        let mut stack: Vec<_> = self.document.root_children().collect();
        stack.reverse();
        while let Some(handle) = stack.pop() {
            if self.is_sheet(handle) {
                ids.push(
                    self.external_id(handle)
                        .ok_or("시트 요소의 외부 키가 없습니다")?,
                );
            }
            if let Some(children) = self.document.children(handle) {
                stack.extend(children.collect::<Vec<_>>().into_iter().rev());
            }
        }
        Ok(ids)
    }

    fn sheet_token(&mut self, id: i32) -> Result<Option<u64>, String> {
        let handle = self.handle(id).ok_or("알 수 없는 시트 요소입니다")?;
        if !self.is_sheet(handle) {
            return Ok(None);
        }
        let mut current = handle;
        loop {
            match self.document.parent(current) {
                Some(HostParent::Node(parent)) => current = parent,
                Some(HostParent::Root) => break,
                None => return Ok(None),
            }
        }
        if let Some(token) = self.sheets.observed.get(&id) {
            return Ok(Some(*token));
        }
        let token = self
            .sheets
            .next
            .checked_add(1)
            .ok_or("시트 연결 번호를 모두 사용했습니다")?;
        self.sheets.next = token;
        self.sheets.observed.insert(id, token);
        Ok(Some(token))
    }

    fn sheet_rules(&self, id: i32) -> Result<Vec<u16>, String> {
        let handle = self.handle(id).ok_or("시트를 찾지 못했습니다")?;
        let source = self
            .document
            .text_content(handle)
            .ok_or("시트 본문이 없습니다")?;
        let css = String::from_utf16(source.code_units())
            .map_err(|_| "시트 본문에 잘못된 UTF-16이 있습니다")?;
        let rules = spinon_style::cssom_rules(&css).ok_or("CSS 규칙을 읽지 못했습니다")?;
        let rows: Vec<_> = rules
            .into_iter()
            .map(|r| (r.kind, r.text, r.selector))
            .collect();
        serde_json::to_string(&rows)
            .map(|s| s.encode_utf16().collect())
            .map_err(|e| e.to_string())
    }

    /// 변경 전의 조상을 본다. 분리 후 다시 붙이는 묶음도 예전 연결을 끝낸다.
    /// 커밋에 실패하면 호출자는 이 목록을 버린다.
    pub(super) fn replaced_sheets(&self, ops: &[Op]) -> Vec<i32> {
        if self.sheets.observed.is_empty() {
            return Vec::new();
        }
        let mut changed = BTreeSet::new();
        let mut moved = BTreeSet::new();
        let mut content = BTreeSet::new();
        for op in ops {
            match op {
                Op::SetAttribute { node, name, .. } | Op::RemoveAttribute { node, name }
                    if name.eq_ignore_ascii_case("type") =>
                {
                    changed.insert(*node);
                }
                Op::SetText { node, .. } => {
                    content.insert(*node);
                }
                Op::Append { parent, node }
                | Op::InsertBefore { parent, node, .. }
                | Op::Remove { parent, node } => {
                    moved.insert(*node);
                    content.insert(*parent);
                    if let Some(HostParent::Node(old)) =
                        self.handle(*node).and_then(|h| self.document.parent(h))
                        && let Some(id) = self.external_id(old)
                    {
                        content.insert(id);
                    }
                }
                _ => {}
            }
        }
        for id in content {
            let mut current = self.handle(id);
            while let Some(node) = current {
                if let Some(key) = self.external_id(node)
                    && self.sheets.observed.contains_key(&key)
                {
                    changed.insert(key);
                }
                current = match self.document.parent(node) {
                    Some(HostParent::Node(parent)) => Some(parent),
                    _ => None,
                };
            }
        }
        if !moved.is_empty() {
            for &id in self.sheets.observed.keys() {
                let mut current = self.handle(id);
                while let Some(node) = current {
                    if self
                        .external_id(node)
                        .is_some_and(|key| moved.contains(&key))
                    {
                        changed.insert(id);
                        break;
                    }
                    current = match self.document.parent(node) {
                        Some(HostParent::Node(parent)) => Some(parent),
                        _ => None,
                    };
                }
            }
        }
        changed.into_iter().collect()
    }
}
