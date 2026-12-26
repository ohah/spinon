//! `display:-webkit-box`와 함께 쓰는 `-webkit-line-clamp`, `background-clip:text`를 스타일 엔진에 전합니다.
//!
//! 스타일 엔진은 이 선언들을 모르고 버린다. 그래서 읽기 전에 아는 이름으로 바꾼다. `display`는 `list-item`을
//! 빌리고 바로 앞에 표식을 적어 진짜 `list-item`과 구별한다. 배경을 자르는 `text`는 쓰지 않는 `border-area`를
//! 빌린다. 나머지는 사용자 지정 속성으로 읽는다.

use cssparser::{Parser, ParserState, SourceLocation, Token};

use crate::css_declarations::visit_declarations;

/// `display:-webkit-box`의 값 대신 쓰는 말입니다. 길이가 같습니다.
const BOX: &str = "list-item  ";

/// `display`가 `list-item`일 때 원래 무엇이었는지를 담습니다. `-webkit-box`였으면 값이 `box`입니다. `list-item`이
/// 될 수 있는 선언마다 적으므로 부모의 값이 이어져도 섞이지 않습니다.
pub(crate) const DISPLAY: &str = "--ebkit-display";
/// 보일 줄의 수와, 자식을 쌓고 맞추는 방법을 담는 사용자 지정 속성입니다. 자손에게 이어지지 않게 등록합니다.
pub(crate) const LINES: &str = "--ebkit-line-clamp";
pub(crate) const ORIENT: &str = "--ebkit-box-orient";
pub(crate) const PACK: &str = "--ebkit-box-pack";
pub(crate) const ALIGN: &str = "--ebkit-box-align";
/// 글자를 칠할 색을 담는 사용자 지정 속성입니다. 자손에게 이어집니다.
pub(crate) const FILL: &str = "--ebkit-text-fill-color";
/// 밑줄이 글자의 획을 피하는지 담는 사용자 지정 속성입니다. 자손에게 이어집니다.
pub(crate) const SKIP_INK: &str = "--xt-decoration-skip-ink";

/// 엔진이 읽을 글과, 그 글에서의 자리를 원문의 자리로 되돌리는 표입니다.
pub(crate) struct EngineCss {
    pub(crate) css: String,
    pub(crate) places: Places,
}

/// 글을 끼워 넣은 자리입니다. 원문의 차례로 놓습니다.
#[derive(Default)]
pub(crate) struct Places(Vec<Inserted>);

struct Inserted {
    line: u32,
    /// 원문에서 글을 끼워 넣은 열
    column: u32,
    length: u32,
}

impl Places {
    /// 엔진이 알려 준 자리를 원문의 자리로 바꿉니다.
    pub(crate) fn original(&self, location: SourceLocation) -> SourceLocation {
        let SourceLocation { line, mut column } = location;
        for inserted in self.0.iter().filter(|inserted| inserted.line == line) {
            if column >= inserted.column + inserted.length {
                column -= inserted.length;
            }
        }
        SourceLocation { line, column }
    }
}

/// 엔진이 모르는 선언을 바꿉니다.
pub(crate) fn for_engine(source: String, is_stylesheet: bool) -> EngineCss {
    let lower = source.to_ascii_lowercase();
    // 바꿀 선언이 없으면 원문을 그대로 읽는다.
    if !["-webkit-", "background", "display", "skip-ink"]
        .iter()
        .any(|name| lower.contains(name))
    {
        return EngineCss {
            css: source,
            places: Places::default(),
        };
    }
    let mut edits = Vec::new();
    let is_complete = visit_declarations(&source, is_stylesheet, |declaration, input| {
        let (name, start) = (declaration.name, declaration.start);
        if name.eq_ignore_ascii_case("display") {
            edits.extend(display_edits(input, start));
        } else if BACKGROUNDS
            .iter()
            .any(|known| name.eq_ignore_ascii_case(known))
        {
            edits.extend(clip_edits(input));
        } else if let Some(edit) = renamed(name, input, start, &lower) {
            edits.push(edit);
        } else {
            edits.extend(plain_values(input, start));
        }
    });
    if !is_complete {
        edits.clear();
    }
    let mut css = String::with_capacity(source.len());
    let mut places = Vec::new();
    let mut read = 0;
    for edit in edits {
        css.push_str(&source[read..edit.start]);
        css.push_str(edit.text);
        read = edit.end;
        if edit.start == edit.end {
            places.push(Inserted {
                line: edit.place.line,
                column: edit.place.column,
                length: edit.text.len() as u32,
            });
        }
    }
    css.push_str(&source[read..]);
    EngineCss {
        css,
        places: Places(places),
    }
}

