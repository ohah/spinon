use reqwest::{Client, Method, header};
use serde_json::{Value, json};
use std::time::Duration;
use url::Url;

pub(super) const BODY_LIMIT: usize = 1_048_576;
pub(super) const META_LIMIT: usize = 32_768;

pub(super) struct Request {
    url: Url,
    method: Method,
    headers: header::HeaderMap,
    body: Vec<u8>,
    pub(super) stream: bool,
}

pub(super) fn origin(value: &str) -> Option<Url> {
    let url = Url::parse(value).ok()?;
    if value.len() > 2048 || value != url.origin().ascii_serialization() {
        return None;
    }
    let local = url.scheme() == "http"
        && url.host_str() == Some("127.0.0.1")
        && url.port().is_some_and(|port| port != 0);
    (url.scheme() == "https" || local).then_some(url)
}

pub(super) fn client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .http1_only()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .pool_max_idle_per_host(2)
        .build()
}

// JS에서 검증한 주소나 헤더도 네이티브에서 다시 제한한다.
pub(super) fn parse(allowed: &Url, meta: &[u8], body: &[u8]) -> Option<Request> {
    if meta.len() > META_LIMIT || body.len() > BODY_LIMIT {
        return None;
    }
    let info: Value = serde_json::from_slice(meta).ok()?;
    let mut url = Url::parse(info.get("url")?.as_str()?).ok()?;
    if url.scheme() != allowed.scheme()
        || url.origin() != allowed.origin()
        || url.password().is_some()
        || !url.username().is_empty()
    {
        return None;
    }
    url.set_fragment(None);
    let method = match info.get("method")?.as_str()? {
        "GET" if body.is_empty() => Method::GET,
        "HEAD" if body.is_empty() => Method::HEAD,
        "POST" => Method::POST,
        _ => return None,
    };
    let stream = match info.get("stream") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) if method == Method::POST && body.is_empty() => true,
        _ => return None,
    };
    let mut headers = header::HeaderMap::new();
    for (name, value) in info.get("headers")?.as_object()? {
        let field = match name.as_str() {
            "accept" => header::ACCEPT,
            "content-type" => header::CONTENT_TYPE,
            "accept-language" => header::ACCEPT_LANGUAGE,
            _ => return None,
        };
        let text = value.as_str()?;
        if !text.is_ascii() || text.len() > 4096 {
            return None;
        }
        headers.insert(field, header::HeaderValue::from_str(text).ok()?);
    }
    headers.insert(
        header::ACCEPT_ENCODING,
        header::HeaderValue::from_static("identity"),
    );
    Some(Request {
        url,
        method,
        headers,
        body: body.to_vec(),
        stream,
    })
}

pub(super) enum Part {
    Ready,
    Headers { meta: Vec<u8>, empty: bool },
    Bytes(Vec<u8>),
    End,
    Failure,
}

impl Part {
    pub(super) fn terminal(&self) -> bool {
        !matches!(
            self,
            Self::Ready | Self::Headers { empty: false, .. } | Self::Bytes(_)
        )
    }
}

// 헤더와 바이트의 전달을 구분한다. 유효한 헤더 이후의 실패는 본문 오류다.
pub(super) async fn send(
    client: Client,
    request: Request,
    source: Option<super::upload::Source>,
    mut publish: impl FnMut(Part) -> bool,
) -> Option<()> {
    let head = request.method == Method::HEAD;
    let mut builder = client
        .request(request.method.clone(), request.url)
        .headers(request.headers);
    let completion = source.as_ref().map(|s| s.completion());
    if let Some(source) = source {
        builder = builder.body(reqwest::Body::wrap(source));
    } else if request.method == Method::POST {
        builder = builder.body(request.body);
    }
    let mut response = builder.send().await.ok()?;
    if completion.is_some_and(|flag| !flag.load(std::sync::atomic::Ordering::Acquire)) {
        return None;
    }
    let status = response.status();
    if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
        || status.as_u16() < 200
        || status.as_u16() > 599
    {
        return None;
    }
    let empty = head || matches!(status.as_u16(), 204 | 205 | 304);
    if !empty
        && response
            .content_length()
            .is_some_and(|n| n > BODY_LIMIT as u64)
    {
        return None;
    }
    let mut headers = Vec::new();
    let mut bytes = 0;
    for (name, value) in response.headers() {
        if name == header::SET_COOKIE || name.as_str() == "set-cookie2" {
            continue;
        }
        if name == header::CONTENT_ENCODING
            && !empty
            && !value.as_bytes().eq_ignore_ascii_case(b"identity")
        {
            return None;
        }
        bytes += name.as_str().len() + value.len();
        if bytes > META_LIMIT || headers.len() >= 128 {
            return None;
        }
        headers.push((
            name.as_str(),
            value
                .as_bytes()
                .iter()
                .copied()
                .map(char::from)
                .collect::<String>(),
        ));
    }
    let meta = serde_json::to_vec(&json!({
        "status":status.as_u16(), "statusText":status.canonical_reason().unwrap_or_default(),
        "url":response.url().as_str(), "empty":empty, "headers":headers,
    }))
    .ok()?;
    if meta.len() > META_LIMIT {
        return None;
    }
    if !publish(Part::Headers { meta, empty }) || empty {
        return Some(());
    }
    let mut remaining = BODY_LIMIT;
    while let Some(chunk) = response.chunk().await.ok()? {
        remaining = remaining.checked_sub(chunk.len())?;
        if !chunk.is_empty() && !publish(Part::Bytes(chunk.to_vec())) {
            return Some(());
        }
    }
    publish(Part::End);
    Some(())
}
