//! 스타일 엔진이 반올림한 글자 크기를 선언에 적힌 값으로 되돌립니다.
//!
//! Stylo는 글꼴을 적게 만들려고 글자 크기를 유효 숫자 10비트로 줄입니다. `13.3333px`는 `13.328125px`가 됩니다.
//! Chrome은 줄이지 않으므로 글이 길거나 배율이 크면 글자를 놓는 픽셀이 달라집니다. 상속한 크기는 줄이지 않으므로,
//! 적힌 크기를 가진 부모에게서 상속하는 것처럼 스타일을 한 번 더 계산합니다. `em`으로 적은 다른 길이도 함께
//! 정확해집니다.

use style::context::QuirksMode;
use style::parser::Parse;
use style::properties::{
    CSSWideKeyword, ComputedValues, Importance, LonghandId, PropertyDeclaration,
    PropertyDeclarationBlock, PropertyDeclarationId,
};
use style::rule_tree::{CascadeLevel, CascadeOrigin, StrongRuleNode};
use style::servo_arc::Arc;
use style::shared_lock::{SharedRwLock, StylesheetGuards};
use style::stylesheets::layer_rule::LayerOrder;
use style::stylist::Stylist;
use style::typed_om::{ToTyped, TypedValue};
use style::values::computed::{self, Length};
use style::values::generics::NonNegative;
use style::values::specified::FontSize;
use style::values::specified::font::{FONT_MEDIUM_PX, KeywordInfo};

use super::reverted::Reverted;
use super::source_border::{CssLengthContext, evaluate_length, parse_resolved};

/// 엔진이 반올림했을 때 원래의 글자 크기입니다. `parent`는 이미 되돌린 부모의 스타일이고, `context`의 글자 크기는
/// 쓰지 않습니다.
pub(super) fn unrounded_font_size(
    computed: &ComputedValues,
    parent: Option<&ComputedValues>,
    guards: &StylesheetGuards<'_>,
    context: CssLengthContext,
    quirks_mode: QuirksMode,
) -> Option<Length> {
    let rounded = computed.get_font().clone_font_size().computed_size();
    let parent = parent.map_or(FONT_MEDIUM_PX, |parent| {
        parent.get_font().clone_font_size().computed_size().px()
    });
    // 글꼴이 고정폭으로 바뀌거나 돌아오면 엔진은 Chrome처럼 기준이 되는 크기를 13/16배나 16/13배로 바꾼다.
    let bases = [1.0, 13.0 / 16.0, 16.0 / 13.0].map(|ratio| f64::from(parent) * ratio);
    let mut sizes = bases.into_iter().filter_map(|base| {
        let size = declared_size(computed, guards, base, context, quirks_mode)?;
        Some(Length::new(size as f32))
    });
    // 줄인 값이 모두 다르면 이긴 선언을 잘못 찾은 것이다. 엔진의 값을 그대로 둔다.
    let size = sizes.find(|size| FontSize::quantize_font_size(*size) == rounded)?;
    (size != rounded).then_some(size)
}

/// 글자 크기만 바꾼 스타일입니다. `keyword_info`가 있으면 글꼴을 고정폭으로 바꿀 때 엔진이 크기를 다시 정합니다.
pub(super) fn with_font_size(
    style: &ComputedValues,
    size: Length,
    keyword_info: KeywordInfo,
) -> Arc<ComputedValues> {
    let mut style = style.clone_with_flags(style.flags, None);
    let font_size = computed::FontSize {
        computed_size: NonNegative(size),
        used_size: NonNegative(size),
        keyword_info,
    };
    if let Some(style) = Arc::get_mut(&mut style) {
        style.mutate_font().set_font_size(font_size);
    }
    style
}

/// 진행 중인 전환에 글자 크기를 상속하는 선언을 더합니다. 다른 선언보다 앞서야 해서 전환의 자리를 함께 씁니다.
pub(super) fn inheriting_font_size(
    transition: Option<&PropertyDeclarationBlock>,
) -> PropertyDeclarationBlock {
    let inherit =
        PropertyDeclaration::css_wide_keyword(LonghandId::FontSize, CSSWideKeyword::Inherit);
    let mut block = transition.cloned().unwrap_or_default();
    block.push(inherit, Importance::Normal);
    block
}

/// 전환 단계의 선언을 `block`으로 바꾼 규칙입니다.
pub(super) fn with_transition_rule(
    stylist: &Stylist,
    rules: &StrongRuleNode,
    block: PropertyDeclarationBlock,
    lock: &SharedRwLock,
    guards: &StylesheetGuards<'_>,
) -> StrongRuleNode {
    let block = Arc::new(lock.wrap(block));
    let level = CascadeLevel::new(CascadeOrigin::Transitions);
    let updated = stylist.rule_tree().update_rule_at_level(
        level,
        LayerOrder::root(),
        Some(block.borrow_arc()),
        rules,
        guards,
        &mut false,
    );
    updated.unwrap_or_else(|| rules.clone())
}

fn declared_size(
    computed: &ComputedValues,
    guards: &StylesheetGuards<'_>,
    parent: f64,
    context: CssLengthContext,
    quirks_mode: QuirksMode,
) -> Option<f64> {
    let mut reverted = Reverted::default();
    for rule in computed.rules().self_and_ancestors() {
        let level = rule.cascade_level();
        let Some(source) = rule.style_source() else {
            continue;
        };
        let block = source.read(level.guard(guards));
        // 같은 블록에서는 뒤에 적은 선언이 이긴다.
        let mut declarations = block.declaration_importance_iter().rev();
        let found = declarations.find(|(declaration, importance)| {
            importance.important() == level.is_important()
                && declaration.id() == PropertyDeclarationId::Longhand(LonghandId::FontSize)
        });
        let Some((declaration, _)) = found else {
            continue;
        };
        if reverted.drops(LonghandId::FontSize, declaration, rule) {
            continue;
        }
        let size = match declaration {
            PropertyDeclaration::FontSize(size) => size.clone(),
            PropertyDeclaration::WithVariables(_) => {
                let mut css = String::new();
                declaration.to_css(&mut css).ok()?;
                let variables = computed.custom_properties();
                parse_resolved(&css, variables, quirks_mode, FontSize::parse)?
            }
            _ => return None,
        };
        // 백분율과 `em`은 부모의 글자 크기를 기준으로 한다.
        let context = CssLengthContext {
            font_size_css_px: parent,
            percentage_basis_css_px: Some(parent),
            ..context
        };
        return match size {
            FontSize::Length(length) => match length.to_typed_value()? {
                TypedValue::Numeric(value) => evaluate_length(&value, context),
                _ => None,
            },
            FontSize::Larger => Some(parent * f64::from(1.2_f32)),
            FontSize::Smaller => Some(parent * f64::from(1.0 / 1.2_f32)),
            _ => None,
        };
    }
    // 정하지 않으면 상속한다.
    Some(parent)
}
