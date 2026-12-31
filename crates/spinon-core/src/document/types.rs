use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    num::NonZeroU64,
    sync::{Mutex, OnceLock},
};

use crate::NodeId;

use super::ParentRef;

static NEXT_DOCUMENT_GENERATION: OnceLock<Mutex<u64>> = OnceLock::new();

/// 한 번의 앱 런타임에 해당하는 문서 세대 식별자입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DocumentGeneration(NonZeroU64);

impl DocumentGeneration {
    pub const fn get(self) -> u64 {
        self.0.get()
    }

    pub(super) fn allocate() -> Option<Self> {
        let mut next = NEXT_DOCUMENT_GENERATION
            .get_or_init(|| Mutex::new(1))
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let value = NonZeroU64::new(*next)?;
        *next = value.get().checked_add(1).unwrap_or(0);
        Some(Self(value))
    }
}

/// 논리 문서 상태의 revision입니다.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DocumentRevision(pub(super) u64);

impl DocumentRevision {
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// 연결 표시 트리 입력의 revision입니다.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RenderTreeRevision(pub(super) u64);

impl RenderTreeRevision {
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// 문서 트리 하위 영역을 쓰는 DOM 또는 프레임워크 어댑터입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OwnerId(NonZeroU64);

impl OwnerId {
    pub const fn new(value: u64) -> Option<Self> {
        match NonZeroU64::new(value) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// 스크립트에서 오가는 DOM 문자열을 UTF-16 코드 단위 그대로 보관합니다.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DomString(Vec<u16>);

impl DomString {
    pub fn from_utf16(units: impl Into<Vec<u16>>) -> Self {
        Self(units.into())
    }

    pub fn from_rust_str(value: &str) -> Self {
        Self(value.encode_utf16().collect())
    }

    pub fn code_units(&self) -> &[u16] {
        &self.0
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf16_lossy(&self.0)
    }

    /// CSS `white-space: normal`에서 접히는 HTML 공백만 포함하는지 반환합니다.
    pub fn is_only_collapsible_html_whitespace(&self) -> bool {
        self.0
            .iter()
            .all(|unit| matches!(*unit, 0x0009 | 0x000a | 0x000c | 0x000d | 0x0020))
    }

    pub(super) fn append(&mut self, other: &Self) {
        self.0.extend_from_slice(&other.0);
    }
}

#[cfg(test)]
mod dom_string_tests {
    use super::DomString;

    #[test]
    fn collapsible_html_whitespace_uses_the_css_ascii_set() {
        assert!(DomString::from(" \t\n\r\u{000c}").is_only_collapsible_html_whitespace());
        assert!(DomString::from("").is_only_collapsible_html_whitespace());
        assert!(!DomString::from("\u{00a0}").is_only_collapsible_html_whitespace());
        assert!(!DomString::from("\u{2003}").is_only_collapsible_html_whitespace());
        assert!(!DomString::from("x ").is_only_collapsible_html_whitespace());
    }
}

impl From<&str> for DomString {
    fn from(value: &str) -> Self {
        Self::from_rust_str(value)
    }
}

impl From<String> for DomString {
    fn from(value: String) -> Self {
        Self::from_rust_str(&value)
    }
}

/// 앱 런타임 세대 안에서 노드를 가리키는 핸들입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HostNodeHandle {
    pub(super) generation: DocumentGeneration,
    pub(super) id: NodeId,
}

impl HostNodeHandle {
    pub const fn generation(self) -> DocumentGeneration {
        self.generation
    }

    pub const fn id(self) -> NodeId {
        self.id
    }
}

/// 삽입 또는 제거 대상이 되는 앱 루트나 요소입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HostParent {
    Root,
    Node(HostNodeHandle),
}

/// namespace와 로컬 이름으로 식별하는 속성 이름입니다.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeName {
    namespace: Option<String>,
    local_name: String,
}

impl AttributeName {
    pub fn new(namespace: Option<String>, local_name: impl Into<String>) -> Option<Self> {
        let local_name = local_name.into();
        // 이름공간 없는 속성은 HTML 공백만 구분한다. 생성 문법과 대소문자는 작성자가 정한다.
        let valid = if namespace.is_none() {
            !local_name.is_empty() && !local_name.contains(['\0', '\t', '\n', '\u{c}', '\r', ' '])
        } else {
            valid_name(&local_name)
        };
        valid.then_some(Self {
            namespace,
            local_name,
        })
    }

