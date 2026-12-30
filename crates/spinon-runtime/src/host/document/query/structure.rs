use super::{HTML_NAMESPACE, HostDocumentBridge};
use crate::host::document::{MAX_BATCH_OPERATIONS, MAX_PENDING_EXTERNAL_IDS};
use spinon_core::{HostNodeHandle, HostNodeKind};

pub(super) fn node_id(bridge: &HostDocumentBridge, handle: HostNodeHandle) -> Result<i32, String> {
    bridge
        .external_id(handle)
        .ok_or_else(|| "문서 노드의 연결 키를 찾지 못했습니다".to_owned())
}

fn lookup(bridge: &HostDocumentBridge, id: i32) -> Result<HostNodeHandle, String> {
    bridge
        .handle(id)
        .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())
}

// nodeName은 HTML 태그를 대문자로 변환하므로 이름공간 검색에는 저장된 이름을 쓴다.
pub(super) fn element_name(
    bridge: &HostDocumentBridge,
    id: i32,
    field: i32,
) -> Result<Vec<u16>, String> {
    let node = bridge
        .document
        .node(lookup(bridge, id)?)
        .ok_or("요소를 찾지 못했습니다")?;
    let HostNodeKind::Element(element) = node.kind() else {
        return Err("요소 이름이 없는 노드입니다".to_owned());
    };
    let value = match field {
        0 => element.namespace(),
        1 => element.local_name(),
        _ => return Err("요소 이름 조회 방식이 잘못되었습니다".to_owned()),
    };
    Ok(value.encode_utf16().collect())
}

// 속성의 등록 순서와 요소의 포커스·선택 상태는 노드 동등성에 포함되지 않는다.
pub(super) fn equal(bridge: &HostDocumentBridge, left: i32, right: i32) -> Result<bool, String> {
    let doc = &bridge.document;
    let mut pending = vec![(lookup(bridge, left)?, lookup(bridge, right)?)];
    while let Some((a, b)) = pending.pop() {
        if a == b {
            continue;
        }
        let a_kind = doc.node(a).ok_or("왼쪽 노드를 찾지 못했습니다")?.kind();
        let b_kind = doc.node(b).ok_or("오른쪽 노드를 찾지 못했습니다")?.kind();
        match (a_kind, b_kind) {
            (HostNodeKind::Text(x), HostNodeKind::Text(y)) if x == y => continue,
            (HostNodeKind::Element(x), HostNodeKind::Element(y))
                if x.namespace() == y.namespace()
                    && x.local_name() == y.local_name()
                    && x.attributes() == y.attributes() => {}
            _ => return Ok(false),
        }
        let mut first = doc.children(a).ok_or("왼쪽 자식을 읽을 수 없습니다")?;
        let mut second = doc.children(b).ok_or("오른쪽 자식을 읽을 수 없습니다")?;
        loop {
            match (first.next(), second.next()) {
                (Some(x), Some(y)) => pending.push((x, y)),
                (None, None) => break,
                _ => return Ok(false),
            }
        }
    }
    Ok(true)
}

// 값은 기존 속성 조회로 읽어 고립된 UTF-16 단위를 그대로 보존한다.
pub(super) fn names(bridge: &HostDocumentBridge, id: i32, mode: i32) -> Result<Vec<u16>, String> {
    let node = bridge
        .document
        .node(lookup(bridge, id)?)
        .ok_or("요소를 찾지 못했습니다")?;
    let HostNodeKind::Element(element) = node.kind() else {
        return Err("요소만 속성 이름을 조회할 수 있습니다".to_owned());
    };
    if element.namespace() != HTML_NAMESPACE
        || element.attributes().keys().any(|a| a.namespace().is_some())
    {
        return Err(
            "NotSupportedError: HTML 요소와 이름공간 없는 속성만 열거할 수 있습니다".to_owned(),
        );
    }
    // 복제에는 요소 생성 한 건이 더 필요하다. 이름 열거만 할 때는 묶음 한도가 없다.
    if !matches!(mode, 0 | 1) {
        return Err("속성 목록 조회 방식이 잘못되었습니다".to_owned());
    }
    if mode == 0 && element.attributes().len() >= MAX_BATCH_OPERATIONS {
        return Err("QuotaExceededError: 복사할 속성이 너무 많습니다".to_owned());
    }
    let mut names = vec![element.local_name()];
    names.extend(element.attribute_names().iter().map(|a| a.local_name()));
    let json =
        serde_json::to_string(&names).map_err(|_| "요소와 속성 이름을 변환할 수 없습니다")?;
    Ok(json.encode_utf16().collect())
}

// JS가 동기적으로 한 변경 묶음을 제출할 때 쓸 연속 번호의 시작점이다.
// 조회 자체는 예약하지 않는다. 실제 소비는 기존 consume_creation_ids에서 일어난다.
pub(super) fn candidate(bridge: &HostDocumentBridge, count: i32) -> Result<i32, String> {
    let too_many = "QuotaExceededError: 복제할 노드 연결 키가 부족합니다";
    if count <= 0 || count as usize > MAX_PENDING_EXTERNAL_IDS - bridge.reserved_external_ids.len()
    {
        return Err(too_many.to_owned());
    }
    let start = bridge.next_external_id.ok_or(too_many)?;
    start.checked_add(count - 1).ok_or(too_many)?;
    Ok(start)
}
