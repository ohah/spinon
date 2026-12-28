use serde_json::{Value, json};
use spinon_core::{HostElement, NodeId};

fn escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn fields(input: &[u16]) -> Option<[String; 2]> {
    if input.len() > 16_384 {
        return None;
    }
    let fields: [String; 2] = serde_json::from_str(&String::from_utf16(input).ok()?).ok()?;
    for (value, limit) in fields.iter().zip([96, 4096]) {
        if value.trim().is_empty()
            || value.encode_utf16().count() > limit
            || value
                .chars()
                .any(|c| matches!(c, '\0'..='\u{8}'|'\u{b}'..='\u{1f}'|'\u{7f}'))
        {
            return None;
        }
    }
    Some(fields)
}

// 문서가 제공한 두 문자열은 HTML의 텍스트 자리에서만 사용한다.
fn html(title: &str, body: &str) -> String {
    format!(
        concat!(
            "<!doctype html><html lang=\"ko\"><meta charset=\"utf-8\">",
            "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">",
            "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">",
            "<meta name=\"format-detection\" content=\"telephone=no\">",
            "<style>body{{margin:12px;background:#e0f2fe;color:#102030;font:16px/24px sans-serif;",
            "white-space:pre-wrap;overflow-wrap:anywhere;overflow:hidden;-webkit-text-size-adjust:100%}}",
            "h1{{font:bold 20px/28px sans-serif;margin:0 0 8px}}</style><h1>{}</h1>{}</html>"
        ),
        escape(title),
        escape(body)
    )
}

pub(super) fn control(
    element: &HostElement,
    node: NodeId,
    frame: &impl Fn(NodeId, bool) -> Option<[f32; 4]>,
) -> Option<Value> {
    let (_, value) = element.attributes().iter().find(|(key, _)| {
        key.namespace().is_none() && key.local_name() == "data-spinon-local-page"
    })?;
    let [title, body] = fields(value.code_units())?;
    let rect = frame(node, false)?;
    let clipped = frame(node, true)?;
    // 잘린 프레임에 원문을 다시 흘려 배치하지 않는다.
    if rect
        .into_iter()
        .zip(clipped)
        .any(|(a, b)| (a - b).abs() > 0.01)
    {
        return None;
    }
    let [x, y, width, height] = rect;
    Some(
        json!({"id":node.get(),"kind":"local-page","x":x,"y":y,"width":width,"height":height,
        "label":format!("{title} {body}"),"html":html(&title,&body),"disabled":false}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_contains_no_markup_from_the_values() {
        let attack = "</h1><script>bad()</script><img src='x'>&lt;";
        let output = html(attack, "<a href='file:'>link</a>");
        assert_eq!(output.matches("</h1>").count(), 1);
        assert!(!output.contains("<img") && !output.contains("<script") && !output.contains("<a "));
        assert!(output.contains("&amp;lt;"));
        assert!(output.contains("default-src 'none'"));
    }

    #[test]
    fn only_two_nonempty_bounded_strings_with_valid_utf16_are_accepted() {
        let parse = |raw: &str| fields(&raw.encode_utf16().collect::<Vec<_>>());
        for invalid in [
            r#"["a",""]"#,
            r#"["","b"]"#,
            r#"["a","b",0]"#,
            r#"["a",false]"#,
            r#"["a","\udfff"]"#,
            r#"["a","\u0000"]"#,
            r#"["a","\r"]"#,
            "null",
            "{",
        ] {
            assert!(parse(invalid).is_none());
        }
        let title = "🌐".repeat(48);
        let body = "가".repeat(4096);
        assert!(parse(&json!([title, body]).to_string()).is_some());
        assert!(parse(&json!([title.clone() + "x", body]).to_string()).is_none());
        assert!(parse(&json!([title, body + "x"]).to_string()).is_none());
        assert!(fields(&[0xd800]).is_none());
        assert!(fields(&vec![32; 16_385]).is_none());
    }
}
