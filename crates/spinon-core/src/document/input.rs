//! 한 줄 DOM 입력의 속성은 원문으로 보존하고 편집한 값만 별도로 소유한다.
use super::{
    AttributeName, DocumentErrorKind, DocumentOperation, DocumentRevision, DomString, HostElement,
    SelectionRequest,
};
use crate::NodeId;
use std::borrow::Cow;

impl HostElement {
    pub fn is_text_input(&self) -> bool {
        self.namespace() == "http://www.w3.org/1999/xhtml"
            && self.local_name() == "input"
            && self.attributes().iter().all(|(name, value)| {
                name.namespace().is_some()
                    || name.local_name() != "type"
                    || value.to_string_lossy().eq_ignore_ascii_case("text")
            })
    }

    /// 속성이 곧 값인 종류와 파일 입력에는 별도 문자열을 두지 않는다.
    pub fn uses_current_input_value(kind: &[u16]) -> bool {
        let kind = String::from_utf16_lossy(kind);
        ![
            "button", "checkbox", "hidden", "image", "radio", "reset", "submit", "file",
        ]
        .iter()
        .any(|name| kind.eq_ignore_ascii_case(name))
    }

    pub fn has_input_value_mode(&self) -> bool {
        self.namespace() == "http://www.w3.org/1999/xhtml"
            && self.local_name() == "input"
            && self.attributes().iter().all(|(name, value)| {
                name.namespace().is_some()
                    || name.local_name() != "type"
                    || Self::uses_current_input_value(value.code_units())
            })
    }

    /// 빈 값도 직접 대입했으면 Some이다. 속성과 독립적인 이 상태만 복제한다.
    pub fn edited_input_value(&self) -> Option<&DomString> {
        self.input_value.as_deref()
    }

    /// 현재 값의 UTF-16 단위는 그대로 유지하고 초기값에 포함된 줄바꿈만 뺀다.
    pub fn current_input_value(&self) -> Option<Cow<'_, [u16]>> {
        if !self.has_input_value_mode() {
            return None;
        }
        if let Some(value) = self.edited_input_value() {
            return Some(Cow::Borrowed(value.code_units()));
        }
        let raw = self
            .attributes()
            .iter()
            .find(|(name, _)| name.namespace().is_none() && name.local_name() == "value")
            .map(|(_, value)| value.code_units())
            .unwrap_or_default();
        Some(if raw.iter().any(|unit| matches!(unit, 10 | 13)) {
            Cow::Owned(
                raw.iter()
                    .copied()
                    .filter(|unit| !matches!(unit, 10 | 13))
                    .collect(),
            )
        } else {
            Cow::Borrowed(raw)
        })
    }

    pub(super) fn changed_input_attribute(&mut self, name: &AttributeName) {
        if name.namespace().is_some() {
            return;
        }
        match name.local_name() {
            "type" => {
                self.selection = None;
                if self.input_value.is_some() && !self.has_input_value_mode() {
                    self.input_value = None;
                }
            }
            "value" if self.input_value.is_none() => self.selection = None,
            _ => {}
        }
    }

    pub(super) fn apply_input(
        &mut self,
        id: NodeId,
        revision: DocumentRevision,
        operation: &DocumentOperation,
    ) -> Result<(), DocumentErrorKind> {
        let wrong_kind = || DocumentErrorKind::WrongNodeKind(id);
        match operation {
            DocumentOperation::SetInputValue { value, .. } => {
                let previous = self.current_input_value().ok_or_else(wrong_kind)?;
                if value
                    .code_units()
                    .iter()
                    .any(|unit| matches!(unit, 10 | 13))
                {
                    return Err(DocumentErrorKind::InvalidInputValue(id));
                }
                if previous.as_ref() != value.code_units() {
                    self.selection = None;
                }
                self.input_value = Some(value.clone());
            }
            DocumentOperation::SetCustomValidity { message, .. }
                if self.namespace() == "http://www.w3.org/1999/xhtml"
                    && self.local_name() == "input" =>
            {
                self.custom_validity = (!message.code_units().is_empty()).then(|| message.clone());
            }
            DocumentOperation::SetSelectionRange {
                start,
                end,
                backward,
                ..
            } if self.is_text_input() => {
                let value = self.current_input_value().ok_or_else(wrong_kind)?;
                let length = u32::try_from(value.len()).unwrap_or(u32::MAX);
                let end = (*end).min(length);
                let start = (*start).min(end);
                self.selection = Some(Box::new(SelectionRequest {
                    revision,
                    start,
                    end,
                    backward: *backward && start < end,
                }));
            }
            _ => return Err(wrong_kind()),
        }
        Ok(())
    }
}
