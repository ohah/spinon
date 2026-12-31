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
    Email,
    Number,
    NoSelection,
    Attribute,
    DefaultOn,
    File,
}

impl InputKind {
    fn has_current_value(self) -> bool {
        !matches!(self, Self::Attribute | Self::DefaultOn | Self::File)
    }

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
            "button" | "hidden" | "image" | "reset" | "submit" => Self::Attribute,
            "checkbox" | "radio" => Self::DefaultOn,
            "file" => Self::File,
            "email" => Self::Email,
            "number" => Self::Number,
            "date" | "month" | "week" | "time" | "datetime-local" | "range" | "color" => {
                Self::NoSelection
            }
            _ => Self::OtherText,
        }
    }
}

// 속성 원문과 별도로 유지하는 보정 수준이다. 종류를 바꿔도 이미 제거한 공백은 되살리지 않는다.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum InputTrim {
    #[default]
    None,
    Ends,
    Items,
    InvalidNumber,
}

impl InputTrim {
    fn apply(self, value: &[u16]) -> Cow<'_, [u16]> {
        match self {
            Self::None => Cow::Borrowed(value),
            Self::Ends => Cow::Borrowed(HostElement::trim_url_value(value)),
            Self::Items => HostElement::trim_email_list(value),
            Self::InvalidNumber => Cow::Borrowed(&[]),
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
        InputKind::from_units(kind).has_current_value()
    }

    pub fn has_input_value_mode(&self) -> bool {
        self.input_kind().is_some_and(InputKind::has_current_value)
    }

    /// 속성을 값으로 읽는 종류로 전환할 때만 편집한 값을 속성으로 옮긴다.
    pub fn reflects_input_value(kind: &[u16]) -> bool {
        matches!(
            InputKind::from_units(kind),
            InputKind::Attribute | InputKind::DefaultOn
        )
    }

    /// 파일 선택을 제공하지 않으므로 value 속성의 원문을 파일명으로 노출하지 않는다.
    pub fn reflected_input_value(&self) -> &[u16] {
        match self.input_kind() {
            Some(InputKind::Attribute) => self.input_attribute("value").unwrap_or_default(),
            Some(InputKind::DefaultOn) => self.input_attribute("value").unwrap_or(&[111, 110]),
            _ => &[],
        }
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

    /// 맨 앞과 끝 이외에 각 주소에서 제거할 공백도 포함한다.
    pub fn email_list_padding(value: &[u16]) -> usize {
        value
            .split(|&unit| unit == 44)
            .map(|item| item.len() - Self::trim_url_value(item).len())
            .sum()
    }

    /// 빈 항목과 쉼표는 그대로 남겨 형식 오류를 잃지 않는다.
    pub fn trim_email_list(value: &[u16]) -> Cow<'_, [u16]> {
        let removed = Self::email_list_padding(value);
        if removed == 0 {
            return Cow::Borrowed(value);
        }
        let mut out = Vec::with_capacity(value.len() - removed);
        for (i, item) in value.split(|&unit| unit == 44).enumerate() {
            if i != 0 {
                out.push(44);
            }
            out.extend_from_slice(Self::trim_url_value(item));
        }
        Cow::Owned(out)
    }

    pub fn is_email_input(&self) -> bool {
        self.input_kind() == Some(InputKind::Email)
    }

    fn input_trim_kind(&self) -> InputTrim {
        match self.input_kind() {
            Some(InputKind::Email) if self.input_attribute("multiple").is_some() => {
                InputTrim::Items
            }
            Some(InputKind::Url | InputKind::Email) => InputTrim::Ends,
            _ => InputTrim::None,
        }
    }

    /// 유한한 십진수만 허용한다. Rust가 허용하는 맨 앞의 +와 끝의 소수점은 제외한다.
    pub fn is_number_value(value: &[u16]) -> bool {
        matches!(value.first(), Some(45 | 46 | 48..=57))
            && matches!(value.last(), Some(48..=57))
            && String::from_utf16(value).is_ok_and(|text| Self::is_number_text(&text))
    }

