//! 스타일 엔진이 모르는 미디어 기능을 Chrome과 같은 답으로 바꿔 엔진에 전합니다.
//!
//! 엔진은 모르는 기능을 "알 수 없음"으로 보고 규칙을 적용하지 않는다. Chrome도 모르는 기능은 그대로 두고, Chrome이 아는
//! 기능은 언제나 맞거나 언제나 틀린 기능으로 바꾼다. 원문에서의 자리는 달라지지 않는다.

use cssparser::{Parser, Token};

use crate::{
    CssMediaEnvironment,
    css_declarations::{Visitor, visit_css},
    stylesheet_registry::CssParseDiagnostic,
};

/// 엔진이 언제나 맞다고 보는 기능과 언제나 틀리다고 보는 기능입니다.
const ALWAYS: &str = "width";
const NEVER: &str = "scan";

/// 앱에서는 Chrome과 답이 달라야 하지만 아직 정하지 않은 기능입니다.
const UNDECIDED: [&str; 3] = ["-webkit-transform-3d", "device-posture", "display-mode"];

/// 정수로 답하는 기능과 그 값, `min-`과 `max-`를 붙이거나 부등호를 쓸 수 있는지 여부입니다.
const NUMBERS: [(&str, i32, bool); 6] = [
    ("color", 8, true),
    ("color-index", 0, true),
    ("grid", 0, false),
    ("horizontal-viewport-segments", 1, true),
    ("monochrome", 0, true),
    ("vertical-viewport-segments", 1, true),
];

/// 말로 답하는 기능과, 받는 값, 지금 맞는 값입니다. 값 없이 물으면 `none`과 `no-preference`만 틀립니다.
const WORDS: [(&str, &[&str], &str); 9] = [
    ("color-gamut", &["p3", "rec2020", "srgb"], "srgb"),
    ("dynamic-range", &["high", "standard"], "standard"),
    ("forced-colors", &["active", "none"], "none"),
    ("overflow-block", &["none", "paged", "scroll"], "scroll"),
    ("overflow-inline", &["none", "scroll"], "scroll"),
    (
        "prefers-contrast",
        &["custom", "less", "more", "no-preference"],
        "no-preference",
    ),
    (
        "prefers-reduced-transparency",
        &["no-preference", "reduce"],
        "no-preference",
    ),
    ("scripting", &["enabled", "initial-only", "none"], "enabled"),
    ("update", &["fast", "none", "slow"], "fast"),
];

/// 조건 하나에 대한 답입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Answer {
    /// 엔진이 답을 안다.
    Engine,
    Known(bool),
    /// Chrome도 모른다.
    Unknown,
    Undecided,
}

/// 엔진이 읽을 글과, 답을 정하지 않은 기능의 진단입니다.
pub(crate) fn for_engine(
    source: String,
    environment: CssMediaEnvironment,
) -> (String, Vec<CssParseDiagnostic>) {
    if !source.to_ascii_lowercase().contains("@media") {
        return (source, Vec::new());
    }
    let mut conditions = Conditions {
        environment,
        edits: Vec::new(),
        undecided: Vec::new(),
    };
    visit_css(&source, true, &mut conditions);
    let mut css = String::with_capacity(source.len());
    let mut read = 0;
    for (start, end, text) in conditions.edits {
        css.push_str(&source[read..start]);
        css.push_str(text);
        css.extend(std::iter::repeat_n(' ', end - start - text.len()));
        read = end;
    }
    css.push_str(&source[read..]);
    (css, conditions.undecided)
}

struct Conditions {
    environment: CssMediaEnvironment,
    /// 바꿀 바이트의 시작과 끝, 대신 적을 글
    edits: Vec<(usize, usize, &'static str)>,
    undecided: Vec<CssParseDiagnostic>,
}

impl Visitor for Conditions {
    fn at_rule(&mut self, name: &str, prelude: &mut Parser<'_>) {
        if name.eq_ignore_ascii_case("media") {
            self.condition(prelude);
        }
    }
}

impl Conditions {
    /// 괄호마다 기능 하나인지, 다른 조건을 묶은 것인지 봅니다.
    fn condition(&mut self, input: &mut Parser<'_>) {
        while let Ok(token) = input.next() {
            if !matches!(token, Token::ParenthesisBlock) {
                continue;
            }
            let _ = input.parse_nested_block(|input| {
                input.skip_whitespace();
                let start = input.state();
                let is_group = match input.next() {
                    Ok(Token::ParenthesisBlock | Token::Function(_)) => true,
                    Ok(Token::Ident(word)) => word.eq_ignore_ascii_case("not"),
                    _ => false,
                };
                input.reset(&start);
                if is_group {
                    self.condition(input);
                } else {
                    self.feature(input);
                }
                Ok::<_, cssparser::ParseError<()>>(())
            });
        }
    }

