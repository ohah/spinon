//! `display:-webkit-box`에서 `-webkit-line-clamp`로 보일 줄의 수와, 글자를 칠할 색을 읽습니다.

use std::num::NonZeroU32;

use cssparser::{Parser, Token};
use style::{
    Atom,
    color::AbsoluteColor,
    context::QuirksMode,
    custom_properties::Name,
    parser::{Parse, ParserContext},
    properties::ComputedValues,
    stylesheets::{Origin, UrlExtraData},
    stylist::Stylist,
    values::specified::{Color, Integer},
};
use style_traits::ParsingMode;
use url::Url;

use crate::webkit_box_css::{ALIGN, DISPLAY, FILL, LINES, ORIENT, PACK, SKIP_INK};

pub(super) enum WebkitBox {
    /// 줄 수를 정한 상자. Chrome은 `flow-root`로 배치한다.
    Clamped(NonZeroU32),
    /// 자식을 위에서부터 쌓고 너비를 채우는 상자. 글만 있으면 블록과 같다.
    Column,
    /// 자식을 옆으로 늘어놓거나 다르게 맞추는 상자
    Other,
}

/// 줄 수와 맞추는 방법을 자손에게 이어지지 않는 속성으로 등록합니다.
pub(super) fn register_properties(stylist: &mut Stylist) {
    let Ok(url) = Url::parse("https://spinon.invalid/") else {
        return;
    };
    let url = UrlExtraData::from(url);
    for name in [LINES, ORIENT, PACK, ALIGN] {
        stylist.register_custom_property(&url, name, "*", false, None);
    }
}

/// `display:-webkit-box`인 요소이면 어떻게 배치하는지 정합니다.
pub(super) fn webkit_box(computed: &ComputedValues) -> Option<WebkitBox> {
    let is_marked = custom_value(computed, DISPLAY).is_some_and(|value| value == "box");
    let is_webkit_box = is_marked && computed.clone_display().is_list_item();
    is_webkit_box.then(|| {
        let is_one_of = |name, words: &[&str]| {
            let value = custom_value(computed, name)?;
            Some(words.iter().any(|word| value.eq_ignore_ascii_case(word)))
        };
        if !is_one_of(ORIENT, &["block-axis", "vertical"]).unwrap_or(false) {
            return WebkitBox::Other;
        }
        let lines = custom_value(computed, LINES);
        if let Some(lines) = lines.and_then(|value| line_count(&value)) {
            return WebkitBox::Clamped(lines);
        }
        let is_plain = is_one_of(PACK, &["start"]).unwrap_or(true)
            && is_one_of(ALIGN, &["stretch"]).unwrap_or(true);
        if is_plain {
            WebkitBox::Column
        } else {
            WebkitBox::Other
        }
    })
}

/// 밑줄이 글자의 획을 피하지 않는지 여부입니다. `text-decoration-skip-ink:none`입니다.
pub(super) fn crosses_ink(computed: &ComputedValues) -> bool {
    custom_value(computed, SKIP_INK).is_some_and(|value| value.eq_ignore_ascii_case("none"))
}

/// `-webkit-text-fill-color`로 정한 글자의 색입니다. `currentcolor`이면 글자색을 그대로 쓰므로 없습니다. 읽지 못하면 값을
/// 돌려줍니다.
pub(super) fn text_fill(computed: &ComputedValues) -> Result<Option<AbsoluteColor>, String> {
    let Some(value) = custom_value(computed, FILL) else {
        return Ok(None);
    };
    let color = with_context(|context| {
        let mut input = Parser::new(&value);
        let color = input.parse_entirely(|input| Color::parse(context, input));
        color.ok()?.to_computed_color(None).ok()
    });
    let color = color.flatten().ok_or(value)?;
    Ok((!color.is_currentcolor()).then(|| computed.resolve_color(&color)))
}

fn custom_value(computed: &ComputedValues, name: &str) -> Option<String> {
    let name = Name::from(Atom::from(name.strip_prefix("--")?));
    let value = computed.custom_properties().get_for_cssom(&name)?;
    Some(value.to_variable_value().css_text().trim().to_owned())
}

/// 계산식의 결과는 반올림하고, 1보다 작으면 1로 봅니다. 그냥 쓴 수는 1보다 작으면 효과가 없습니다.
fn line_count(value: &str) -> Option<NonZeroU32> {
    let is_literal = matches!(Parser::new(value).next(), Ok(Token::Number { .. }));
    let lines = with_context(|context| {
        let mut input = Parser::new(value);
        let lines = input.parse_entirely(|input| Integer::parse(context, input));
        lines.ok()?.resolve()
    });
    let lines = lines.flatten()?;
    let lines = if is_literal { lines } else { lines.max(1) };
    NonZeroU32::new(u32::try_from(lines).ok()?)
}

/// 작성자의 스타일에서처럼 값을 읽습니다.
fn with_context<T>(parse: impl FnOnce(&ParserContext) -> T) -> Option<T> {
    let url = UrlExtraData::from(Url::parse("https://spinon.invalid/").ok()?);
    let context = ParserContext::new(
        Origin::Author,
        &url,
        None,
        ParsingMode::DEFAULT,
        QuirksMode::NoQuirks,
        Default::default(),
        None,
        None,
        Default::default(),
    );
    Some(parse(&context))
}

#[cfg(test)]
mod tests {
    use super::line_count;

    #[test]
    fn line_counts_follow_chrome() {
        for (value, lines) in [
            ("2", Some(2)),
            ("+3", Some(3)),
            ("0", None),
            ("-1", None),
            ("1.5", None),
            ("none", None),
            ("2 3", None),
            ("", None),
            ("calc(1 + 1)", Some(2)),
            ("calc(1.4)", Some(1)),
            ("calc(1.6)", Some(2)),
            ("calc(0)", Some(1)),
            ("min(-2, 3)", Some(1)),
            ("calc(2px)", None),
        ] {
            assert_eq!(line_count(value).map(u32::from), lines, "{value}");
        }
    }
}
