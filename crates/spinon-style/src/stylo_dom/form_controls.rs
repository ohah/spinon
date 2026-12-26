//! HTML 폼 컨트롤에서 스타일이 읽는 상태입니다.

use selectors::Element as _;

use super::StyloElement;
use super::element::{atom_text, attribute_name_matches};

/// `disabled`를 적으면 못 쓰게 되는 요소입니다.
const DISABLEABLE: [&str; 7] = [
    "button", "fieldset", "input", "optgroup", "option", "select", "textarea",
];

impl StyloElement<'_> {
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

    fn has_disabled_attribute(self) -> bool {
        self.data().attributes.iter().any(|attribute| {
            atom_text(&attribute.namespace.0).is_empty()
                && attribute_name_matches(&attribute.local_name, "disabled", true)
        })
    }
}