    pub fn namespace(&self) -> Option<&str> {
        self.namespace.as_deref()
    }

    pub fn local_name(&self) -> &str {
        &self.local_name
    }
}

/// 첫 선택자·스타일 연동에서 읽을 수 있는 요소 상태입니다.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ElementState {
    Hover,
    Active,
    Focus,
    FocusVisible,
    FocusWithin,
    Disabled,
    Checked,
}

/// 노드의 종류와 그 종류에 해당하는 초기 데이터를 보관합니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostNodeKind {
    Element(HostElement),
    Text(DomString),
}

/// 요소의 namespace·로컬 이름·속성·상태입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostElement {
    pub(super) namespace: String,
    pub(super) local_name: String,
    pub(super) attributes: BTreeMap<AttributeName, DomString>,
    pub(super) attribute_order: Vec<AttributeName>,
    pub(super) states: BTreeSet<ElementState>,
    pub(super) selection: Option<Box<SelectionRequest>>,
    pub(super) input_value: Option<std::sync::Arc<DomString>>,
    pub(super) input_trim: super::input::InputTrim,
    pub(super) custom_validity: Option<std::sync::Arc<DomString>>,
    pub(super) stylesheet: Option<Box<SheetState>>,
}

/// 사용자가 움직인 선택을 다시 덮어쓰지 않도록 요청 당시의 문서 번호를 보관합니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectionRequest {
    pub revision: DocumentRevision,
    pub start: u32,
    pub end: u32,
    pub backward: bool,
}

/// HTML style 요소의 원문과 독립적인 현재 연결의 규칙과 활성 상태 및 매체 조건이다.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct SheetState {
    pub media: Option<std::sync::Arc<str>>,
    pub css: Option<std::sync::Arc<str>>,
    pub disabled: bool,
}

impl HostElement {
    pub fn edited_stylesheet(&self) -> Option<&str> {
        self.stylesheet.as_ref()?.css.as_deref()
    }

    /// 시트에서 목록을 편집한 경우만 반환한다. 빈 조건은 속성과 무관하게 항상 적용한다.
    pub fn stylesheet_media(&self) -> Option<&str> {
        self.stylesheet.as_ref()?.media.as_deref()
    }

    pub fn stylesheet_disabled(&self) -> bool {
        self.stylesheet.as_ref().is_some_and(|sheet| sheet.disabled)
    }

    /// 앱이 지정한 입력 오류입니다. 빈 문자열로 해제하면 문구를 보관하지 않습니다.
    pub fn custom_validity_message(&self) -> Option<&DomString> {
        self.custom_validity.as_deref()
    }

    /// 편집기가 현재 갖고 있는 선택은 별도로 관리합니다.
    pub fn selection_request(&self) -> Option<SelectionRequest> {
        self.selection.as_deref().copied()
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn local_name(&self) -> &str {
        &self.local_name
    }

    /// HTML의 `br`인지 확인합니다. `br`은 상자를 만들지 않고 줄을 바꿉니다.
    pub fn is_html_line_break(&self) -> bool {
        self.namespace == "http://www.w3.org/1999/xhtml" && self.local_name == "br"
    }

    pub fn attributes(&self) -> &BTreeMap<AttributeName, DomString> {
        &self.attributes
    }

    /// DOM의 이름 조회와 복제는 등록 순서를 따른다. 스타일 조회용 맵은 키 순서를 유지한다.
    pub fn attribute_names(&self) -> &[AttributeName] {
        &self.attribute_order
    }

    pub fn attribute(&self, name: &AttributeName) -> Option<&DomString> {
        self.attributes.get(name)
    }

    pub fn has_state(&self, state: ElementState) -> bool {
        self.states.contains(&state)
    }

    pub fn states(&self) -> impl Iterator<Item = ElementState> + '_ {
        self.states.iter().copied()
    }
}

/// 문서의 요소·텍스트 노드입니다. 부모와 자식 연결은 문서 snapshot을 통해 읽습니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostNode {
    pub(super) id: NodeId,
    pub(super) owner: OwnerId,
    pub(super) parent: Option<ParentRef>,
    pub(super) children: Vec<NodeId>,
    pub(super) kind: HostNodeKind,
}

impl HostNode {
    pub const fn id(&self) -> NodeId {
        self.id
    }

    pub const fn owner(&self) -> OwnerId {
        self.owner
    }

    pub fn kind(&self) -> &HostNodeKind {
        &self.kind
    }

    pub fn children(&self) -> &[NodeId] {
        &self.children
    }
}

