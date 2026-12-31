//! 주소 입력의 형식 검사에만 쓴다. 요청이나 이동에 사용할 주소를 만들지 않는다.
use url::{ParseError, Url};

pub(super) fn mismatch(value: &[u16]) -> bool {
    if value.is_empty() {
        return false;
    }
    match String::from_utf16(value) {
        Ok(text) => parse(&text).is_err(),
        Err(_) => match parse(&String::from_utf16_lossy(value)) {
            Ok(url) => malformed_path(value, &url),
            Err(_) => true,
        },
    }
}

fn parse(text: &str) -> Result<Url, ParseError> {
    match Url::parse(text) {
        // Chrome의 특수 스킴 호스트는 공백을 허용한다. 대체 후에도 파서가
        // 포트·IP·이스케이프를 검사한다. 다른 스킴의 불투명 호스트에는 적용하지 않는다.
        Err(ParseError::IdnaError)
            if text.contains([' ', '\u{a0}', '\u{3000}']) || text.contains("%20") =>
        {
            let candidate = text
                .trim_matches(|c| c <= ' ')
                .replace('\t', "")
                .replace("%20", "_")
                .replace([' ', '\u{a0}', '\u{3000}'], "_");
            Url::parse(&candidate)
        }
        result => result,
    }
}

// Chrome은 계층 경로에 짝이 없는 서로게이트가 있을 때 형식 오류를 낸다.
// 사용자 정보, 쿼리, 조각과 불투명 경로에는 같은 조건을 적용하지 않는다.
fn malformed_path(value: &[u16], url: &Url) -> bool {
    if url.cannot_be_a_base() {
        return false;
    }
    let end = value
        .iter()
        .position(|u| matches!(u, 35 | 63))
        .unwrap_or(value.len());
    let mut path = &value[..end];
    if !url.username().is_empty() || url.password().is_some() {
        // 사용자 정보의 @와 경로 안의 @를 구분한다.
        let special = matches!(url.scheme(), "http" | "https" | "ws" | "wss" | "ftp");
        let slash = |u: &u16| *u == 47 || (special && *u == 92);
        let start = path
            .iter()
            .enumerate()
            .skip_while(|(_, u)| **u != 58)
            .skip(1)
            .skip_while(|(_, u)| slash(u) || **u == 9)
            .find(|(_, u)| slash(u))
            .map_or(end, |(index, _)| index);
        path = &path[start..];
    }
    char::decode_utf16(path.iter().copied()).any(|c| c.is_err())
}
