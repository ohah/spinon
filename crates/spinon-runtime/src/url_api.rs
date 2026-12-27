// 주소 해석에는 기준 주소 외의 세션 상태나 네트워크 접근이 필요하지 않다.
use crate::encoding::{Write, source};
use std::ffi::c_void;
use url::{Url, form_urlencoded, quirks as q};

pub(crate) type Callback = unsafe extern "C" fn(*const u8, usize, Write, *mut c_void) -> i32;

fn parse(input: &str, base: Option<&str>) -> Option<Url> {
    let base = base.map(Url::parse).transpose().ok()?;
    Url::options().base_url(base.as_ref()).parse(input).ok()
}

fn change(url: &mut Url, field: &str, value: &str) -> bool {
    // 구성 요소의 잘못된 대입은 무시한다. href 전체 교체는 호출자에서 새로 파싱한다.
    let _ = match field {
        "protocol" => q::set_protocol(url, value),
        "username" => q::set_username(url, value),
        "password" => q::set_password(url, value),
        "host" => q::set_host(url, value),
        "hostname" => q::set_hostname(url, value),
        "port" => q::set_port(url, value),
        "pathname" => {
            q::set_pathname(url, value);
            Ok(())
        }
        "search" => {
            q::set_search(url, value);
            Ok(())
        }
        "hash" => {
            q::set_hash(url, value);
            Ok(())
        }
        _ => return false,
    };
    true
}

fn transform(request: &[u8]) -> Option<String> {
    let (field, input, other): (String, String, Option<String>) =
        serde_json::from_slice(request).ok()?;
    if field == "params" {
        let pairs: Vec<_> = form_urlencoded::parse(input.as_bytes()).collect();
        return serde_json::to_string(&pairs).ok();
    }
    let url = if field == "parse" {
        let Some(parsed) = parse(&input, other.as_deref()) else {
            return Some("null".to_owned());
        };
        parsed
    } else {
        let mut parsed = parse(&input, None)?;
        if !change(&mut parsed, &field, other.as_deref()?) {
            return None;
        }
        parsed
    };
    // Chrome의 file 주소 직렬화만 맞춘다. 이 값을 접근 권한 판정에 사용하지 않는다.
    let origin = if url.scheme() == "file" {
        "file://".to_owned()
    } else {
        q::origin(&url)
    };
    serde_json::to_string(&[
        q::href(&url),
        &origin,
        q::protocol(&url),
        q::username(&url),
        q::password(&url),
        q::host(&url),
        q::hostname(&url),
        q::port(&url),
        q::pathname(&url),
        q::search(&url),
        q::hash(&url),
    ])
    .ok()
}

// V8이 제공한 입력 메모리와 출력 콜백은 이 호출 중에만 유효하다.
pub(crate) unsafe extern "C" fn convert(
    input: *const u8,
    length: usize,
    write: Write,
    user: *mut c_void,
) -> i32 {
    let Some(json) = unsafe { source(input, length) }.and_then(transform) else {
        return 1;
    };
    unsafe { write(user, json.as_ptr(), json.len()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_validation_precedes_absolute_and_relative_parsing() {
        assert!(parse("https://example.org", Some("bad")).is_none());
        assert!(parse("../a", None).is_none());
        let mut url = parse("../a", Some("https://A:443/one/b")).unwrap();
        assert_eq!(url.as_str(), "https://a/a");
        assert!(change(&mut url, "port", "70000"));
        assert_eq!(url.as_str(), "https://a/a");
        assert!(change(&mut url, "search", "?a=한 글"));
        assert_eq!(url.query(), Some("a=%ED%95%9C%20%EA%B8%80"));
    }

    #[test]
    fn file_serialization_is_distinct_from_opaque_schemes() {
        for (input, expected) in [("file:///a/c", "file://"), ("data:,text", "null")] {
            let request = serde_json::to_vec(&["parse", input, "https://a/"]).unwrap();
            let result = transform(&request).unwrap();
            let fields: Vec<String> = serde_json::from_str(&result).unwrap();
            assert_eq!(fields[1], expected);
        }
    }

    #[test]
    fn query_parsing_keeps_duplicates_and_replaces_invalid_sequences() {
        let out = transform(br#"["params","a=%FF&b=+%2b&a=2",null]"#).unwrap();
        assert_eq!(out, r#"[["a","�"],["b"," +"],["a","2"]]"#);
        assert_eq!(transform(b"[]"), None);
        assert_eq!(
            transform(br#"["parse","bad",null]"#).as_deref(),
            Some("null")
        );
    }
}
