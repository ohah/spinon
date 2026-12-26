use cssparser::{ParseError, Parser, Token};

use crate::css_declarations::{drain, visit_declarations};

/// 고정 Chrome 기준에서 무효인 `last baseline` 선언을 Stylo 입력에서 무효화합니다.
///
/// Stylo parser가 Chrome 154보다 넓은 baseline alignment 문법을 받으므로,
/// 해당 선언의 첫 토큰만 같은 길이의 알 수 없는 값으로 바꾸어 이전 cascade
/// 선언이 그대로 승리하게 합니다. 바이트 위치와 줄바꿈은 바뀌지 않습니다.
pub(crate) fn invalidate_chrome_unsupported_last_baseline(
    source: &str,
    stylesheet: bool,
) -> String {
    let mut offsets = Vec::new();
    let is_complete = visit_declarations(source, stylesheet, |declaration, input| {
        let name = declaration.name;
        let is_alignment = ["align-content", "place-content"]
            .iter()
            .any(|known| name.eq_ignore_ascii_case(known));
        if is_alignment && let Ok(offset) = last_baseline_token_offset(input) {
            offsets.extend(offset);
        }
    });
    if !is_complete || offsets.is_empty() {
        return source.to_owned();
    }

    let mut bytes = source.as_bytes().to_vec();
    for offset in offsets {
        if let Some(byte) = bytes.get_mut(offset) {
            // `last`와 escaped identifier는 모두 ASCII 원문 바이트로 시작합니다.
            // 한 바이트만 바꾸어 뒤쪽 원문 위치를 보존합니다.
            if byte.is_ascii() {
                *byte = b'x';
            }
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| source.to_owned())
}

fn last_baseline_token_offset(input: &mut Parser<'_>) -> Result<Option<usize>, ParseError<()>> {
    let mut identifiers = Vec::new();
    while !input.is_exhausted() {
        input.skip_whitespace();
        if input.is_exhausted() {
            break;
        }
        if input.try_parse(cssparser::parse_important).is_ok() {
            input.skip_whitespace();
            if !input.is_exhausted() {
                drain(input)?;
                return Ok(None);
            }
            break;
        }

        let start = input.position().byte_index();
        match input.next_including_whitespace_and_comments()?.clone() {
            Token::Ident(value) => {
                let normalized = value.to_ascii_lowercase();
                identifiers.push((normalized, Some(start)));
            }
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Function(_)
            | Token::ParenthesisBlock
            | Token::CurlyBracketBlock
            | Token::SquareBracketBlock => {
                input.parse_nested_block(drain)?;
                // 중첩 구성 요소는 이 리터럴 호환 변환 대상이 아닙니다.
                identifiers.push((String::new(), None));
            }
            _ => identifiers.push((String::new(), None)),
        }
    }

    Ok(identifiers.windows(2).find_map(|pair| {
        (pair[0].0 == "last" && pair[1].0 == "baseline")
            .then_some(pair[0].1)
            .flatten()
    }))
}

#[cfg(test)]
mod tests;