/// 한 묶음에서 실행할 원자 문서 변경입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocumentOperation {
    CreateElement {
        node: HostNodeHandle,
        namespace: String,
        local_name: String,
    },
    CreateText {
        node: HostNodeHandle,
        data: DomString,
    },
    InsertBefore {
        parent: HostParent,
        node: HostNodeHandle,
        before: Option<HostNodeHandle>,
    },
    RemoveChild {
        parent: HostParent,
        node: HostNodeHandle,
    },
    SetTextData {
        node: HostNodeHandle,
        data: DomString,
    },
    SetAttribute {
        node: HostNodeHandle,
        name: AttributeName,
        value: DomString,
    },
    RemoveAttribute {
        node: HostNodeHandle,
        name: AttributeName,
    },
    /// 초기 속성을 보존하고 한 줄 입력의 현재 값을 대입합니다.
    SetInputValue {
        node: HostNodeHandle,
        value: std::sync::Arc<DomString>,
    },
    /// 입력값과 선택을 유지하며 요소에 연결된 오류 문구만 변경합니다.
    SetCustomValidity {
        node: HostNodeHandle,
        message: std::sync::Arc<DomString>,
    },
    /// 한 줄 텍스트 입력에 UTF-16 단위의 선택을 요청합니다.
    SetSelectionRange {
        node: HostNodeHandle,
        start: u32,
        end: u32,
        backward: bool,
    },
    /// 편집한 CSS가 없으면 원문을 사용한다. 빈 문자열은 모든 규칙을 삭제한 상태다.
    SetStyleSheet {
        node: HostNodeHandle,
        css: Option<std::sync::Arc<str>>,
        disabled: bool,
    },
    /// 매체 조건만 교체한다. None이면 원래 HTML 속성을 따른다.
    SetStyleSheetMedia {
        node: HostNodeHandle,
        media: Option<std::sync::Arc<str>>,
    },
    /// 문서 전체에 연결한 생성 시트의 현재 적용 순서를 한 번에 교체한다.
    SetAdoptedStyleSheets(std::sync::Arc<[String]>),
    SetElementState {
        node: HostNodeHandle,
        state: ElementState,
        enabled: bool,
    },
}

/// 한 OwnerId가 제출하는 변경 묶음입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentChangeBatch {
    pub(super) owner: OwnerId,
    pub(super) base_revision: DocumentRevision,
    pub(super) operations: Vec<DocumentOperation>,
}

impl DocumentChangeBatch {
    pub fn new(owner: OwnerId, base_revision: DocumentRevision) -> Self {
        Self {
            owner,
            base_revision,
            operations: Vec::new(),
        }
    }

    pub const fn owner(&self) -> OwnerId {
        self.owner
    }

    pub const fn base_revision(&self) -> DocumentRevision {
        self.base_revision
    }

    pub fn operations(&self) -> &[DocumentOperation] {
        &self.operations
    }

    pub fn push(&mut self, operation: DocumentOperation) -> &mut Self {
        self.operations.push(operation);
        self
    }
}

/// 문서 전체 변경을 원자적으로 거부하거나 확정한 결과입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentReceipt {
    pub(super) previous_document_revision: DocumentRevision,
    pub(super) document_revision: DocumentRevision,
    pub(super) previous_render_tree_revision: RenderTreeRevision,
    pub(super) render_tree_revision: RenderTreeRevision,
    pub(super) changed: bool,
}

impl DocumentReceipt {
    pub const fn previous_document_revision(self) -> DocumentRevision {
        self.previous_document_revision
    }

    pub const fn document_revision(self) -> DocumentRevision {
        self.document_revision
    }

    pub const fn previous_render_tree_revision(self) -> RenderTreeRevision {
        self.previous_render_tree_revision
    }

    pub const fn render_tree_revision(self) -> RenderTreeRevision {
        self.render_tree_revision
    }

    pub const fn changed(self) -> bool {
        self.changed
    }
}

/// 문서 변경을 거부한 이유입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocumentErrorKind {
    StaleRevision {
        expected: DocumentRevision,
        actual: DocumentRevision,
    },
    StaleGeneration {
        expected: u64,
        actual: u64,
    },
    NodeIdExhausted,
    GenerationExhausted,
    RevisionExhausted,
    UnreservedNodeId(NodeId),
    DuplicateNodeId(NodeId),
    UnknownNode(NodeId),
    DuplicateCollectionRoot(NodeId),
    InvalidCollectionGraph,
    CollectionAllocationFailed,
    StaleCollectionPlan,
    InvalidName,
    InvalidParent(NodeId),
    InvalidReference(NodeId),
    NotFound(NodeId),
    WrongNodeKind(NodeId),
    InvalidInputValue(NodeId),
    OwnershipConflict {
        node: NodeId,
        expected: OwnerId,
        actual: OwnerId,
    },
    Hierarchy {
        node: NodeId,
        parent: NodeId,
    },
}

