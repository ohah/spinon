use super::{AttributeName, HostDocumentBridge, HostNodeKind};

// 조회는 변경 후보만 만든다. 출력 벡터 확장으로 다시 호출돼도 속성과 번호는 그대로다.
pub(super) fn inline_style(
    bridge: &HostDocumentBridge,
    node: i32,
    mode: i32,
    input: &str,
) -> Result<Vec<u16>, String> {
    use spinon_style::InlineOperation;
    let handle = bridge.handle(node).ok_or("알 수 없는 노드 연결 키입니다")?;
    let Some(HostNodeKind::Element(element)) = bridge.document.node(handle).map(|n| n.kind())
    else {
        return Err("인라인 선언을 조회할 요소가 필요합니다".to_owned());
    };
    let style = AttributeName::new(None, "style".to_owned()).ok_or("잘못된 속성 이름입니다")?;
    let source = element
        .attribute(&style)
        .map(|v| String::from_utf16_lossy(v.code_units()))
        .unwrap_or_default();
    // 비트 마스크 8은 CSSOM이 직전에 직렬화한 순서를 보존하라는 표시다.
    let preserve_order = mode & 8 != 0;
    let mode = mode & !8;
    let pair: [String; 2];
    let operation = match mode {
        0 => InlineOperation::Read(input),
        1 | 2 => {
            pair = serde_json::from_str(input).map_err(|_| "잘못된 속성과 값입니다")?;
            InlineOperation::Set {
                name: &pair[0],
                value: &pair[1],
                important: mode == 2,
            }
        }
        3 => InlineOperation::Remove(input),
        4 => InlineOperation::Replace(input),
        _ => return Err("알 수 없는 인라인 선언 연산입니다".to_owned()),
    };
    let candidate = spinon_style::inline_declaration(&source, operation, preserve_order)
        .map_err(|_| "인라인 선언을 직렬화하지 못했습니다")?;
    let data = serde_json::json!({
        "cssText":candidate.css_text,
        "names":candidate.names,
        "value":candidate.previous_value,
        "important":candidate.important,
        "write":candidate.write,
    });
    Ok(data.to_string().encode_utf16().collect())
}

/// 출력 버퍼가 부족해 여러 번 실행돼도 문서와 규칙은 바뀌지 않는다.
pub(super) fn single_rule(index: i32, input: &str) -> Result<Vec<u16>, String> {
    let index = usize::try_from(index).map_err(|_| "규칙 번호가 잘못됐습니다")?;
    let (css, rule): (String, String) =
        serde_json::from_str(input).map_err(|_| "시트와 추가할 규칙이 필요합니다")?;
    let result = match spinon_style::cssom_rule_for_insert(&css, index, &rule) {
        Ok(row) => serde_json::to_string(&(row.kind, row.text, row.selector)),
        Err(error) => {
            use spinon_style::CssomInsertError;
            serde_json::to_string(match error {
                CssomInsertError::IndexSize => "IndexSizeError",
                CssomInsertError::Syntax => "SyntaxError",
                CssomInsertError::HierarchyRequest => "HierarchyRequestError",
                CssomInsertError::InvalidState => "InvalidStateError",
            })
        }
    };
    result
        .map(|s| s.encode_utf16().collect())
        .map_err(|e| e.to_string())
}
