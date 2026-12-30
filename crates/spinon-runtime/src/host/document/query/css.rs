use super::{AttributeName, HostDocumentBridge, HostNodeKind};

// 조회는 변경 후보만 만든다. 출력 벡터 확장으로 다시 호출돼도 속성과 번호는 그대로다.
pub(super) fn inline_style(
    bridge: &HostDocumentBridge,
    node: i32,
    mode: i32,
    input: &str,
) -> Result<Vec<u16>, String> {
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
    declaration(&source, mode, input)
}

// 0~4와 순서 보존 비트는 요소의 인라인 선언과 같다. 5와 6의 첫 문자열은
// 현재 시트에 선언한 이름공간이다. 조회는 후보만 만들며 문서는 수정하지 않는다.
pub(super) fn rule_style(mode: i32, input: &str) -> Result<Vec<u16>, String> {
    let (source, input): (String, String) =
        serde_json::from_str(input).map_err(|_| "규칙 조회에 두 문자열이 필요합니다")?;
    let data = match mode {
        5 => serde_json::to_string(&spinon_style::cssom_selector(&source, &input)),
        7 | 15 => {
            let context = if mode == 7 {
                spinon_style::CssomContext::Style
            } else {
                spinon_style::CssomContext::Scope
            };
            serde_json::to_string(&spinon_style::cssom_selector_in(&source, &input, context))
        }
        6 => {
            let parts = spinon_style::cssom_rule_parts(&source, &input)
                .ok_or("스타일 규칙을 읽을 수 없습니다")?;
            serde_json::to_string(&parts)
        }
        _ => return declaration(&source, mode, &input),
    };
    data.map(|s| s.encode_utf16().collect())
        .map_err(|e| e.to_string())
}

fn declaration(source: &str, mode: i32, input: &str) -> Result<Vec<u16>, String> {
    use spinon_style::InlineOperation;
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
    let candidate = spinon_style::inline_declaration(source, operation, preserve_order)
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
        Err(error) => return rule_error(error),
    };
    result
        .map(|s| s.encode_utf16().collect())
        .map_err(|e| e.to_string())
}

pub(super) fn insert_tree(index: i32, input: &str) -> Result<Vec<u16>, String> {
    use spinon_style::CssomContext;
    let index = usize::try_from(index).map_err(|_| "규칙 위치가 잘못됐습니다")?;
    let (source, rule, context): (String, String, String) =
        serde_json::from_str(input).map_err(|_| "시트와 단일 규칙 및 부모 문맥이 필요합니다")?;
    let context = match context.as_str() {
        "sheet" => CssomContext::Sheet,
        "constructed" => CssomContext::Constructed,
        "group" => CssomContext::Group,
        "style" => CssomContext::Style,
        "scope" => CssomContext::Scope,
        _ => return Err("규칙의 부모 문맥이 잘못됐습니다".into()),
    };
    match spinon_style::cssom_tree_for_insert(&source, index, &rule, context) {
        Ok(rows) => super::super::sheets::encode_tree(rows),
        Err(error) => rule_error(error),
    }
}

fn rule_error(error: spinon_style::CssomInsertError) -> Result<Vec<u16>, String> {
    use spinon_style::CssomInsertError;
    let result = serde_json::to_string(match error {
        CssomInsertError::IndexSize => "IndexSizeError",
        CssomInsertError::Syntax => "SyntaxError",
        CssomInsertError::HierarchyRequest => "HierarchyRequestError",
        CssomInsertError::InvalidState => "InvalidStateError",
    });
    result
        .map(|s| s.encode_utf16().collect())
        .map_err(|e| e.to_string())
}