/// 원문의 `start..end`를 `text`로 바꿉니다. 길이가 같거나, 범위가 비어 있고 끼워 넣기만 합니다.
struct Edit {
    start: usize,
    end: usize,
    place: SourceLocation,
    text: &'static str,
}

/// Chrome이 받는 접두사 붙은 값과, 엔진이 아는 이름입니다. 길이가 같습니다.
const VALUES: [(&str, &str); 9] = [
    ("-webkit-auto", "start       "),
    ("-webkit-fit-content", "fit-content        "),
    ("-webkit-grab", "grab        "),
    ("-webkit-grabbing", "grabbing        "),
    ("-webkit-match-parent", "match-parent        "),
    ("-webkit-max-content", "max-content        "),
    ("-webkit-min-content", "min-content        "),
    ("-webkit-zoom-in", "zoom-in        "),
    ("-webkit-zoom-out", "zoom-out        "),
];

/// 접두사가 붙은 값을 엔진이 아는 이름으로 바꿉니다.
fn plain_values(input: &mut Parser<'_>, start: &ParserState) -> Vec<Edit> {
    let mut edits = Vec::new();
    loop {
        input.skip_whitespace();
        let from = input.position().byte_index();
        let Ok(token) = input.next() else {
            return edits;
        };
        let known = VALUES.iter().find(|(name, _)| is_word(token, &[name]));
        let end = input.position().byte_index();
        // 이스케이프한 이름은 길이가 다르다.
        if let Some((_, text)) = known.filter(|(_, text)| text.len() == end - from) {
            edits.push(Edit {
                start: from,
                end,
                place: start.source_location(),
                text,
            });
        }
    }
}

/// 사용자 지정 속성으로 이름을 바꿉니다. 이름의 길이는 같습니다.
fn renamed(name: &str, input: &mut Parser<'_>, start: &ParserState, lower: &str) -> Option<Edit> {
    let place = start.source_location();
    let start = start.position().byte_index();
    let (custom, is_valid): (_, fn(&Token) -> bool) = match name.to_ascii_lowercase().as_str() {
        "-webkit-line-clamp" => (LINES, is_line_count),
        "-webkit-box-orient" => (ORIENT, |token| {
            is_word(
                token,
                &["block-axis", "horizontal", "inline-axis", "vertical"],
            )
        }),
        "-webkit-box-pack" => (PACK, |token| {
            is_word(token, &["center", "end", "justify", "start"])
        }),
        "-webkit-box-align" => (ALIGN, |token| {
            is_word(token, &["baseline", "center", "end", "start", "stretch"])
        }),
        "-webkit-text-fill-color" => (FILL, is_color),
        "text-decoration-skip-ink" => (SKIP_INK, |token| is_word(token, &["auto", "none"])),
        _ => return None,
    };
    let end = start + custom.len();
    // Chrome은 읽을 수 없는 값이 있는 선언을 버리고 앞의 선언을 쓴다. 이스케이프한 이름은 다루지 않는다.
    let is_valid =
        is_single(input, is_valid) && lower.get(start..end) == Some(&name.to_ascii_lowercase());
    is_valid.then_some(Edit {
        start,
        end,
        place,
        text: custom,
    })
}

/// 배경을 자르는 방법을 적을 수 있는 속성입니다.
const BACKGROUNDS: [&str; 3] = ["-webkit-background-clip", "background", "background-clip"];