/// 실패한 변경 묶음과 작업 위치를 보관합니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentError {
    pub(super) operation_index: Option<usize>,
    pub(super) kind: DocumentErrorKind,
}

impl DocumentError {
    pub const fn operation_index(&self) -> Option<usize> {
        self.operation_index
    }

    pub const fn kind(&self) -> &DocumentErrorKind {
        &self.kind
    }

    pub(super) fn batch(kind: DocumentErrorKind) -> Self {
        Self {
            operation_index: None,
            kind,
        }
    }

    pub(super) fn operation(index: usize, kind: DocumentErrorKind) -> Self {
        Self {
            operation_index: Some(index),
            kind,
        }
    }
}

impl fmt::Display for DocumentErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleRevision { expected, actual } => {
                write!(
                    formatter,
                    "문서 revision이 다릅니다: 요청 {}, 현재 {}",
                    expected.get(),
                    actual.get()
                )
            }
            Self::StaleGeneration { expected, actual } => {
                write!(
                    formatter,
                    "문서 세대가 다릅니다: 요청 {expected}, 현재 {actual}"
                )
            }
            Self::NodeIdExhausted => formatter.write_str("노드 ID가 모두 사용되었습니다"),
            Self::GenerationExhausted => formatter.write_str("문서 세대 ID가 모두 사용되었습니다"),
            Self::RevisionExhausted => formatter.write_str("문서 revision이 모두 사용되었습니다"),
            Self::UnreservedNodeId(id) => write!(formatter, "예약하지 않은 노드 ID입니다: {id}"),
            Self::DuplicateNodeId(id) => write!(formatter, "이미 생성된 노드 ID입니다: {id}"),
            Self::UnknownNode(id) => write!(formatter, "노드를 찾을 수 없습니다: {id}"),
            Self::DuplicateCollectionRoot(id) => {
                write!(formatter, "노드 {id}가 회수 root 목록에 중복되었습니다")
            }
            Self::InvalidCollectionGraph => {
                formatter.write_str("노드 회수 중 문서 그래프의 연결 무결성이 잘못되었습니다")
            }
            Self::CollectionAllocationFailed => {
                formatter.write_str("노드 회수용 임시 저장 공간을 확보하지 못했습니다")
            }
            Self::StaleCollectionPlan => {
                formatter.write_str("문서가 바뀌어 이전 노드 회수 계획을 적용할 수 없습니다")
            }
            Self::InvalidName => {
                formatter.write_str("이름은 비어 있거나 공백·NUL을 포함할 수 없습니다")
            }
            Self::InvalidParent(id) => write!(formatter, "요소가 아닌 부모 노드입니다: {id}"),
            Self::InvalidReference(id) => {
                write!(formatter, "지정 부모의 직접 자식이 아닙니다: {id}")
            }
            Self::NotFound(id) => write!(formatter, "부모의 직접 자식이 아닙니다: {id}"),
            Self::InvalidInputValue(id) => {
                write!(formatter, "한 줄 입력값에 줄바꿈이 있습니다: {id}")
            }
            Self::WrongNodeKind(id) => write!(formatter, "요청한 종류의 노드가 아닙니다: {id}"),
            Self::OwnershipConflict {
                node,
                expected,
                actual,
            } => write!(
                formatter,
                "노드 {node}의 소유자가 요청 {expected:?}와 다릅니다: 실제 {actual:?}"
            ),
            Self::Hierarchy { node, parent } => {
                write!(
                    formatter,
                    "노드 {node}를 자신의 하위 노드 {parent}에 연결할 수 없습니다"
                )
            }
        }
    }
}

impl fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.operation_index {
            Some(index) => write!(
                formatter,
                "문서 변경 {index}에서 거부했습니다: {}",
                self.kind
            ),
            None => write!(formatter, "문서 변경을 거부했습니다: {}", self.kind),
        }
    }
}

impl Error for DocumentError {}

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name
            .chars()
            .any(|character| character.is_whitespace() || character == '\0')
}
