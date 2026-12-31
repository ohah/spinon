use super::{
    HostDocumentBridge, MAX_VALUE_UNITS, SpinonDocumentOperation, SpinonDocumentReceipt, read_name,
    read_utf16,
};

// 값까지 쓰는 요청은 단독 선택과 달리 항상 일반 DOM의 소유권으로 처리한다.
pub(super) unsafe fn set_input_value(
    bridge: &mut HostDocumentBridge,
    operation: &SpinonDocumentOperation,
) -> Result<SpinonDocumentReceipt, String> {
    let id = operation.node_id;
    let start = u32::try_from(operation.parent_id).map_err(|_| "잘못된 선택 시작 위치입니다")?;
    let end = u32::try_from(operation.before_id).map_err(|_| "잘못된 선택 끝 위치입니다")?;
    if operation.name_length != 0 || operation.namespace_length != 0 {
        return Err("한 줄 입력의 값과 선택 위치를 확인하세요".into());
    }
    let value = unsafe {
        read_utf16(
            operation.value,
            operation.value_length,
            MAX_VALUE_UNITS,
            "입력값",
            &mut 0,
        )
    }?;
    bridge.set_input_value(id, value, start, end)
}

// DOM에서 온 단일 선택 요청만 노드 소유자 이름으로 실행한다. 일반 묶음과 섞지 않는다.
pub(super) unsafe fn select_input(
    bridge: &mut HostDocumentBridge,
    operation: &SpinonDocumentOperation,
) -> Result<SpinonDocumentReceipt, String> {
    use spinon_core::{DocumentChangeBatch, DocumentOperation};
    let node = bridge
        .handle(operation.node_id)
        .ok_or("선택할 노드를 찾지 못했습니다")?;
    bridge
        .selectable_input(operation.node_id)
        .ok_or("선택할 수 있는 입력이 아닙니다")?;
    let owner = bridge
        .document
        .node(node)
        .ok_or("선택할 입력이 사라졌습니다")?
        .owner();
    let start = u32::try_from(operation.parent_id).map_err(|_| "잘못된 선택 시작 위치입니다")?;
    let end = u32::try_from(operation.before_id).map_err(|_| "잘못된 선택 끝 위치입니다")?;
    let direction =
        unsafe { read_name(operation.name, operation.name_length, "선택 방향", &mut 0) }?;
    let backward = match direction.as_str() {
        "backward" => true,
        "forward" | "none" => false,
        _ => return Err("잘못된 선택 방향입니다".into()),
    };
    if bridge.defer_selection(operation.node_id, start, end, &direction) {
        return Ok(SpinonDocumentReceipt {
            document_revision: bridge.document_revision(),
            render_tree_revision: bridge.render_tree_revision(),
            node_count: bridge.node_count(),
            changed: 0,
        });
    }
    let mut batch = DocumentChangeBatch::new(owner, bridge.document.document_revision());
    batch.push(DocumentOperation::SetSelectionRange {
        node,
        start,
        end,
        backward,
    });
    let mut receipt =
        SpinonDocumentReceipt::from(bridge.document.commit(batch).map_err(|e| e.to_string())?);
    if let Some(request) = bridge.document.node(node).and_then(|n| match n.kind() {
        spinon_core::HostNodeKind::Element(el) => el.selection_request(),
        _ => None,
    }) {
        bridge
            .selections
            .requested(operation.node_id, request.start, request.end, &direction);
    }
    bridge.verified_scan = None;
    receipt.node_count = bridge.node_count();
    Ok(receipt)
}
