//! 지원하지 않는 속성을 초기값으로만 쓰는지 확인합니다.
//!
//! `font`와 `background` 같은 줄임 속성은 쓰지 않은 하위 속성까지 초기값으로 되돌립니다. `transition:none`처럼
//! 기본 모양을 지우는 선언도 많습니다. 이런 선언은 화면을 바꾸지 않으므로 받습니다. `var()`를 넣은 값은
//! 스타일을 계산해야 알 수 있어서, 계산한 값이 초기값과 다른 요소가 있을 때 거부합니다.

use spinon_core::NodeId;
use style::servo_arc::Arc;
use style::{
    logical_geometry::WritingMode,
    properties::{
        ComputedValues, LonghandId, PropertyDeclaration, PropertyDeclarationBlock,
        PropertyDeclarationId,
    },
    shared_lock::SharedRwLockReadGuard,
    stylesheets::CssRule,
};

use super::CssCascadeError;
use crate::{
    stylesheet_registry::{CssOrigin, StylesheetRegistry},
    stylo_dom::StyloDocumentView,
};

/// 짝이 되는 속성이 초기값이면 어떤 값이든 화면을 바꾸지 않는 속성입니다. 짝이 되는 속성은
/// `background-image`, `mask-image`, `transform`, `float`, `animation-name`과 `transition`의 두 시간입니다. 이 속성에
/// 다른 값을 쓰면 그 속성을 거부하므로 여기에 적은 속성은 확인하지 않습니다. `quotes`는 따옴표를 넣는 `content`가,
/// `tab-size`는 그대로 둔 탭이, `caret-color`는 고칠 수 있는 글이 있어야 보이고 모두 거부합니다.
const NO_EFFECT_ALONE: &[&str] = &[
    "background-attachment",
    "background-origin",
    "background-position-x",
    "background-position-y",
    "background-repeat",
    "background-size",
    "transform-origin",
    "clear",
    "caret-color",
    "quotes",
    "tab-size",
    "animation-composition",
    "animation-delay",
    "animation-direction",
    "animation-duration",
    "animation-fill-mode",
    "animation-iteration-count",
    "animation-play-state",
    "animation-range-end",
    "animation-range-start",
    "animation-timeline",
    "animation-timing-function",
    "mask-clip",
    "mask-composite",
    "mask-mode",
    "mask-origin",
    "mask-position-x",
    "mask-position-y",
    "mask-repeat",
    "mask-size",
    "transition-behavior",
    "transition-property",
    "transition-timing-function",
];

/// 초기값이 아니어도 받는 값입니다. 스크롤 막대와 두 번 눌러 확대하기, 스크립트로 스크롤하기, 글을 골라 복사하기가 아직
/// 없어서 화면과 입력이 초기값과 같습니다. `appearance`는 버튼의 모양을 고를 때 쓰고, 컨트롤의 이름을
/// 적으면 `auto`와 같습니다. `overscroll-behavior`는 스크롤할 상자를 고를 때 씁니다.
const SAME_RESULT: &[(&str, &[&str])] = &[
    (
        "appearance",
        &[
            "auto",
            "button",
            "checkbox",
            "listbox",
            "menulist",
            "menulist-button",
            "meter",
            "progress-bar",
            "push-button",
            "radio",
            "searchfield",
            "slider-horizontal",
            "square-button",
            "textarea",
            "textfield",
        ],
    ),
    ("overscroll-behavior-x", &["contain", "none"]),
    ("overscroll-behavior-y", &["contain", "none"]),
    ("scroll-behavior", &["smooth"]),
    ("scrollbar-width", &["none"]),
    ("text-rendering", &["optimizelegibility"]),
    ("touch-action", &["manipulation"]),
    ("user-select", &["all", "none", "text"]),
];

/// 읽을 수 있지만 그리지 못하는 값입니다. 요소를 배치하거나 그릴 때 거부합니다.
const UNDRAWN: &[(&str, &[&str])] = &[
    ("display", &["contents", "inline-table", "table"]),
    ("height", &["stretch"]),
    ("overflow-x", &["clip"]),
    ("overflow-y", &["clip"]),
    ("width", &["stretch"]),
];

/// `@supports`가 묻는 선언 가운데 이 화면에 그릴 수 있는 것입니다.
pub(crate) struct DrawnDeclarations {
    pub(super) initial: Arc<ComputedValues>,
    pub(super) allowed: &'static [&'static str],
}

