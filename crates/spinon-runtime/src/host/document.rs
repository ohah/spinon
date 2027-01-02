use spinon_core::HostDocumentSnapshot;
use spinon_core::{HostDocument, HostNodeHandle, OwnerId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

pub(crate) const MAX_BATCH_OPERATIONS: usize = 256;
const MAX_PENDING_EXTERNAL_IDS: usize = MAX_BATCH_OPERATIONS;
const MAX_DOCUMENT_STRING_UNITS: usize = 16_777_216;
const MAX_NAME_UNITS: usize = 1024;
pub(crate) const RENDERER_OWNER: u64 = 2;
const MAX_VALUE_UNITS: usize = 1_048_576;
const MAX_BATCH_STRING_UNITS: usize = 1_048_576;

mod batch;
mod callback;
mod collection;
mod custom_validity;
mod ids;
#[cfg(test)]
mod input_kind_tests;
#[cfg(test)]
mod input_value_tests;
mod query;
mod root_html;
mod selection;
#[cfg(test)]
mod selection_tests;
mod sheets;
mod tap;
pub(crate) use callback::{DocumentCommitCallback, SpinonDocumentReceipt, commit_callback};
#[cfg(test)]
pub(crate) use callback::{
    OP_APPEND, OP_CREATE_ELEMENT, OP_CREATE_TEXT, OP_SET_ATTRIBUTE, OP_SET_TEXT,
    SpinonDocumentOperation,
};
pub(crate) use collection::{DocumentCollectCallback, collect_callback};
pub(crate) use query::{DocumentQueryCallback, query_callback};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DocumentBatchOperation {
    CreateElement {
        id: i32,
        namespace: String,
        name: String,
    },
    CreateText {
        id: i32,
        data: Vec<u16>,
    },
    Append {
        parent: i32,
        node: i32,
    },
    InsertBefore {
        parent: i32,
        node: i32,
        before: i32,
    },
    Remove {
        parent: i32,
        node: i32,
    },
    SetText {
        node: i32,
        data: Vec<u16>,
    },
    SetInputValue {
        node: i32,
        value: Vec<u16>,
    },
    SetAttribute {
        node: i32,
        name: String,
        value: Vec<u16>,
    },
    RemoveAttribute {
        node: i32,
        name: String,
    },
}

#[derive(Debug)]
pub(crate) struct HostDocumentBridge {
    pub(crate) layout: Option<crate::session::DomLayoutReader>,
    document: HostDocument,
    owner: OwnerId,
    renderer: OwnerId,
    handles: BTreeMap<i32, HostNodeHandle>,
    external_ids: BTreeMap<HostNodeHandle, i32>,
    string_usage: BTreeMap<i32, NodeStringUsage>,
    string_units: usize,
    next_external_id: Option<i32>,
    reserved_external_ids: BTreeSet<i32>,
    verified_scan: Option<collection::VerifiedScan>,
    selections: selection::Selections,
    pub(crate) departing_input: Option<i32>,
    active_tap: Option<tap::ActiveTap>,
    sheets: sheets::Sheets,
}

#[derive(Clone, Debug, Default)]
struct NodeStringUsage {
    base_units: usize,
    text_units: usize,
    input_value_units: usize,
    // 주소로 바꾸면 이미 집계한 현재 값에서 이만큼 빠진다.
    input_padding_units: usize,
    list_padding_units: usize,
    // 한 묶음에서 URL을 거쳐 숫자로 바뀌어도 원문을 한 번 더 보유하지 않는다.
    numeric_after_trim: bool,
    email: bool,
    custom_validity_units: usize,
    sheet_units: usize,
    media_units: usize,
    attributes: BTreeMap<String, usize>,
}

impl NodeStringUsage {
    // 목록의 공백에는 양 끝 공백도 포함된다. 단계적으로 전환해도 한 번씩만 뺀다.
    fn trim_input(&mut self, total: &mut usize, list: bool) {
        let removed = if list {
            self.list_padding_units
        } else {
            self.input_padding_units
        };
        self.input_padding_units = 0;
        self.list_padding_units -= removed;
        self.input_value_units -= removed;
        *total -= removed;
    }

    fn total_units(&self) -> Option<usize> {
        self.base_units
            .checked_add(self.text_units)
            .and_then(|total| total.checked_add(self.input_value_units))
            .and_then(|total| total.checked_add(self.custom_validity_units))
            .and_then(|total| total.checked_add(self.sheet_units))
            .and_then(|total| total.checked_add(self.media_units))
            .and_then(|total| {
                self.attributes
                    .values()
                    .try_fold(total, |sum, units| sum.checked_add(*units))
            })
    }
}

struct DocumentStage {
    handles: BTreeMap<i32, HostNodeHandle>,
    external_ids: BTreeMap<HostNodeHandle, i32>,
    string_usage: BTreeMap<i32, NodeStringUsage>,
    string_units: usize,
    reserved: Vec<HostNodeHandle>,
}

pub(crate) fn is_text_input(element: &spinon_core::HostElement) -> bool {
    element.is_text_input()
}

impl HostDocumentBridge {
    pub(crate) fn new() -> Result<Self, String> {
        let document = HostDocument::new().map_err(|error| error.to_string())?;
        let owner = OwnerId::new(1).ok_or_else(|| "문서 소유자 ID가 잘못되었습니다".to_owned())?;
        Ok(Self {
            document,
            layout: None,
            owner,
            renderer: OwnerId::new(RENDERER_OWNER)
                .ok_or_else(|| "렌더러 소유자 ID가 잘못되었습니다".to_owned())?,
            handles: BTreeMap::new(),
            external_ids: BTreeMap::new(),
            string_usage: BTreeMap::new(),
            string_units: 0,
            next_external_id: Some(1),
            reserved_external_ids: BTreeSet::new(),
            verified_scan: None,
            selections: selection::Selections::default(),
            departing_input: None,
            active_tap: None,
            sheets: sheets::Sheets::default(),
        })
    }

    pub(crate) fn commit(
        &mut self,
        operations: &[DocumentBatchOperation],
    ) -> Result<SpinonDocumentReceipt, String> {
        self.commit_for(self.owner, operations)
    }

    pub(crate) fn commit_renderer(
        &mut self,
        operations: &[DocumentBatchOperation],
    ) -> Result<SpinonDocumentReceipt, String> {
        self.commit_for(self.renderer, operations)
    }

    pub(crate) fn presented_text_target(
        &self,
        key: spinon_render::RuntimeRenderKey,
        node: spinon_core::NodeId,
    ) -> Option<i32> {
        self.presented_input_target(key, node, false)
    }

    fn presented_input_target(
        &self,
        key: spinon_render::RuntimeRenderKey,
        node: spinon_core::NodeId,
        allow_readonly: bool,
    ) -> Option<i32> {
        let doc = self.snapshot();
        let handle = *self.external_ids.keys().find(|h| h.id() == node)?;
        if doc.generation() != key.generation()
            || doc.document_revision() != key.document_revision()
            || doc.render_tree_revision() != key.render_tree_revision()
            || !doc.is_connected(handle)
        {
            return None;
        }
        let current = doc.node(handle)?;
        let spinon_core::HostNodeKind::Element(input) = current.kind() else {
            return None;
        };
        if current.owner() != self.renderer
            || !is_text_input(input)
            || input.attributes().keys().any(|attr| {
                attr.namespace().is_none()
                    && (attr.local_name() == "disabled"
                        || (!allow_readonly && attr.local_name() == "readonly"))
            })
        {
            return None;
        }
        self.external_id(handle)
    }

    /// 내부 노드 번호와 JS 키는 예약 후 취소 등으로 서로 다를 수 있다.
    pub(crate) fn presented_target(
        &self,
        key: spinon_render::RuntimeRenderKey,
        node: spinon_core::NodeId,
    ) -> Result<Option<i32>, &'static str> {
        use spinon_core::{HostNodeKind, HostParent};
        let snapshot = self.snapshot();
        if key.generation() != snapshot.generation()
            || key.document_revision() != snapshot.document_revision()
            || key.render_tree_revision() != snapshot.render_tree_revision()
        {
            return Err("문서 버전 불일치");
        }
        let mut handle = self
            .external_ids
            .keys()
            .find(|h| h.id() == node)
            .copied()
            .ok_or("알 수 없는 노드")?;
        if !snapshot.is_connected(handle) {
            return Err("분리된 노드");
        }
        loop {
            let current = snapshot.node(handle).ok_or("누락된 노드")?;
            if current.owner() != self.renderer {
                return Err("다른 소유자");
            }
            if let HostNodeKind::Element(element) = current.kind()
                && element.namespace() == "http://www.w3.org/1999/xhtml"
                && matches!(element.local_name(), "button" | "a")
            {
                if element.local_name() == "button"
                    && element
                        .attributes()
                        .keys()
                        .any(|name| name.namespace().is_none() && name.local_name() == "disabled")
                {
                    return Ok(None);
                }
                return self.external_id(handle).map(Some).ok_or("누락된 JS 키");
            }
            match snapshot.parent(handle) {
                Some(HostParent::Node(parent)) => handle = parent,
                Some(HostParent::Root) => return Ok(None),
                None => return Err("누락된 부모"),
            }
        }
    }

    pub(crate) fn button_external_id(
        &self,
        click: spinon_render::RuntimeButtonClick,
        session: &spinon_render::RuntimeButtonSession,
    ) -> Result<i32, spinon_render::RuntimeButtonInputError> {
        let target = click.into_connected_target(session, &self.snapshot(), self.renderer)?;
        self.external_id(target)
            .ok_or(spinon_render::RuntimeButtonInputError::TargetDetached)
    }

    fn validate_batch(&mut self, operations: &[DocumentBatchOperation]) -> Result<(), String> {
        self.consume_creation_ids(operations)?;
        if operations.len() > MAX_BATCH_OPERATIONS {
            return Err(format!(
                "문서 변경 묶음은 최대 {MAX_BATCH_OPERATIONS}개 작업까지 허용합니다"
            ));
        }
        batch::validate_string_limits(operations)
    }

    fn publish_stage(&mut self, stage: DocumentStage) {
        self.handles = stage.handles;
        self.external_ids = stage.external_ids;
        self.string_usage = stage.string_usage;
        self.string_units = stage.string_units;
    }

    fn commit_for(
        &mut self,
        owner: OwnerId,
        operations: &[DocumentBatchOperation],
    ) -> Result<SpinonDocumentReceipt, String> {
        self.commit_with_range(owner, operations, None)
    }

    fn commit_with_range(
        &mut self,
        owner: OwnerId,
        operations: &[DocumentBatchOperation],
        range: Option<(HostNodeHandle, u32, u32)>,
    ) -> Result<SpinonDocumentReceipt, String> {
        // 변경이 실패하거나 겉보기에는 같은 결과여도 검증 전 상태를 다시 쓰지 않는다.
        self.verified_scan = None;
        self.validate_batch(operations)?;
        let inputs = self.changed_inputs(operations);
        let replaced = self.replaced_sheets(operations);
        let mut stage = DocumentStage {
            handles: self.handles.clone(),
            external_ids: self.external_ids.clone(),
            string_usage: self.string_usage.clone(),
            string_units: self.string_units,
            reserved: Vec::with_capacity(operations.len()),
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            self.build_and_commit(owner, operations, &mut stage, &replaced, range)
        }));
        match result {
            Ok(Ok(receipt)) => {
                self.publish_stage(stage);
                self.sheets.retire(&replaced);
                self.accept_input_changes(inputs);
                self.check_tap_path();
                let mut receipt = SpinonDocumentReceipt::from(receipt);
                receipt.node_count = self.handles.len() as u64;
                Ok(receipt)
            }
            Ok(Err(error)) => {
                for handle in stage.reserved {
                    let _ = self.document.cancel_node_handle_reservation(handle);
                }
                Err(error)
            }
            Err(payload) => {
                for handle in stage.reserved {
                    let _ = self.document.cancel_node_handle_reservation(handle);
                }
                resume_unwind(payload)
            }
        }
    }

    pub(crate) fn snapshot(&self) -> HostDocumentSnapshot {
        self.focus_snapshot(false)
    }

    fn focus_snapshot(&self, leaving: bool) -> HostDocumentSnapshot {
        let snapshot = self.tap_snapshot();
        let Some(next) = self.focused_input().and_then(|id| self.handle(id)) else {
            return snapshot;
        };
        // blur 처리기가 노드를 분리했을 때 다음 입력을 미리 보여 주지 않는다.
        let previous = if leaving {
            let Some(handle) = self.departing_input.and_then(|id| self.handle(id)) else {
                return snapshot;
            };
            Some(handle)
        } else {
            None
        };
        snapshot.with_editor_focus(next, previous)
    }

    #[cfg(feature = "cli-document-style")]
    pub(crate) fn styles_ready(&self) -> Result<bool, ()> {
        let Some(reader) = &self.layout else {
            return Ok(true);
        };
        reader.styles_ready(
            self.document.generation().get(),
            self.document_revision(),
            self.render_tree_revision(),
        )
    }

    pub(crate) fn generation(&self) -> u64 {
        self.document.generation().get()
    }

    pub(crate) fn document_revision(&self) -> u64 {
        self.document.document_revision().get()
    }

    pub(crate) fn render_tree_revision(&self) -> u64 {
        self.document.render_tree_revision().get()
    }

    pub(crate) fn node_count(&self) -> u64 {
        self.handles.len() as u64
    }

    pub(crate) fn external_id(&self, handle: HostNodeHandle) -> Option<i32> {
        self.external_ids.get(&handle).copied()
    }

    /// 이 문서의 노드마다 JS가 쓰는 번호입니다.
    pub(crate) fn external_ids_by_node(&self) -> HashMap<spinon_core::NodeId, i32> {
        let ids = self.external_ids.iter();
        ids.map(|(handle, id)| (handle.id(), *id)).collect()
    }

    pub(crate) fn next_external_id(&mut self) -> Result<i32, String> {
        if self.reserved_external_ids.len() >= MAX_PENDING_EXTERNAL_IDS {
            return Err(format!(
                "QuotaExceededError: 대기 중인 노드 ID는 {MAX_PENDING_EXTERNAL_IDS}개까지 예약할 수 있습니다"
            ));
        }
        let id = self.next_external_id.ok_or_else(|| {
            "QuotaExceededError: 노드 연결 키 공간을 모두 사용했습니다".to_owned()
        })?;
        self.next_external_id = id.checked_add(1);
        self.reserved_external_ids.insert(id);
        Ok(id)
    }

    pub(crate) fn handle(&self, external_id: i32) -> Option<HostNodeHandle> {
        self.handles.get(&external_id).copied()
    }

    pub(crate) fn string_units(&self) -> usize {
        self.string_units
    }
}

#[cfg(test)]
mod callback_tests;
#[cfg(test)]
mod collection_tests;
#[cfg(test)]
mod lifecycle_contract_tests;
#[cfg(test)]
mod limit_tests;
#[cfg(test)]
mod tests;
