//! 한 줄 DOM 입력의 속성은 원문으로 보존하고 편집한 값만 별도로 소유한다.
use super::{
    AttributeName, DocumentErrorKind, DocumentOperation, DocumentRevision, DomString, HostElement,
    SelectionRequest,
};
use crate::NodeId;
use std::borrow::Cow;

// OS 편집기와 DOM의 문자 선택 범위가 다르다. 미등록 키워드는 DOM에서 text가 된다.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InputKind {
    Text,
    OtherText,
    Url,
    NoSelection,
    AttributeOrFile,
}

impl InputKind {
    fn from_units(value: &[u16]) -> Self {
        // 가장 긴 등록 이름은 datetime-local이다. 긴 속성 전체를 매번 변환하지 않는다.
        if value.len() > "datetime-local".len() {
            return Self::OtherText;
        }
        match String::from_utf16_lossy(value)
            .to_ascii_lowercase()
            .as_str()
        {
            "text" => Self::Text,
            "url" => Self::Url,
            "button" | "checkbox" | "hidden" | "image" | "radio" | "reset" | "submit" | "file" => {
                Self::AttributeOrFile
            }
            "email" | "date" | "month" | "week" | "time" | "datetime-local" | "number"
            | "range" | "color" => Self::NoSelection,
            _ => Self::OtherText,
        }
    }
}

impl HostElement {
    fn input_attribute(&self, key: &str) -> Option<&[u16]> {
        self.attributes()
            .iter()
            .find(|(name, _)| name.namespace().is_none() && name.local_name() == key)
            .map(|(_, value)| value.code_units())
    }

    fn input_kind(&self) -> Option<InputKind> {
        if self.namespace() != "http://www.w3.org/1999/xhtml" || self.local_name() != "input" {
            return None;
        }
        Some(
            self.input_attribute("type")
                .map_or(InputKind::Text, InputKind::from_units),
        )
    }

    /// 렌더러와 OS 편집기는 종류가 없거나 명시적으로 text인 입력에만 연결한다.
    pub fn is_text_input(&self) -> bool {
        self.input_kind() == Some(InputKind::Text)
    }

    /// 일반 DOM에서 문자 위치를 지정하고 범위를 교체할 수 있는 종류다.
    pub fn supports_input_selection(&self) -> bool {
        matches!(
            self.input_kind(),
            Some(InputKind::Text | InputKind::OtherText | InputKind::Url)
        )
    }

    pub fn uses_current_input_value(kind: &[u16]) -> bool {
        InputKind::from_units(kind) != InputKind::AttributeOrFile
    }

    pub fn has_input_value_mode(&self) -> bool {
        !matches!(self.input_kind(), None | Some(InputKind::AttributeOrFile))
    }

    /// 주소 종류로 전환할 때 현재 값의 양 끝에서 HTML 공백만 제외한다.
    pub fn trim_url_value(mut value: &[u16]) -> &[u16] {
        while let [9 | 10 | 12 | 13 | 32, rest @ ..] = value {
            value = rest;
        }
        while let [rest @ .., 9 | 10 | 12 | 13 | 32] = value {
            value = rest;
        }
        value
    }

    /// 주소에서 다른 종류로 바뀌어도 다음 초기값 대입까지 원문과 다른 값이 유지된다.
    pub fn has_trimmed_input_default(&self) -> bool {
        self.trimmed_input_default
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
        let raw = self.input_attribute("value").unwrap_or_default();
        let raw = if self.trimmed_input_default {
            Self::trim_url_value(raw)
        } else {
            raw
        };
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

    fn refresh_url_default(&mut self) {
        let value = self.input_attribute("value").unwrap_or_default();
        self.trimmed_input_default = Self::trim_url_value(value).len() != value.len();
    }

    pub(super) fn changed_input_attribute(&mut self, name: &AttributeName) {
        if name.namespace().is_some() {
            return;
        }
        match name.local_name() {
            "type" => {
                self.selection = None;
                match self.input_kind() {
                    Some(InputKind::AttributeOrFile) => {
                        self.input_value = None;
                        self.trimmed_input_default = false;
                    }
                    Some(InputKind::Url) => {
                        if let Some(value) = self.edited_input_value() {
                            let trimmed = Self::trim_url_value(value.code_units());
                            if trimmed.len() != value.code_units().len() {
                                self.input_value = Some(DomString::from_utf16(trimmed).into());
                            }
                        } else {
                            self.refresh_url_default();
                        }
                    }
                    _ => {}
                }
            }
            "value" if self.input_value.is_none() => {
                self.selection = None;
                if self.input_kind() == Some(InputKind::Url) {
                    self.refresh_url_default();
                } else {
                    self.trimmed_input_default = false;
                }
            }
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
                    || (self.input_kind() == Some(InputKind::Url)
                        && Self::trim_url_value(value.code_units()).len()
                            != value.code_units().len())
                {
                    return Err(DocumentErrorKind::InvalidInputValue(id));
                }
                if previous.as_ref() != value.code_units() {
                    self.selection = None;
                }
                self.trimmed_input_default = false;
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
            } if self.supports_input_selection() => {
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