impl DrawnDeclarations {
    /// `var()`를 넣은 값은 Chrome처럼 언제나 받습니다.
    pub(crate) fn contains(&self, block: &PropertyDeclarationBlock) -> bool {
        let is_drawn = |declaration: &PropertyDeclaration| {
            let PropertyDeclarationId::Longhand(id) = declaration.id() else {
                return true;
            };
            if matches!(declaration, PropertyDeclaration::WithVariables(_))
                || declaration.get_css_wide_keyword().is_some()
            {
                return true;
            }
            let id = id.to_physical(WritingMode::horizontal_tb());
            if id == LonghandId::ClipPath && self.allowed.contains(&"clip-path") {
                return crate::computed_clip_path::supports_declaration(declaration);
            }
            if id == LonghandId::Filter && self.allowed.contains(&"filter") {
                return super::color_filters::supports(declaration);
            }
            let mut value = String::new();
            if declaration.to_css(&mut value).is_err() {
                return false;
            }
            let has = |list: &[(&str, &[&str])]| {
                let known = list.iter().find(|(name, _)| *name == id.name());
                known.is_some_and(|(_, values)| values.contains(&value.as_str()))
            };
            let initial = self
                .initial
                .computed_value_to_string(PropertyDeclarationId::Longhand(id));
            let is_known = self.allowed.contains(&id.name()) && !has(UNDRAWN);
            is_known || value == initial || has(SAME_RESULT)
        };
        !block.is_empty() && block.declarations().iter().all(is_drawn)
    }
}

/// 계산한 값이 초기값이어야 하는 속성과 그 초기값입니다.
pub(super) struct InitialOnly(Vec<(LonghandId, String)>);

impl InitialOnly {
    /// 작성자의 스타일에서 `allowed`에 없고 초기값이 아닐 수 있는 속성을 모읍니다.
    pub(super) fn collect(
        registry: &StylesheetRegistry,
        view: &StyloDocumentView,
        allowed: &[&str],
        initial: &ComputedValues,
        guard: &SharedRwLockReadGuard<'_>,
    ) -> Self {
        let mut found = Self(Vec::new());
        let mut add = |block: &PropertyDeclarationBlock| {
            for declaration in block.declarations() {
                found.add(declaration, allowed, initial);
            }
        };
        for (origin, sheet) in registry.iter_stylo_sheets() {
            if origin == CssOrigin::Author {
                let contents = sheet.0.contents.read_with(guard);
                visit_rules(&contents.rules.read_with(guard).0, guard, &mut add);
            }
        }
        let mut pending = vec![view.root_handle()];
        while let Some(handle) = pending.pop() {
            let element = view.element(handle);
            let inline = element.and_then(|element| element.data().inline_style.as_ref());
            if let Some(inline) = inline {
                add(inline.read_with(guard));
            }
            let children = view.snapshot().children(handle).into_iter().flatten();
            pending.extend(children.filter(|child| view.is_member(*child)));
        }
        found
    }

    fn add(
        &mut self,
        declaration: &PropertyDeclaration,
        allowed: &[&str],
        initial: &ComputedValues,
    ) {
        let PropertyDeclarationId::Longhand(id) = declaration.id() else {
            return;
        };
        // 논리 속성은 글의 방향에 따라 물리 속성의 값을 정한다. 이름이 같은 쪽인지는 여기서 중요하지 않다.
        let id = id.to_physical(WritingMode::horizontal_tb());
        // `unset`과 `inherit`는 초기값인 부모와 자신의 값을 그대로 쓴다.
        // `content`는 가상 요소의 상자를 만들므로 따로 확인한다.
        if allowed.contains(&id.name())
            || id == LonghandId::Content
            || NO_EFFECT_ALONE.contains(&id.name())
            || declaration.get_css_wide_keyword().is_some()
            || self.0.iter().any(|(known, _)| *known == id)
        {
            return;
        }
        let initial = initial.computed_value_to_string(PropertyDeclarationId::Longhand(id));
        let mut value = String::new();
        if declaration.to_css(&mut value).is_err() || value != initial {
            self.0.push((id, initial));
        }
    }

    pub(super) fn check(
        &self,
        computed: &ComputedValues,
        node: NodeId,
    ) -> Result<(), CssCascadeError> {
        for (id, initial) in &self.0 {
            let value = computed.computed_value_to_string(PropertyDeclarationId::Longhand(*id));
            let same = SAME_RESULT.iter().find(|(name, _)| *name == id.name());
            let is_same = same.is_some_and(|(_, values)| values.contains(&value.as_str()));
            if value != *initial && !is_same {
                return Err(CssCascadeError::UnsupportedComputedProperty {
                    node,
                    property: id.name(),
                    value,
                });
            }
        }
        Ok(())
    }
}

fn visit_rules(
    rules: &[CssRule],
    guard: &SharedRwLockReadGuard<'_>,
    add: &mut impl FnMut(&PropertyDeclarationBlock),
) {
    for rule in rules {
        match rule {
            CssRule::Style(rule) => add(rule.read_with(guard).block.read_with(guard)),
            CssRule::NestedDeclarations(rule) => {
                add(rule.read_with(guard).block.read_with(guard));
            }
            _ => {}
        }
        visit_rules(rule.children(guard), guard, add);
    }
}
