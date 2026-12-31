//! 주소 원문에서 직접 검사한다. 짝 없는 UTF-16 단위나 비ASCII 문자를 다른 글자로 대체하지 않는다.

pub(super) fn mismatch(value: &[u16], multiple: bool) -> bool {
    if value.is_empty() {
        return false;
    }
    if multiple {
        value.split(|&c| c == 44).any(|item| !address(item))
    } else {
        !address(value)
    }
}

fn address(value: &[u16]) -> bool {
    let Some(at) = value.iter().position(|&c| c == 64) else {
        return false;
    };
    at > 0
        && value[..at].iter().all(|&c| {
            u8::try_from(c)
                .is_ok_and(|c| c.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&c))
        })
        && value[at + 1..].split(|&c| c == 46).all(|label| {
            (1..=63).contains(&label.len())
                && label[0] != 45
                && label[label.len() - 1] != 45
                && label
                    .iter()
                    .all(|&c| c == 45 || u8::try_from(c).is_ok_and(|c| c.is_ascii_alphanumeric()))
        })
}
