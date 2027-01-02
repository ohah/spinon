//! `::before`와 `::after`가 요소의 내용 앞뒤에 덧붙이는 상자의 스타일과 글을 계산합니다.

use spinon_core::{GeneratedPlace, NodeId};
use style::{
    properties::{ComputedValues, LonghandId, PropertyDeclarationId, StyleBuilder},
    selector_parser::PseudoElement,
    servo_arc::Arc,
    stylist::Stylist,
    values::{
        generics::counters::{Content, ContentItem},
        specified::{Display, box_::DisplayInside},
    },
};

use super::super::{ComputedBlockKind, ComputedGeneratedBox, CssCascadeError};

/// 덧붙이는 순서와 선택자입니다.
pub(super) const PLACES: [(GeneratedPlace, PseudoElement); 2] = [
    (GeneratedPlace::Before, PseudoElement::Before),
    (GeneratedPlace::After, PseudoElement::After),
];

/// `content`가 정한 글입니다. 상자를 만들지 않는 값이면 `None`입니다.
pub(super) fn text(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<Option<String>, CssCascadeError> {
    let Content::Items(content) = computed.clone_content() else {
        return Ok(None);
    };
    let mut text = String::new();
    // 빗금 뒤에 적은 글은 읽어 주기만 하고 그리지 않는다.
    for item in &content.items[..content.alt_start] {
        match item {
            ContentItem::String(part) => text.push_str(part),
            _ => return Err(unsupported(computed, node)),
        }
    }
    Ok(Some(text))
}

/// `content`가 상자를 만드는 값인지 여부입니다.
pub(super) fn has_box(computed: &ComputedValues) -> bool {
    matches!(computed.clone_content(), Content::Items(_))
}

/// 너비가 없는 글자만 담아 띄운 상자인지 여부입니다. sanitize.css는 화면을 읽어 주는 프로그램에 목록임을 알리려고
/// `content:"\200B"; float:left`를 씁니다. 자리도 그림도 없으므로 만들지 않아도 화면이 같습니다.
pub(super) fn is_invisible_float(computed: &ComputedValues, text: &str) -> bool {
    const PLAIN: [(LonghandId, &str); 12] = [
        (LonghandId::Width, "auto"),
        (LonghandId::Height, "auto"),
        (LonghandId::MarginLeft, "0px"),
        (LonghandId::MarginRight, "0px"),
        (LonghandId::PaddingTop, "0px"),
        (LonghandId::PaddingRight, "0px"),
        (LonghandId::PaddingBottom, "0px"),
        (LonghandId::PaddingLeft, "0px"),
        (LonghandId::BorderTopStyle, "none"),
        (LonghandId::BorderRightStyle, "none"),
        (LonghandId::BorderBottomStyle, "none"),
        (LonghandId::BorderLeftStyle, "none"),
    ];
    let is_plain = |(id, value): (LonghandId, &str)| {
        computed.computed_value_to_string(PropertyDeclarationId::Longhand(id)) == value
    };
    computed.get_box().clone_float().is_floating()
        && text.chars().all(|character| character == '\u{200b}')
        && PLAIN.into_iter().all(is_plain)
}

/// flex나 grid 상자에서 `text`를 감쌀 익명 블록의 스타일입니다. 보통 글처럼 배치해도 되면 `None`입니다.
pub(super) fn item_style(
    stylist: &Stylist,
    parent: &ComputedValues,
    text: &str,
) -> Option<Arc<ComputedValues>> {
    let inside = parent.clone_display().inside();
    if !matches!(inside, DisplayInside::Flex | DisplayInside::Grid) || !is_blank(text) {
        return None;
    }
    let device = stylist.device();
    let mut style = StyleBuilder::for_inheritance(device, Some(stylist), Some(parent), None);
    style.mutate_box().set_display(Display::Block);
    Some(style.build())
}

fn is_blank(text: &str) -> bool {
    text.bytes().all(|byte| b" \t\n\r\x0c".contains(&byte))
}

/// 여백을 합치지 않으려고 덧붙인 빈 표를 `flow-root`로 바꿉니다. 글도 꾸밈도 없는 표는 크기가 없어서 둘의 모양이
/// 같습니다. 크기나 꾸밈이 있는 표는 그대로 둡니다.
pub(super) fn replace_empty_table(item: &mut ComputedGeneratedBox) {
    const PLAIN: [(&str, &str); 14] = [
        ("display", "table"),
        ("position", "static"),
        ("width", "auto"),
        ("height", "auto"),
        ("min-width", "auto"),
        ("min-height", "auto"),
        ("padding-top", "0px"),
        ("padding-right", "0px"),
        ("padding-bottom", "0px"),
        ("padding-left", "0px"),
        ("border-top-width", "0px"),
        ("border-right-width", "0px"),
        ("border-bottom-width", "0px"),
        ("border-left-width", "0px"),
    ];
    let properties = &item.style.properties;
    let is_plain = PLAIN
        .iter()
        .all(|(name, value)| properties.get(*name).is_some_and(|own| own == value));
    let is_undecorated = item.style.outline.is_none() && item.style.box_shadows.is_empty();
    if is_plain && is_blank(&item.text) && is_undecorated {
        let display = item.style.properties.get_mut("display");
        display
            .into_iter()
            .for_each(|display| "block".clone_into(display));
        item.style.block_kind = ComputedBlockKind::FlowRoot;
    }
}

/// 보통 요소의 `content`는 그림일 때만 화면을 바꿉니다.
pub(super) fn check_own_content(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<(), CssCascadeError> {
    let Content::Items(content) = computed.clone_content() else {
        return Ok(());
    };
    let mut items = content.items.iter();
    if items.any(|item| matches!(item, ContentItem::Image(_))) {
        return Err(unsupported(computed, node));
    }
    Ok(())
}

fn unsupported(computed: &ComputedValues, node: NodeId) -> CssCascadeError {
    CssCascadeError::UnsupportedComputedProperty {
        node,
        property: "content",
        value: computed
            .computed_value_to_string(PropertyDeclarationId::Longhand(LonghandId::Content)),
    }
}
