use super::{
    DocumentBatchOperation, HostDocumentBridge, MAX_BATCH_OPERATIONS, MAX_BATCH_STRING_UNITS,
    MAX_NAME_UNITS, MAX_VALUE_UNITS,
};
use std::ffi::{c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;

const CALLBACK_OK: i32 = 0;
const CALLBACK_INVALID: i32 = -1;
const CALLBACK_REJECTED: i32 = -2;
const CALLBACK_PANIC: i32 = -3;
const CALLBACK_QUOTA_EXCEEDED: i32 = -4;

pub(crate) const OP_CREATE_ELEMENT: i32 = 1;
pub(crate) const OP_CREATE_TEXT: i32 = 2;
pub(crate) const OP_APPEND: i32 = 3;
pub(crate) const OP_INSERT_BEFORE: i32 = 4;
pub(crate) const OP_REMOVE: i32 = 5;
pub(crate) const OP_SET_TEXT: i32 = 6;
pub(crate) const OP_SET_ATTRIBUTE: i32 = 7;
pub(crate) const OP_REMOVE_ATTRIBUTE: i32 = 8;
const OP_SELECTION: i32 = 9;
const OP_EDIT_SHEET: i32 = 10;
const OP_ADOPT_SHEETS: i32 = 11;
const OP_EDIT_SHEET_MEDIA: i32 = 12;
const OP_INPUT_VALUE: i32 = 13;
const OP_CUSTOM_VALIDITY: i32 = 14;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpinonDocumentOperation {
    pub(crate) kind: i32,
    pub(crate) node_id: i32,
    pub(crate) parent_id: i32,
    pub(crate) before_id: i32,
    pub(crate) namespace: *const u16,
    pub(crate) namespace_length: usize,
    pub(crate) name: *const u16,
    pub(crate) name_length: usize,
    pub(crate) value: *const u16,
    pub(crate) value_length: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpinonDocumentReceipt {
    pub(crate) document_revision: u64,
    pub(crate) render_tree_revision: u64,
    pub(crate) node_count: u64,
    pub(crate) changed: i32,
}

pub(crate) type DocumentCommitCallback = unsafe extern "C" fn(
    *mut c_void,
    i32,
    *const SpinonDocumentOperation,
    usize,
    *mut SpinonDocumentReceipt,
    *mut c_char,
    usize,
) -> i32;

unsafe fn read_utf16(
    value: *const u16,
    length: usize,
    limit: usize,
    field: &str,
    total_units: &mut usize,
) -> Result<Vec<u16>, String> {
    if length > limit {
        return Err(format!("{field}가 허용 길이를 초과했습니다: {length}"));
    }
    *total_units = total_units
        .checked_add(length)
        .filter(|units| *units <= MAX_BATCH_STRING_UNITS)
        .ok_or_else(|| {
            format!(
                "문서 변경 묶음 문자열은 UTF-16 코드 단위 {MAX_BATCH_STRING_UNITS}개까지 허용합니다"
            )
        })?;
    if length == 0 {
        return Ok(Vec::new());
    }
    if value.is_null() {
        return Err(format!("{field} 포인터가 비어 있습니다"));
    }
    Ok(unsafe { slice::from_raw_parts(value, length) }.to_vec())
}

unsafe fn read_name(
    value: *const u16,
    length: usize,
    field: &str,
    total_units: &mut usize,
) -> Result<String, String> {
    let units = unsafe { read_utf16(value, length, MAX_NAME_UNITS, field, total_units)? };
    String::from_utf16(&units).map_err(|_| format!("{field}에 짝이 맞지 않는 UTF-16이 있습니다"))
}

unsafe fn decode_operations(
    raw: *const SpinonDocumentOperation,
    count: usize,
) -> Result<Vec<DocumentBatchOperation>, String> {
    if count > MAX_BATCH_OPERATIONS {
        return Err(format!(
            "문서 변경 묶음은 최대 {MAX_BATCH_OPERATIONS}개 작업까지 허용합니다"
        ));
    }
    if count > 0 && raw.is_null() {
        return Err("문서 변경 작업 포인터가 비어 있습니다".to_owned());
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut decoded = Vec::with_capacity(count);
    let mut total_units = 0;
    for (index, operation) in unsafe { slice::from_raw_parts(raw, count) }
        .iter()
        .enumerate()
    {
        let at = |message: String| format!("문서 변경 {index}에서 거부했습니다: {message}");
        decoded.push(match operation.kind {
            OP_CREATE_ELEMENT => {
                let namespace = unsafe {
                    read_name(
                        operation.namespace,
                        operation.namespace_length,
                        "namespace",
                        &mut total_units,
                    )
                }
                .map_err(at)?;
                let name = unsafe {
                    read_name(
                        operation.name,
                        operation.name_length,
                        "이름",
                        &mut total_units,
                    )
                }
                .map_err(at)?;
                DocumentBatchOperation::CreateElement {
                    id: operation.node_id,
                    namespace,
                    name,
                }
            }
            OP_CREATE_TEXT => DocumentBatchOperation::CreateText {
                id: operation.node_id,
                data: unsafe {
                    read_utf16(
                        operation.value,
                        operation.value_length,
                        MAX_VALUE_UNITS,
                        "문자열 값",
                        &mut total_units,
                    )
                }
                .map_err(at)?,
            },
            OP_APPEND => DocumentBatchOperation::Append {
                parent: operation.parent_id,
                node: operation.node_id,
            },
            OP_INSERT_BEFORE => DocumentBatchOperation::InsertBefore {
                parent: operation.parent_id,
                node: operation.node_id,
                before: operation.before_id,
            },
            OP_REMOVE => DocumentBatchOperation::Remove {
                parent: operation.parent_id,
                node: operation.node_id,
            },
            OP_SET_TEXT => DocumentBatchOperation::SetText {
                node: operation.node_id,
                data: unsafe {
                    read_utf16(
                        operation.value,
                        operation.value_length,
                        MAX_VALUE_UNITS,
                        "문자열 값",
                        &mut total_units,
                    )
                }
                .map_err(at)?,
            },
            OP_SET_ATTRIBUTE => {
                let name = unsafe {
                    read_name(
                        operation.name,
                        operation.name_length,
                        "이름",
                        &mut total_units,
                    )
                }
                .map_err(at)?;
                let value = unsafe {
                    read_utf16(
                        operation.value,
                        operation.value_length,
                        MAX_VALUE_UNITS,
                        "문자열 값",
                        &mut total_units,
                    )
                }
                .map_err(at)?;
                DocumentBatchOperation::SetAttribute {
                    node: operation.node_id,
                    name,
                    value,
                }
            }
            OP_REMOVE_ATTRIBUTE => DocumentBatchOperation::RemoveAttribute {
                node: operation.node_id,
                name: unsafe {
                    read_name(
                        operation.name,
                        operation.name_length,
                        "이름",
                        &mut total_units,
                    )
                }
                .map_err(at)?,
            },
            unknown => return Err(at(format!("알 수 없는 변경 종류입니다: {unknown}"))),
        });
    }
    Ok(decoded)
}

fn write_error(output: *mut c_char, capacity: usize, message: &str) {
    if output.is_null() || capacity == 0 {
        return;
    }
    let max = capacity - 1;
    let mut length = message.len().min(max);
    while !message.is_char_boundary(length) {
        length -= 1;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(message.as_ptr(), output.cast::<u8>(), length);
        *output.add(length) = 0;
    }
}

// 값까지 쓰는 요청은 단독 선택과 달리 항상 일반 DOM의 소유권으로 처리한다.
unsafe fn set_input_value(
    bridge: &mut HostDocumentBridge,
    operation: &SpinonDocumentOperation,
) -> Result<SpinonDocumentReceipt, String> {
    let id = operation.node_id;
    let node = bridge.handle(id).ok_or("입력 노드를 찾지 못했습니다")?;
    let start = u32::try_from(operation.parent_id).map_err(|_| "잘못된 선택 시작 위치입니다")?;
    let end = u32::try_from(operation.before_id).map_err(|_| "잘못된 선택 끝 위치입니다")?;
    if operation.name_length != 0
        || operation.namespace_length != 0
        || start > end
        || end as usize > operation.value_length
    {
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
    if value.iter().any(|c| matches!(c, 10 | 13)) {
        return Err("한 줄 입력에 줄바꿈이 있습니다".into());
    }
    let change = DocumentBatchOperation::SetAttribute {
        node: id,
        name: "value".into(),
        value,
    };
    let receipt = bridge.commit_with_range(bridge.owner, &[change], Some((node, start, end)))?;
    bridge.selections.requested(id, start, end, "none");
    Ok(receipt)
}

// DOM에서 온 단일 선택 요청만 노드 소유자 이름으로 실행한다. 일반 묶음과 섞지 않는다.
unsafe fn select_input(
    bridge: &mut HostDocumentBridge,
    operation: &SpinonDocumentOperation,
) -> Result<SpinonDocumentReceipt, String> {
    use spinon_core::{DocumentChangeBatch, DocumentOperation};
    let node = bridge
        .handle(operation.node_id)
        .ok_or("선택할 노드를 찾지 못했습니다")?;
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

// 연결 번호를 확인한 style 요소의 시트만 편집한다. 일반 DOM 연산과 섞을 수 없다.
unsafe fn edit_sheet(
    bridge: &mut HostDocumentBridge,
    operation: &SpinonDocumentOperation,
) -> Result<SpinonDocumentReceipt, String> {
    let mut units = 0;
    let token = unsafe {
        read_name(
            operation.name,
            operation.name_length,
            "시트 연결 번호",
            &mut units,
        )
    }?;
    if operation.kind == OP_EDIT_SHEET_MEDIA {
        if operation.parent_id != 0 || operation.before_id != 0 || operation.namespace_length != 0 {
            return Err("시트의 매체 조건 명령이 잘못됐습니다".into());
        }
        let value = unsafe {
            read_utf16(
                operation.value,
                operation.value_length,
                MAX_VALUE_UNITS,
                "시트 매체 조건",
                &mut units,
            )
        }?;
        let media = String::from_utf16(&value).map_err(|_| "잘못된 매체 조건 문자열입니다")?;
        return bridge.edit_sheet_media(operation.node_id, &token, media);
    }
    let disabled = match operation.parent_id {
        0 => false,
        1 => true,
        _ => return Err("잘못된 시트 활성 상태입니다".into()),
    };
    let css = match operation.before_id {
        0 if operation.value_length == 0 => None,
        1 => {
            let value = unsafe {
                read_utf16(
                    operation.value,
                    operation.value_length,
                    MAX_VALUE_UNITS,
                    "시트 규칙",
                    &mut units,
                )
            }?;
            Some(String::from_utf16(&value).map_err(|_| "시트 규칙에 잘못된 UTF-16이 있습니다")?)
        }
        _ => return Err("잘못된 시트 편집 상태입니다".into()),
    };
    bridge.edit_sheet(operation.node_id, &token, disabled, css)
}

pub(crate) unsafe extern "C" fn commit_callback(
    user_data: *mut c_void,
    writer: i32,
    operations: *const SpinonDocumentOperation,
    count: usize,
    output: *mut SpinonDocumentReceipt,
    error_output: *mut c_char,
    error_capacity: usize,
) -> i32 {
    if user_data.is_null() || output.is_null() || (count > 0 && operations.is_null()) {
        write_error(
            error_output,
            error_capacity,
            "문서 변경 callback 인자가 잘못되었습니다",
        );
        return CALLBACK_INVALID;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let bridge = unsafe { &mut *user_data.cast::<HostDocumentBridge>() };
        if count == 1 && writer == 0 && unsafe { (*operations).kind } == OP_CUSTOM_VALIDITY {
            let op = unsafe { &*operations };
            if op.parent_id != 0
                || op.before_id != 0
                || op.namespace_length != 0
                || op.name_length != 0
            {
                return Err("입력 오류에는 노드와 문구만 지정합니다".into());
            }
            let value = unsafe {
                read_utf16(
                    op.value,
                    op.value_length,
                    MAX_VALUE_UNITS,
                    "입력 오류",
                    &mut 0,
                )
            }?;
            return bridge.set_custom_validity(op.node_id, value);
        }
        if count == 1 && writer == 0 && unsafe { (*operations).kind } == OP_INPUT_VALUE {
            return unsafe { set_input_value(bridge, &*operations) };
        }
        if count == 1 && writer == 0 && unsafe { (*operations).kind } == OP_SELECTION {
            return unsafe { select_input(bridge, &*operations) };
        }
        if count == 1 && writer == 0 && unsafe { (*operations).kind } == OP_ADOPT_SHEETS {
            let operation = unsafe { &*operations };
            if operation.node_id != 0
                || operation.parent_id != 0
                || operation.before_id != 0
                || operation.name_length != 0
                || operation.namespace_length != 0
            {
                return Err("문서 전체의 시트에는 노드나 이름을 지정할 수 없습니다".into());
            }
            let value = unsafe {
                read_utf16(
                    operation.value,
                    operation.value_length,
                    MAX_VALUE_UNITS,
                    "생성 시트",
                    &mut 0,
                )
            }?;
            let input = String::from_utf16(&value).map_err(|_| "잘못된 생성 시트 문자열입니다")?;
            return bridge.adopt_sheets(&input);
        }
        if count == 1
            && writer == 0
            && matches!(
                unsafe { (*operations).kind },
                OP_EDIT_SHEET | OP_EDIT_SHEET_MEDIA
            )
        {
            return unsafe { edit_sheet(bridge, &*operations) };
        }
        let decoded = unsafe { decode_operations(operations, count) }?;
        match writer {
            0 => bridge.commit(&decoded),
            1 => bridge.commit_renderer(&decoded),
            _ => Err("문서 변경 출처가 잘못되었습니다".to_owned()),
        }
    }));
    match result {
        Ok(Ok(receipt)) => {
            unsafe { output.write(receipt) };
            CALLBACK_OK
        }
        Ok(Err(error)) => {
            write_error(error_output, error_capacity, &error);
            if error.contains("QuotaExceededError:") {
                CALLBACK_QUOTA_EXCEEDED
            } else {
                CALLBACK_REJECTED
            }
        }
        Err(_) => {
            write_error(
                error_output,
                error_capacity,
                "문서 변경 callback에서 패닉을 복구했습니다",
            );
            CALLBACK_PANIC
        }
    }
}