    /// 숫자 속성과 현재 값에 같은 문법과 유한 범위를 적용한다.
    pub fn is_number_text(text: &str) -> bool {
        !text.starts_with('+')
            && text.as_bytes().last().is_some_and(u8::is_ascii_digit)
            && text.parse::<f64>().is_ok_and(f64::is_finite)
    }

    pub fn has_invalid_number_default(&self) -> bool {
        self.input_trim == InputTrim::InvalidNumber
    }

    pub fn has_trimmed_input_default(&self) -> bool {
        self.input_trim != InputTrim::None
    }

    pub fn has_trimmed_email_list(&self) -> bool {
        self.input_trim == InputTrim::Items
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
        let raw = self.input_trim.apply(raw);
        if raw.iter().any(|unit| matches!(unit, 10 | 13)) {
            let mut line = raw.into_owned();
            line.retain(|unit| !matches!(unit, 10 | 13));
            Some(Cow::Owned(line))
        } else {
            Some(raw)
        }
    }

    fn adjust_input_value(&mut self, from_current: bool) {
        if self.input_kind() == Some(InputKind::Number) {
            // 초기값을 새로 읽을 때에는 개행 제거 전 원문을 판정한다.
            let value = if from_current {
                self.current_input_value().unwrap_or_default()
            } else {
                Cow::Borrowed(self.input_attribute("value").unwrap_or_default())
            };
            if !value.is_empty() && !Self::is_number_value(&value) {
                if self.input_value.is_some() {
                    self.input_value = Some(DomString::from_utf16(Vec::new()).into());
                } else {
                    self.input_trim = InputTrim::InvalidNumber;
                }
            }
            return;
        }
        let trim = self.input_trim_kind();
        if trim == InputTrim::None {
            return;
        }
        if let Some(value) = self.edited_input_value() {
            let trimmed = trim.apply(value.code_units());
            if trimmed.len() != value.code_units().len() {
                self.input_value = Some(DomString::from_utf16(trimmed.into_owned()).into());
            }
        } else if trim > self.input_trim {
            let raw = self.input_attribute("value").unwrap_or_default();
            if trim.apply(raw).len() != raw.len() {
                self.input_trim = trim;
            }
        }
    }

    pub(super) fn changed_input_attribute(&mut self, name: &AttributeName, from_current: bool) {
        if name.namespace().is_some() {
            return;
        }
        match name.local_name() {
            "type" => {
                self.selection = None;
                let Some(kind) = self.input_kind() else {
                    return;
                };
                if kind.has_current_value() {
                    self.adjust_input_value(from_current);
                } else {
                    self.input_trim = InputTrim::None;
                    if let Some(value) = self.input_value.take()
                        && kind != InputKind::File
                        && !value.code_units().is_empty()
                    {
                        let name = AttributeName::new(None, "value").expect("고정 속성 이름");
                        if !self.attributes.contains_key(&name) {
                            self.attribute_order.push(name.clone());
                        }
                        self.attributes
                            .insert(name, std::sync::Arc::unwrap_or_clone(value));
                    }
                }
            }
            "multiple" if self.is_email_input() => self.adjust_input_value(true),
            "value" if self.input_value.is_none() => {
                self.selection = None;
                self.input_trim = InputTrim::None;
                self.adjust_input_value(false);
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
                    || (self.input_kind() == Some(InputKind::Number)
                        && !value.code_units().is_empty()
                        && !Self::is_number_value(value.code_units()))
                    || self.input_trim_kind().apply(value.code_units()).len()
                        != value.code_units().len()
                {
                    return Err(DocumentErrorKind::InvalidInputValue(id));
                }
                if previous.as_ref() != value.code_units() {
                    self.selection = None;
                }
                self.input_trim = InputTrim::None;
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