    fn feature(&mut self, input: &mut Parser<'_>) {
        let from = input.position();
        let location = input.current_source_location();
        let mut terms = Vec::new();
        while let Ok(token) = input.next() {
            terms.push(match token {
                Token::Ident(word) => Term::Word(word.to_ascii_lowercase()),
                Token::Number { int_value, .. } => Term::Number(*int_value),
                Token::Delim(sign) => Term::Sign(*sign),
                Token::Colon => Term::Sign(':'),
                _ => Term::Other,
            });
        }
        let (start, end) = (from.byte_index(), input.position().byte_index());
        match answer(&terms, self.environment) {
            Answer::Known(is_true) => {
                let text = if is_true { ALWAYS } else { NEVER };
                self.edits.push((start, end, text));
            }
            Answer::Undecided => self.undecided.push(CssParseDiagnostic {
                line: location.line,
                column: location.column,
                message: format!(
                    "Unsupported media feature: '{}', NotDecided",
                    input.slice_from(from)
                ),
            }),
            // 엔진만 아는 이름은 첫 글자를 바꿔 모르게 한다.
            Answer::Unknown => self.edits.push((start, start + 1, "x")),
            Answer::Engine => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Term {
    Word(String),
    /// 정수가 아니면 값이 없다.
    Number(Option<i32>),
    Sign(char),
    Other,
}

fn answer(terms: &[Term], environment: CssMediaEnvironment) -> Answer {
    let names = terms.iter().filter_map(|term| match term {
        Term::Word(word) => Some(word.as_str()),
        _ => None,
    });
    // 이름은 맨 앞이나 부등호의 뒤에 온다.
    let Some(name) = names.clone().find(|name| is_known(name)) else {
        let is_foreign = names.clone().any(|name| name.contains("-moz-"));
        return if is_foreign {
            Answer::Unknown
        } else {
            Answer::Engine
        };
    };
    if UNDECIDED.contains(&name) {
        return Answer::Undecided;
    }
    let is_true = match number(name) {
        Some(_) => number_answer(terms),
        None => word_answer(name, terms, environment),
    };
    // 읽을 수 없는 값은 엔진도 모른다고 답한다.
    is_true.map_or(Answer::Engine, Answer::Known)
}

fn is_known(name: &str) -> bool {
    UNDECIDED.contains(&name)
        || number(name).is_some()
        || name == "prefers-reduced-motion"
        || WORDS.iter().any(|(known, ..)| *known == name)
}

/// 정수로 답하는 기능의 값과, 이름 앞에 붙은 부등호입니다.
fn number(name: &str) -> Option<(i32, char)> {
    let (own, sign) = match (name.strip_prefix("min-"), name.strip_prefix("max-")) {
        (Some(own), _) => (own, '>'),
        (_, Some(own)) => (own, '<'),
        _ => (name, '='),
    };
    let mut known = NUMBERS
        .iter()
        .filter(|(.., has_range)| sign == '=' || *has_range);
    let (_, value, _) = known.find(|(known, ..)| *known == own)?;
    Some((*value, sign))
}

fn word_answer(name: &str, terms: &[Term], environment: CssMediaEnvironment) -> Option<bool> {
    let (values, current): (&[&str], _) = match WORDS.iter().find(|(known, ..)| *known == name) {
        Some((_, values, current)) => (values, *current),
        None => {
            let current = if environment.reduced_motion {
                "reduce"
            } else {
                "no-preference"
            };
            (&["no-preference", "reduce"], current)
        }
    };
    match terms {
        [Term::Word(_)] => Some(!["no-preference", "none"].contains(&current)),
        [Term::Word(first), Term::Sign(':'), Term::Word(value)] if first == name => {
            let is_valid = values.contains(&value.as_str());
            is_valid.then_some(value == current)
        }
        _ => None,
    }
}

fn number_answer(terms: &[Term]) -> Option<bool> {
    let own = |name: &String| number(name);
    match terms {
        [Term::Word(name)] => own(name)
            .filter(|(_, sign)| *sign == '=')
            .map(|(value, _)| value != 0),
        [Term::Word(name), Term::Sign(':'), Term::Number(value)] => {
            let ((own, sign), value) = (own(name)?, (*value)?);
            // `grid`는 0과 1만 받는다.
            if name == "grid" && ![0, 1].contains(&value) {
                return None;
            }
            let signs = [sign, '='];
            compare(own, if sign == '=' { &signs[1..] } else { &signs }, value)
        }
        [Term::Word(name), signs @ .., Term::Number(value)] => {
            compare(ranged(name)?, &signs_of(signs)?, (*value)?)
        }
        [Term::Number(value), signs @ .., Term::Word(name)] => {
            compare((*value)?, &signs_of(signs)?, ranged(name)?)
        }
        [Term::Number(low), middle @ .., Term::Number(high)] => {
            let at = middle
                .iter()
                .position(|term| matches!(term, Term::Word(_)))?;
            let (Term::Word(name), own_signs) = (&middle[at], (&middle[..at], &middle[at + 1..]))
            else {
                return None;
            };
            let (first, second) = (signs_of(own_signs.0)?, signs_of(own_signs.1)?);
            // 두 부등호의 방향이 같아야 한다.
            if first[0] != second[0] || first[0] == '=' {
                return None;
            }
            let value = ranged(name)?;
            Some(compare((*low)?, &first, value)? && compare(value, &second, (*high)?)?)
        }
        _ => None,
    }
}

/// 부등호를 쓸 수 있는 기능의 값입니다.
fn ranged(name: &str) -> Option<i32> {
    let (_, value, _) = NUMBERS
        .iter()
        .find(|(known, _, has_range)| *known == name && *has_range)?;
    Some(*value)
}

fn signs_of(terms: &[Term]) -> Option<Vec<char>> {
    let signs = terms.iter().map(|term| match term {
        Term::Sign(sign) => Some(*sign),
        _ => None,
    });
    let signs: Vec<char> = signs.collect::<Option<_>>()?;
    matches!(signs[..], ['<' | '>' | '='] | ['<' | '>', '=']).then_some(signs)
}

fn compare(left: i32, signs: &[char], right: i32) -> Option<bool> {
    match signs {
        ['='] => Some(left == right),
        ['<'] => Some(left < right),
        ['>'] => Some(left > right),
        ['<', '='] => Some(left <= right),
        ['>', '='] => Some(left >= right),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