/// 배경을 자르는 `text`를 `border-area`로 바꿉니다. 원문의 `border-area`는 읽지 못하게 합니다.
fn clip_edits(input: &mut Parser<'_>) -> Vec<Edit> {
    let mut edits = Vec::new();
    loop {
        input.skip_whitespace();
        let place = input.current_source_location();
        let from = input.position().byte_index();
        let Ok(token) = input.next() else {
            return edits;
        };
        let is_text = is_word(token, &["text"]);
        let is_area = is_word(token, &["border-area"]);
        let end = input.position().byte_index();
        let edit = |start, end, text| Edit {
            start,
            end,
            place,
            text,
        };
        // 이스케이프한 이름은 길이가 다르다.
        match end - from {
            4 if is_text => {
                edits.push(edit(from, from, "border-"));
                edits.push(edit(from, end, "area"));
            }
            11 if is_area => edits.push(edit(from, end, "unsupported")),
            _ => {}
        }
    }
}

/// `-webkit-box`를 빌린 값으로 바꾸고, `display`의 결과가 `list-item`일 수 있으면 앞에 표식을 적습니다.
fn display_edits(input: &mut Parser<'_>, start: &ParserState) -> Vec<Edit> {
    let mut words = Vec::new();
    let mut is_important = false;
    let mut has_function = false;
    loop {
        input.skip_whitespace();
        let from = input.position().byte_index();
        match input.next() {
            Ok(Token::Ident(word)) => {
                let word = word.to_ascii_lowercase();
                words.push((word, from..input.position().byte_index()));
            }
            Ok(Token::Function(_)) => has_function = true,
            Ok(Token::Delim('!')) => {
                is_important = true;
                break;
            }
            _ => break,
        }
    }
    let boxed = match &words[..] {
        // 이스케이프한 이름은 길이가 다르다.
        [(word, range)] if word == "-webkit-box" && range.len() == BOX.len() => Some(range.clone()),
        _ => None,
    };
    let find = |name: &str| words.iter().any(|(word, _)| word == name);
    let is_possible = |(word, _): &(String, _)| word == "list-item" || is_global(word);
    if boxed.is_none() && !has_function && !words.iter().any(is_possible) {
        return Vec::new();
    }
    let place = start.source_location();
    let at = start.position().byte_index();
    let mark = Edit {
        start: at,
        end: at,
        place,
        // `inherit`이면 표식도 부모의 것을 따른다.
        text: match (boxed.is_some(), find("inherit"), is_important) {
            (true, _, false) => "--ebkit-display:box;",
            (true, _, true) => "--ebkit-display:box!important;",
            (false, true, false) => "--ebkit-display:inherit;",
            (false, true, true) => "--ebkit-display:inherit!important;",
            (false, false, false) => "--ebkit-display:item;",
            (false, false, true) => "--ebkit-display:item!important;",
        },
    };
    let boxed = boxed.map(|range| Edit {
        start: range.start,
        end: range.end,
        place,
        text: BOX,
    });
    std::iter::once(mark).chain(boxed).collect()
}

/// 값이 `is_valid`인 토큰 하나인지 확인합니다. `var()`가 있으면 계산한 뒤에 알 수 있습니다.
fn is_single(input: &mut Parser<'_>, is_valid: fn(&Token) -> bool) -> bool {
    let mut count = 0;
    let mut result = true;
    while let Ok(token) = input.next().cloned() {
        match &token {
            Token::Delim('!') => break,
            Token::Function(name) if name.eq_ignore_ascii_case("var") => return true,
            Token::Ident(word) if is_global(word) => {}
            token => result &= is_valid(token),
        }
        count += 1;
    }
    result && count == 1
}

fn is_global(word: &str) -> bool {
    let words = ["inherit", "initial", "revert", "revert-layer", "unset"];
    words.iter().any(|known| word.eq_ignore_ascii_case(known))
}

/// 색일 수 있는 값인지 확인합니다. 모르는 이름은 계산할 때 거부합니다.
fn is_color(token: &Token) -> bool {
    matches!(
        token,
        Token::Hash(_) | Token::IDHash(_) | Token::Ident(_) | Token::Function(_)
    )
}

fn is_line_count(token: &Token) -> bool {
    match token {
        Token::Number { int_value, .. } => int_value.is_some_and(|value| value >= 1),
        Token::Ident(word) => word.eq_ignore_ascii_case("none"),
        Token::Function(_) => true,
        _ => false,
    }
}

fn is_word(token: &Token, words: &[&str]) -> bool {
    matches!(token, Token::Ident(word) if words.iter().any(|known| word.eq_ignore_ascii_case(known)))
}

#[cfg(test)]
mod tests;
