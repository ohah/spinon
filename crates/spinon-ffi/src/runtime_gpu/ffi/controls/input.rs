// DOM의 maxLength와 같이 HTML 공백과 부호 뒤의 연속된 ASCII 십진 숫자를 읽는다.
pub(super) fn max_length(value: &str) -> Option<i32> {
    let raw = value.trim_start_matches([' ', '\n', '\r', '\t', '\u{c}']);
    let digits = raw.strip_prefix(['+', '-']).unwrap_or(raw);
    let count = digits.bytes().take_while(u8::is_ascii_digit).count();
    let n = digits[..count].parse::<i32>().ok()?;
    (!raw.starts_with('-') || n == 0).then_some(n)
}

// 직접 설정한 DOM 속성도 확인한다. 알 수 없는 힌트는 기본 텍스트 키보드를 유지한다.
pub(super) fn input_mode(value: &str) -> Option<&'static str> {
    [
        "text", "numeric", "decimal", "tel", "email", "url", "search",
    ]
    .into_iter()
    .find(|mode| value.eq_ignore_ascii_case(mode))
}

pub(super) fn enter_key_hint(value: &str) -> Option<&'static str> {
    ["enter", "done", "go", "next", "previous", "search", "send"]
        .into_iter()
        .find(|hint| value.eq_ignore_ascii_case(hint))
}

#[cfg(test)]
mod tests {
    use super::{enter_key_hint, input_mode, max_length};

    #[test]
    fn max_length_distinguishes_zero_missing_overflow_and_html_prefixes() {
        for (raw, length) in [
            ("0", 0),
            ("-0", 0),
            ("0003", 3),
            ("\t +7px", 7),
            ("3.5", 3),
            ("2147483647", i32::MAX),
        ] {
            assert_eq!(max_length(raw), Some(length));
        }
        for raw in [
            "",
            "-1",
            "++2",
            "한",
            "+ 2",
            "\u{a0}3",
            "2147483648",
            "4294967296",
        ] {
            assert_eq!(max_length(raw), None);
        }
    }

    #[test]
    fn input_mode_is_an_ascii_keyboard_hint() {
        for mode in [
            "text", "numeric", "decimal", "tel", "email", "url", "search",
        ] {
            assert_eq!(input_mode(&mode.to_ascii_uppercase()), Some(mode));
        }
        for unsupported in ["", "none", "number", "tel ", "ſearch", "text\0"] {
            assert_eq!(input_mode(unsupported), None);
        }
    }

    #[test]
    fn enter_key_hint_accepts_only_seven_ascii_keywords() {
        for hint in ["enter", "done", "go", "next", "previous", "search", "send"] {
            assert_eq!(enter_key_hint(&hint.to_ascii_uppercase()), Some(hint));
        }
        for unsupported in ["", "return", "next ", " go", "ſend", "send\0", "text"] {
            assert_eq!(enter_key_hint(unsupported), None);
        }
    }
}
