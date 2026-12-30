use super::{DocumentBatchOperation as Op, HostDocumentBridge};
use spinon_core::{
    DocumentChangeBatch, DocumentOperation, HostNodeHandle, HostNodeKind, HostParent,
};
use std::collections::{BTreeMap, BTreeSet};

/// 조회한 연결에만 번호를 준다. 같은 본문을 대입하면 문서 번호가 같아도 시트는 교체된다.
#[derive(Debug, Default)]
pub(super) struct Sheets {
    next: u64,
    observed: BTreeMap<i32, u64>,
    pub(super) adopted_units: usize,
}

enum SheetEdit {
    Rules { disabled: bool, css: Option<String> },
    Media(String),
}

impl Sheets {
    pub(super) fn retire(&mut self, removed: &[i32]) {
        for id in removed {
            self.observed.remove(id);
        }
    }
}

pub(super) fn encode_tree(rows: Vec<spinon_style::CssomRow>) -> Result<Vec<u16>, String> {
    use spinon_style::{CssomGroup, CssomRow};

    // 세부 조회가 있는 두 그룹만 여섯 번째 칸을 쓴다.
    let mut bytes = vec![b'['];
    for CssomRow {
        depth,
        kind,
        family,
        header,
        declarations,
        group,
    } in rows
    {
        if bytes.len() > 1 {
            bytes.push(b',');
        }
        match group.as_deref() {
            Some(CssomGroup::Container(entries)) => serde_json::to_writer(
                &mut bytes,
                &(depth, kind, family, header, declarations, entries),
            ),
            Some(CssomGroup::Scope { start, end }) => serde_json::to_writer(
                &mut bytes,
                &(depth, kind, family, header, declarations, (start, end)),
            ),
            None => serde_json::to_writer(&mut bytes, &(depth, kind, family, header, declarations)),
        }
        .map_err(|e| e.to_string())?;
    }
    bytes.push(b']');
    String::from_utf8(bytes)
        .map(|s| s.encode_utf16().collect())
        .map_err(|e| e.to_string())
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
        if id <= 0 || !matches!(field, 0..=3) {
            return Err("시트 조회 번호가 잘못됐습니다".into());
        }
        let Some(token) = self.sheet_token(id)? else {
            return Ok(None);
        };
        if field == 0 {
            Ok(Some(token.to_string().encode_utf16().collect()))
        } else if field == 3 {
            let element = self.style_element(id).ok_or("시트 요소가 없습니다")?;
            let text = if let Some(media) = element.stylesheet_media() {
                media.encode_utf16().collect()
            } else {
                element
                    .attributes()
                    .iter()
                    .find_map(|(name, value)| {
                        (name.namespace().is_none()
                            && name.local_name().eq_ignore_ascii_case("media"))
                        .then(|| value.code_units().to_vec())
                    })
                    .unwrap_or_default()
            };
            Ok(Some(text))
        } else {
            self.sheet_rules(id, field == 2).map(Some)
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

    fn style_element(&self, id: i32) -> Option<&spinon_core::HostElement> {
        match self.document.node(self.handle(id)?)?.kind() {
            HostNodeKind::Element(el) if el.local_name() == "style" => Some(el),
            _ => None,
        }
    }

    pub(super) fn sheet_flags(&self, id: i32) -> i32 {
        self.style_element(id).map_or(0, |el| {
            i32::from(el.stylesheet_disabled()) | (i32::from(el.edited_stylesheet().is_some()) << 1)
        })
    }

    /// 노드가 없는 문서 시트는 요소를 수집해도 사라지지 않는다. 각 본문은 독립된 시트다.
    pub(super) fn adopt_sheets(
        &mut self,
        input: &str,
    ) -> Result<super::SpinonDocumentReceipt, String> {
        let sheets: Vec<String> =
            serde_json::from_str(input).map_err(|_| "생성 시트 목록이 잘못됐습니다")?;
        let mut total = self
            .string_units
            .checked_sub(self.sheets.adopted_units)
            .ok_or("생성 시트의 사용량이 잘못됐습니다")?;
        let units = sheets.iter().map(|s| s.encode_utf16().count()).sum();
        super::batch::add_string_units(&mut total, units)?;
        let mut batch = DocumentChangeBatch::new(self.owner, self.document.document_revision());
        batch.push(DocumentOperation::SetAdoptedStyleSheets(sheets.into()));
        let receipt = self.document.commit(batch).map_err(|e| e.to_string())?;
        self.sheets.adopted_units = units;
        self.string_units = total;
        self.verified_scan = None;
        let mut receipt = super::SpinonDocumentReceipt::from(receipt);
        receipt.node_count = self.node_count();
        Ok(receipt)
    }

    // 본문과 별개로 시트에만 쓰는 단일 연산이다. 수명이 끝난 연결에는 쓸 수 없다.
    pub(super) fn edit_sheet(
        &mut self,
        id: i32,
        token: &str,
        disabled: bool,
        css: Option<String>,
    ) -> Result<super::SpinonDocumentReceipt, String> {
        self.change_sheet(id, token, SheetEdit::Rules { disabled, css })
    }

    pub(super) fn edit_sheet_media(
        &mut self,
        id: i32,
        token: &str,
        media: String,
    ) -> Result<super::SpinonDocumentReceipt, String> {
        self.change_sheet(id, token, SheetEdit::Media(media))
    }

    fn change_sheet(
        &mut self,
        id: i32,
        token: &str,
        edit: SheetEdit,
    ) -> Result<super::SpinonDocumentReceipt, String> {
        if !self
            .sheets
            .observed
            .get(&id)
            .is_some_and(|key| key.to_string() == token)
            || self.sheet_token(id)?.is_none()
        {
            return Err("스타일시트의 연결이 바뀌었습니다".into());
        }
        let node = self.handle(id).ok_or("시트 요소가 없습니다")?;
        let owner = self
            .document
            .node(node)
            .ok_or("시트 요소가 사라졌습니다")?
            .owner();
        let usage = self
            .string_usage
            .get_mut(&id)
            .ok_or("시트 사용량이 없습니다")?;
        let (stored, units, operation) = match edit {
            SheetEdit::Rules { disabled, css } => (
                &mut usage.sheet_units,
                css.as_deref().map_or(0, |s| s.encode_utf16().count()),
                DocumentOperation::SetStyleSheet {
                    node,
                    css: css.map(Into::into),
                    disabled,
                },
            ),
            SheetEdit::Media(media) => (
                &mut usage.media_units,
                media.encode_utf16().count(),
                DocumentOperation::SetStyleSheetMedia {
                    node,
                    media: Some(media.into()),
                },
            ),
        };
        let mut total = self
            .string_units
            .checked_sub(*stored)
            .ok_or("시트 사용량이 잘못됐습니다")?;
        super::batch::add_string_units(&mut total, units)?;
        let mut batch = DocumentChangeBatch::new(owner, self.document.document_revision());
        batch.push(operation);
        let receipt = self.document.commit(batch).map_err(|e| e.to_string())?;
        *stored = units;
        self.string_units = total;
        self.verified_scan = None;
        let mut receipt = super::SpinonDocumentReceipt::from(receipt);
        receipt.node_count = self.node_count();
        Ok(receipt)
    }

    /// 연결 교체와 원래 변경을 같은 묶음에서 처리한다. 실패 시 사용량과 규칙도 함께 되돌린다.
    pub(super) fn reset_edited_sheets(
        &self,
        batch: &mut DocumentChangeBatch,
        stage: &mut super::DocumentStage,
        replaced: &[i32],
    ) -> Result<(), String> {
        for &id in replaced {
            let media = self
                .style_element(id)
                .is_some_and(|e| e.stylesheet_media().is_some());
            if self.sheet_flags(id) == 0 && !media {
                continue;
            }
            let node = self.handle(id).ok_or("교체할 시트가 없습니다")?;
            let usage = stage
                .string_usage
                .get_mut(&id)
                .ok_or("시트 사용량이 없습니다")?;
            stage.string_units = stage
                .string_units
                .checked_sub(usage.sheet_units)
                .ok_or("시트 사용량이 잘못됐습니다")?;
            usage.sheet_units = 0;
            if media {
                stage.string_units = stage
                    .string_units
                    .checked_sub(usage.media_units)
                    .ok_or("시트 매체 조건 사용량이 잘못됐습니다")?;
                usage.media_units = 0;
                batch.push(DocumentOperation::SetStyleSheetMedia { node, media: None });
            }
            batch.push(DocumentOperation::SetStyleSheet {
                node,
                css: None,
                disabled: false,
            });
        }
        Ok(())
    }

    fn sheet_rules(&self, id: i32, tree: bool) -> Result<Vec<u16>, String> {
        let handle = self.handle(id).ok_or("시트를 찾지 못했습니다")?;
        let css = if let Some(css) = self.style_element(id).and_then(|e| e.edited_stylesheet()) {
            css.to_owned()
        } else {
            let source = self
                .document
                .text_content(handle)
                .ok_or("시트 본문이 없습니다")?;
            String::from_utf16(source.code_units())
                .map_err(|_| "시트 본문에 잘못된 UTF-16이 있습니다")?
        };
        if tree {
            return encode_tree(
                spinon_style::cssom_rule_tree(&css).ok_or("중첩 규칙 목록을 읽지 못했습니다")?,
            );
        }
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
