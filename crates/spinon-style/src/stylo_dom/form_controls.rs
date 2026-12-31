//! HTML 폼 컨트롤에서 스타일이 읽는 상태입니다.

mod email_input;
mod number_input;
mod url_input;

use selectors::Element as _;

use super::StyloElement;
use super::element::{atom_text, attribute_name_matches};

/// `disabled`를 적으면 못 쓰게 되는 요소입니다.
const DISABLEABLE: [&str; 7] = [
    "button", "fieldset", "input", "optgroup", "option", "select", "textarea",
];

/// 검사 대상에서 빠져도 값이 빠졌는지는 따로 조회할 수 있다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextValidity {
    pub will_validate: bool,
    pub value_missing: bool,
    pub custom_error: bool,
    pub type_mismatch: bool,
    pub range_underflow: bool,
    pub range_overflow: bool,
    pub step_mismatch: bool,
    pub range_applicable: bool,
}

impl TextValidity {
    pub fn valid(self) -> bool {
        !self.value_missing
            && !self.custom_error
            && !self.type_mismatch
            && !self.range_underflow
            && !self.range_overflow
            && !self.step_mismatch
    }

    pub(super) fn in_range(self) -> Option<bool> {
        (self.will_validate && self.range_applicable)
            .then_some(!self.range_underflow && !self.range_overflow)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputKind {
    Text,
    Date,
    Other,
}

impl<'a> StyloElement<'a> {
    pub(super) fn is_html_button(self) -> bool {
        self.is_html("button")
    }

    pub(super) fn can_be_disabled(self) -> bool {
        DISABLEABLE.iter().any(|name| self.is_html(name))
    }

    /// 못 쓰는 폼 컨트롤인지 여부입니다. 자신의 `disabled` 말고도 못 쓰는 `fieldset`이나 `select` 안에 있는지
    /// 봅니다. `fieldset`의 제목인 첫 `legend` 안에 있는 컨트롤은 그대로 쓸 수 있습니다.
    pub(super) fn is_disabled(self) -> bool {
        if !self.can_be_disabled() {
            return false;
        }
        if self.has_disabled_attribute() {
            return true;
        }
        if self.is_html("optgroup") || self.is_html("option") {
            // 목록에서 고르는 항목은 `fieldset`이 아니라 자신을 담은 목록과 묶음을 따른다.
            let holders = ["optgroup", "select"];
            return std::iter::successors(self.parent_element(), Self::parent_element)
                .filter(|outer| holders.iter().any(|name| outer.is_html(name)))
                .any(Self::is_disabled);
        }
        let mut child = self;
        while let Some(parent) = child.parent_element() {
            if parent.is_html("fieldset")
                && parent.has_disabled_attribute()
                && !child.is_first_legend()
            {
                return true;
            }
            child = parent;
        }
        false
    }

    fn is_first_legend(self) -> bool {
        let mut before = std::iter::successors(self.prev_sibling_element(), |element| {
            element.prev_sibling_element()
        });
        self.is_html("legend") && !before.any(|element| element.is_html("legend"))
    }

    fn is_html(self, name: &str) -> bool {
        self.is_html_element_in_html_document() && atom_text(&self.local_name().0) == name
    }

    fn html_attribute(self, name: &str) -> Option<&'a str> {
        self.data()
            .attributes
            .iter()
            .find(|attr| {
                atom_text(&attr.namespace.0).is_empty()
                    && attribute_name_matches(&attr.local_name, name, true)
            })
            .map(|attr| attr.value.as_str())
    }

    // 읽기 전용과 안내 문구를 지원하는 입력 종류는 서로 다르다.
    // type을 생략하거나 알 수 없는 이름을 쓰면 텍스트 입력이다.
    fn input_kind(self) -> InputKind {
        let name = self.html_attribute("type").unwrap_or("text");
        if [
            "color", "checkbox", "radio", "range", "file", "hidden", "button", "submit", "image",
            "reset",
        ]
        .iter()
        .any(|kind| name.eq_ignore_ascii_case(kind))
        {
            InputKind::Other
        } else if ["date", "datetime-local", "time", "week", "month"]
            .iter()
            .any(|kind| name.eq_ignore_ascii_case(kind))
        {
            InputKind::Date
        } else {
            InputKind::Text
        }
    }

    // HTML 버튼과 필수 조건을 지원하지 않는 입력도 :optional에는 해당한다.
    // 읽기 전용과 비활성 여부는 필수 속성의 적용 여부를 바꾸지 않는다.
    pub(super) fn required_state(self) -> Option<bool> {
        if self.is_html_button() {
            return Some(false);
        }
        if self.is_html("input") {
            let kind = self.html_attribute("type").unwrap_or_default();
            if [
                "hidden", "range", "color", "button", "submit", "reset", "image",
            ]
            .iter()
            .any(|name| kind.eq_ignore_ascii_case(name))
            {
                return Some(false);
            }
        } else if !self.is_html("select") && !self.is_html("textarea") {
            return None;
        }
        Some(self.html_attribute("required").is_some())
    }

    pub(super) fn is_read_write(self) -> bool {
        if self.is_html("input") || self.is_html("textarea") {
            return !self.has_state(stylo_dom::ElementState::DISABLED)
                && !self.is_disabled()
                && self.html_attribute("readonly").is_none()
                && (self.is_html("textarea") || self.input_kind() != InputKind::Other);
        }
        // contenteditable은 가장 가까운 유효한 키워드를 따르며 잘못된 값은 상속한다.
        for el in std::iter::successors(Some(self), |el| el.parent_element()) {
            if !el.is_html_element_in_html_document() {
                return false;
            }
            if let Some(value) = el.html_attribute("contenteditable") {
                if value.is_empty()
                    || value.eq_ignore_ascii_case("true")
                    || value.eq_ignore_ascii_case("plaintext-only")
                {
                    return true;
                }
                if value.eq_ignore_ascii_case("false") {
                    return false;
                }
            }
        }
        false
    }

    // 문서 앱의 한 줄 입력과 같은 조건을 쓰는 문자열 입력이다.
    // 형식과 패턴을 검사하지 못하는 경우 성공으로 보고하지 않는다.
    pub(super) fn text_validity(self) -> Option<TextValidity> {
        if !self.is_html("input") || self.input_kind() != InputKind::Text {
            return None;
        }
        let kind = self.html_attribute("type").unwrap_or_default();
        let number = kind.eq_ignore_ascii_case("number");
        if !number
            && (self.html_attribute("pattern").is_some()
                || self.html_attribute("minlength").is_some())
        {
            return None;
        }
        let editable = self.is_read_write();
        let will_validate = editable
            && !std::iter::successors(self.parent_element(), Self::parent_element)
                .any(|parent| parent.is_html("datalist"));
        let element = self.host_element()?;
        let required = editable && self.html_attribute("required").is_some();
        let mut constraints = number_input::Constraints::default();
        let (value_missing, type_mismatch) =
            if number || kind.eq_ignore_ascii_case("url") || element.is_email_input() {
                // OS 편집기는 text에만 연결된다. 편집 도중 종류가 바뀌면
                // 이전에 저장한 문자열로 새 값의 형식을 판정하지 않는다.
                if self
                    .view
                    .editing
                    .is_some_and(|edit| Some(edit.element) == self.handle())
                {
                    return None;
                }
                let value = element.current_input_value()?;
                let mismatch = if number {
                    constraints =
                        number_input::constraints(&value, |name| self.html_attribute(name));
                    false
                } else if element.is_email_input() {
                    email_input::mismatch(&value, self.html_attribute("multiple").is_some())
                } else {
                    url_input::mismatch(&value)
                };
                (required && value.is_empty(), mismatch)
            } else {
                (required && self.input_value_is_empty(), false)
            };
        Some(TextValidity {
            will_validate,
            value_missing,
            type_mismatch,
            custom_error: element.custom_validity_message().is_some(),
            range_applicable: constraints.range_applicable,
            range_underflow: constraints.underflow,
            range_overflow: constraints.overflow,
            step_mismatch: constraints.mismatch,
        })
    }

    pub(super) fn placeholder_shown(self) -> bool {
        if !self.is_html_element_in_html_document() || self.html_attribute("placeholder").is_none()
        {
            return false;
        }
        if self.is_html("textarea") {
            // textarea의 초기값은 value 속성 대신 자식 텍스트에서 온다.
            let doc = self.view.snapshot();
            let Some(children) = self.handle().and_then(|node| doc.children(node)) else {
                return false;
            };
            for child in children {
                if let Some(spinon_core::HostNodeKind::Text(text)) =
                    doc.node(child).map(|n| n.kind())
                    && !text.code_units().is_empty()
                {
                    return false;
                }
            }
            return true;
        }
        if !self.is_html("input") || self.input_kind() != InputKind::Text {
            return false;
        }
        self.input_value_is_empty()
    }

    fn input_value_is_empty(self) -> bool {
        if let Some(edit) = self.view.editing
            && Some(edit.element) == self.handle()
        {
            return edit.value_is_empty;
        }
        if let Some(el) = self.host_element() {
            if let Some(value) = el.edited_input_value() {
                return value.code_units().is_empty();
            }
            if el.has_trimmed_input_default() {
                return el
                    .current_input_value()
                    .is_some_and(|value| value.is_empty());
            }
        }
        let value = self.html_attribute("value").unwrap_or_default();
        value.bytes().all(|ch| matches!(ch, b'\n' | b'\r'))
    }

    fn has_disabled_attribute(self) -> bool {
        self.html_attribute("disabled").is_some()
    }
}
