//! 작성자가 꾸미지 않은 `button`의 기본 모양입니다.
//!
//! 배치에는 UA 스타일시트의 테두리와 안쪽 여백을 쓰고, 그릴 때만 Chrome처럼 얇은 선을 두른 상자로 바꿉니다. 배경이나
//! 테두리, 둥근 모서리를 하나라도 정하면 CSS로 그린 상자가 됩니다.

use style::logical_geometry::WritingMode;
use style::properties::{ComputedValues, LonghandId, PropertyDeclaration, PropertyDeclarationId};
use style::shared_lock::StylesheetGuards;
use style::stylesheets::Origin;
use style::values::computed::Appearance;

use super::reverted::Reverted;
use crate::{ComputedNativeButton, StyloElement};

/// Chrome이 폼 컨트롤에서 바꾸는 `display`입니다. `appearance:none`인 버튼은 바꾸지 않습니다.
pub(super) fn control_display(display: &str) -> Option<&'static str> {
    match display {
        "inline" | "inline-table" => Some("inline-block"),
        "table" | "list-item" => Some("block"),
        _ if display.starts_with("table-") => Some("inline-block"),
        _ => None,
    }
}

pub(super) fn has_control_look(element: StyloElement<'_>, computed: &ComputedValues) -> bool {
    element.is_html_button() && computed.clone_appearance() != Appearance::None
}

pub(super) fn native_button(
    element: StyloElement<'_>,
    computed: &ComputedValues,
    guards: &StylesheetGuards<'_>,
) -> Option<ComputedNativeButton> {
    if !has_control_look(element, computed) {
        return None;
    }
    let mut reverted = Reverted::default();
    let mut rules = computed.rules().self_and_ancestors();
    let is_styled = rules.any(|rule| {
        let level = rule.cascade_level();
        let source = rule.style_source();
        level.origin().origin() == Origin::Author
            && source.is_some_and(|source| {
                let block = source.read(level.guard(guards));
                // 같은 블록에서는 뒤에 적은 선언이 이긴다.
                let mut declarations = block.declaration_importance_iter().rev();
                declarations.any(|(declaration, importance)| {
                    importance.important() == level.is_important()
                        && box_property(declaration)
                            .is_some_and(|id| !reverted.drops(id, declaration, rule))
                })
            })
    });
    (!is_styled).then_some(ComputedNativeButton {
        is_dark: is_dark(computed),
        is_disabled: element.is_disabled(),
    })
}

/// 어두운 화면의 단추인지 여부입니다. UA 스타일시트의 배경색이 `color-scheme`에 따라 이미 갈렸습니다.
fn is_dark(computed: &ComputedValues) -> bool {
    match computed.clone_background_color() {
        style::values::computed::Color::Absolute(color) => color.raw_components()[0] < 0.5,
        _ => false,
    }
}

/// 배경이나 테두리, 모서리를 정하는 선언의 속성입니다. 논리 속성은 같은 종류의 물리 속성으로 바꿉니다. 어느 쪽인지는
/// 여기서 중요하지 않습니다.
fn box_property(declaration: &PropertyDeclaration) -> Option<LonghandId> {
    let PropertyDeclarationId::Longhand(id) = declaration.id() else {
        return None;
    };
    let id = id.to_physical(WritingMode::horizontal_tb());
    BOX.contains(&id).then_some(id)
}

/// Chrome은 `background-repeat`만 정한 버튼에는 기본 모양을 남깁니다.
const BOX: [LonghandId; 29] = [
    LonghandId::BackgroundAttachment,
    LonghandId::BackgroundClip,
    LonghandId::BackgroundColor,
    LonghandId::BackgroundImage,
    LonghandId::BackgroundOrigin,
    LonghandId::BackgroundPositionX,
    LonghandId::BackgroundPositionY,
    LonghandId::BackgroundSize,
    LonghandId::BorderTopColor,
    LonghandId::BorderRightColor,
    LonghandId::BorderBottomColor,
    LonghandId::BorderLeftColor,
    LonghandId::BorderTopStyle,
    LonghandId::BorderRightStyle,
    LonghandId::BorderBottomStyle,
    LonghandId::BorderLeftStyle,
    LonghandId::BorderTopWidth,
    LonghandId::BorderRightWidth,
    LonghandId::BorderBottomWidth,
    LonghandId::BorderLeftWidth,
    LonghandId::BorderTopLeftRadius,
    LonghandId::BorderTopRightRadius,
    LonghandId::BorderBottomRightRadius,
    LonghandId::BorderBottomLeftRadius,
    LonghandId::BorderImageSource,
    LonghandId::BorderImageSlice,
    LonghandId::BorderImageWidth,
    LonghandId::BorderImageOutset,
    LonghandId::BorderImageRepeat,
];
