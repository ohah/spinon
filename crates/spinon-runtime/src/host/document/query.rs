use super::HostDocumentBridge;
use spinon_core::{AttributeName, HostNodeKind, HostParent};
use std::ffi::{c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;

mod css;
mod structure;
use structure::node_id;

const CALLBACK_OK: i32 = 0;
const CALLBACK_INVALID: i32 = -1;
const CALLBACK_REJECTED: i32 = -2;
const CALLBACK_PANIC: i32 = -3;
const CALLBACK_BUFFER_TOO_SMALL: i32 = 1;
const MAX_QUERY_NAME_UNITS: usize = 1024;
const MAX_QUERY_OUTPUT_UNITS: usize = 16_777_216;
const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

pub(crate) const QUERY_NODE_INFO: i32 = 1;
pub(crate) const QUERY_PARENT: i32 = 2;
pub(crate) const QUERY_CHILD_COUNT: i32 = 3;
pub(crate) const QUERY_CHILD_AT: i32 = 4;
pub(crate) const QUERY_NEXT_SIBLING: i32 = 5;
pub(crate) const QUERY_TEXT_CONTENT: i32 = 6;
pub(crate) const QUERY_ATTRIBUTE: i32 = 7;
pub(crate) const QUERY_NEXT_ID: i32 = 8;
pub(crate) const QUERY_SELECTOR: i32 = 9;
pub(crate) const QUERY_LAYOUT: i32 = 10;
pub(crate) const QUERY_INLINE_STYLE: i32 = 11;
pub(crate) const QUERY_EQUAL: i32 = 12;
pub(crate) const QUERY_COPY_NAMES: i32 = 13;
pub(crate) const QUERY_COPY_IDS: i32 = 14;
pub(crate) const QUERY_ELEMENT_NAME: i32 = 15;
pub(crate) const QUERY_SELECTION: i32 = 16;
const QUERY_INPUT_VALUE: i32 = 17;
const QUERY_ACTIVE_INPUT: i32 = 18;
const QUERY_SHEET: i32 = 19;
const QUERY_SHEET_RULE: i32 = 20;
const QUERY_RULE_STYLE: i32 = 21;
const QUERY_INSERT_TREE: i32 = 22;
const QUERY_PARSE_SHEET: i32 = 23;
const QUERY_MEDIA_LIST: i32 = 24;
const QUERY_TEXT_VALIDITY: i32 = 25;
const QUERY_VALIDATION_MESSAGE: i32 = 26;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpinonDocumentQuery {
    pub(crate) kind: i32,
    pub(crate) node_id: i32,
    pub(crate) index: i32,
    pub(crate) name: *const u16,
    pub(crate) name_length: usize,
    pub(crate) output: *mut u16,
    pub(crate) output_capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SpinonDocumentQueryResult {
    pub(crate) exists: i32,
    pub(crate) value: i32,
    pub(crate) output_length: usize,
}

pub(crate) type DocumentQueryCallback = unsafe extern "C" fn(
    *mut c_void,
    *const SpinonDocumentQuery,
    *mut SpinonDocumentQueryResult,
    *mut c_char,
    usize,
) -> i32;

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

unsafe fn query_name(query: &SpinonDocumentQuery) -> Result<String, String> {
    if matches!(
        query.kind,
        QUERY_INLINE_STYLE
            | QUERY_SHEET_RULE
            | QUERY_RULE_STYLE
            | QUERY_INSERT_TREE
            | QUERY_PARSE_SHEET
            | QUERY_MEDIA_LIST
    ) {
        if query.name_length > super::MAX_VALUE_UNITS {
            return Err("QuotaExceededError: CSS 요청이 너무 깁니다".to_owned());
        }
    } else if query.name_length > MAX_QUERY_NAME_UNITS {
        return Err("조회 이름이 허용 길이를 초과했습니다".to_owned());
    }
    if query.name_length == 0 {
        return Ok(String::new());
    }
    if query.name.is_null() {
        return Err("조회 이름 포인터가 비어 있습니다".to_owned());
    }
    let units = unsafe { slice::from_raw_parts(query.name, query.name_length) };
    String::from_utf16(units).map_err(|_| "조회 이름에 짝이 맞지 않는 UTF-16이 있습니다".to_owned())
}

fn read_query(
    bridge: &mut HostDocumentBridge,
    query: &SpinonDocumentQuery,
) -> Result<(SpinonDocumentQueryResult, Vec<u16>), String> {
    let mut result = SpinonDocumentQueryResult::default();
    let mut output = Vec::new();
    match query.kind {
        QUERY_EQUAL => {
            result.value = i32::from(structure::equal(bridge, query.node_id, query.index)?);
            result.exists = 1;
        }
        QUERY_PARSE_SHEET | QUERY_MEDIA_LIST if query.node_id == 0 && query.index == 0 => {
            let input = unsafe { query_name(query)? };
            output = if query.kind == QUERY_PARSE_SHEET {
                super::sheets::encode_tree(
                    spinon_style::cssom_rule_tree(&input)
                        .ok_or("생성 시트의 규칙을 읽지 못했습니다")?,
                )?
            } else {
                let list = spinon_style::cssom_media_queries(&input)
                    .ok_or("매체 조건을 읽지 못했습니다")?;
                serde_json::to_string(&list)
                    .map_err(|e| e.to_string())?
                    .encode_utf16()
                    .collect()
            };
            result.exists = 1;
        }
        QUERY_INSERT_TREE if query.node_id == 0 => {
            let input = unsafe { query_name(query)? };
            output = css::insert_tree(query.index, &input)?;
            result.exists = 1;
        }
        QUERY_RULE_STYLE if query.node_id == 0 => {
            let input = unsafe { query_name(query)? };
            output = css::rule_style(query.index, &input)?;
            result.exists = 1;
        }
        QUERY_SHEET_RULE if query.node_id == 0 => {
            let input = unsafe { query_name(query)? };
            output = css::single_rule(query.index, &input)?;
            result.exists = 1;
        }
        QUERY_SHEET => {
            let value = bridge.read_sheet(query.node_id, query.index)?;
            if matches!(query.index, 1 | 2) && value.is_some() {
                result.value = bridge.sheet_flags(query.node_id);
            }
            result.exists = i32::from(value.is_some());
            output = value.unwrap_or_default();
        }
        QUERY_ACTIVE_INPUT => {
            if query.node_id != 0 || query.index != 0 {
                return Err("활성 입력은 문서에서만 조회합니다".into());
            }
            if let Some(id) = bridge.focused_input() {
                result.exists = 1;
                result.value = id;
            }
        }
        QUERY_TEXT_VALIDITY | QUERY_VALIDATION_MESSAGE
            if query.index == 0 && query.name_length == 0 =>
        {
            let node = bridge
                .handle(query.node_id)
                .ok_or("유효성을 읽을 입력이 없습니다")?;
            if let Some(state) =
                spinon_style::query_text_validity(bridge.snapshot(), node, bridge.query_editor())
                    .map_err(|_| "입력의 유효성을 읽을 수 없습니다")?
            {
                result.exists = 1;
                result.value = i32::from(state.will_validate)
                    | (i32::from(state.value_missing) << 1)
                    | (i32::from(state.custom_error) << 2)
                    | (i32::from(state.type_mismatch) << 3)
                    | (i32::from(state.range_underflow) << 4)
                    | (i32::from(state.range_overflow) << 5)
                    | (i32::from(state.step_mismatch) << 6);
                if query.kind == QUERY_VALIDATION_MESSAGE
                    && state.will_validate
                    && state.custom_error
                {
                    let message = bridge
                        .document
                        .node(node)
                        .and_then(|node| match node.kind() {
                            HostNodeKind::Element(element) => element.custom_validity_message(),
                            HostNodeKind::Text(_) => None,
                        })
                        .ok_or("입력 오류 문구를 찾지 못했습니다")?;
                    output.extend_from_slice(message.code_units());
                }
            }
        }
        QUERY_INPUT_VALUE if query.index == 2 => {
            // 빈 값의 직접 대입도 복제해야 하므로 문자열과 별도로 존재 여부를 넘긴다.
            if let Some(value) = bridge.edited_value(query.node_id) {
                result.exists = 1;
                output.extend_from_slice(value);
            } else if let Some(el) = bridge.input_element(query.node_id) {
                result.value = if el.has_invalid_number_default() {
                    3
                } else {
                    i32::from(el.has_trimmed_input_default())
                        + i32::from(el.has_trimmed_email_list())
                };
            }
        }
        QUERY_INPUT_VALUE => {
            let (text, composing) = bridge.input_value(query.node_id)?;
            result.exists = 1;
            result.value = i32::from(composing);
            if query.index == 1 {
                // 편집 이벤트의 플래그만 조회할 때 긴 문자열을 다시 넘기지 않는다.
                result.value |= i32::from(bridge.editor_moved(query.node_id)) << 1;
            } else {
                if let Some(el) = bridge.input_element(query.node_id) {
                    result.value |= i32::from(el.has_input_value_mode()) << 1;
                    let absent = el.edited_input_value().is_none()
                        && !el
                            .attributes()
                            .keys()
                            .any(|name| name.namespace().is_none() && name.local_name() == "value");
                    result.value |= i32::from(absent) << 2;
                }
                output = text.into_owned();
            }
        }
        QUERY_SELECTION => {
            if let Some(value) = bridge.selection_component(query.node_id, query.index)? {
                result.value = value;
                result.exists = 1;
            }
        }
        QUERY_ELEMENT_NAME => {
            output = structure::element_name(bridge, query.node_id, query.index)?;
            result.exists = 1;
        }
        QUERY_COPY_NAMES => {
            output = structure::names(bridge, query.node_id, query.index)?;
            result.exists = 1;
        }
        QUERY_COPY_IDS => {
            result.value = structure::candidate(bridge, query.index)?;
            result.exists = 1;
        }
        QUERY_INLINE_STYLE => {
            let input = unsafe { query_name(query)? };
            output = css::inline_style(bridge, query.node_id, query.index, &input)?;
            result.exists = 1;
        }
        QUERY_LAYOUT => {
            let handle = bridge
                .handle(query.node_id)
                .ok_or("알 수 없는 노드 연결 키입니다")?;
            let Some(HostNodeKind::Element(element)) =
                bridge.document.node(handle).map(|n| n.kind())
            else {
                return Err("요소의 상자만 조회할 수 있습니다".to_owned());
            };
            match query.index {
                0 | 1 => {}
                2 if element.namespace() == HTML_NAMESPACE && element.local_name() == "img" => {}
                _ => return Err("지원하지 않는 장면 조회 번호입니다".to_owned()),
            }
            let mut current = handle;
            loop {
                match bridge.document.parent(current) {
                    Some(HostParent::Root) => break,
                    Some(HostParent::Node(parent)) => current = parent,
                    None => return Ok((result, output)),
                }
            }
            if let Some(data) = bridge.layout.as_ref().and_then(|reader| {
                let document = bridge.document_revision();
                let tree = bridge.render_tree_revision();
                if query.index == 2 {
                    reader.image_dimensions(handle, document, tree)
                } else {
                    reader.read(handle, document, tree, query.index == 1)
                }
            }) {
                result.exists = 1;
                output.extend(data.to_string().encode_utf16());
            } else {
                result.value = 1;
            }
        }
        QUERY_SELECTOR => {
            let selector = unsafe { query_name(query)? };
            // 비트 2는 blur와 focusout 전파 중인 선택자 조회다.
            let leaving = query.index & 4 != 0;
            if leaving && bridge.departing_input.is_none() {
                return Err("포커스 이탈 중에만 이전 입력을 조회할 수 있습니다".to_owned());
            }
            let mode = match query.index & !4 {
                0 => spinon_style::DomQuery::First,
                1 => spinon_style::DomQuery::All,
                2 => spinon_style::DomQuery::Matches,
                3 => spinon_style::DomQuery::Closest,
                _ => return Err("알 수 없는 선택자 조회 모드입니다".to_owned()),
            };
            let scope = if query.node_id == 0 {
                None
            } else {
                Some(
                    bridge
                        .handle(query.node_id)
                        .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?,
                )
            };
            let nodes = spinon_style::query_dom_with_editor(
                bridge.focus_snapshot(leaving),
                scope,
                mode,
                &selector,
                bridge.query_editor(),
            )
            .map_err(|error| match error {
                spinon_style::DomQueryError::Syntax => "SyntaxError: 잘못된 선택자입니다",
                spinon_style::DomQueryError::Limit => {
                    "QuotaExceededError: 선택자 한도를 넘었습니다"
                }
                spinon_style::DomQueryError::InvalidTree => "선택자 조회 기준이 잘못되었습니다",
            })?;
            if let Some(first) = nodes.first() {
                result.exists = 1;
                result.value = node_id(bridge, *first)?;
            }
            if mode == spinon_style::DomQuery::All {
                // 문자열 버퍼에 양의 연결 키만 문서 순서대로 전달한다. 포인터는 보관하지 않는다.
                for node in nodes {
                    if !output.is_empty() {
                        output.push(u16::from(b','));
                    }
                    output.extend(node_id(bridge, node)?.to_string().encode_utf16());
                    if output.len() > MAX_QUERY_OUTPUT_UNITS {
                        return Err("QuotaExceededError: 선택자 결과 한도를 넘었습니다".to_owned());
                    }
                }
            }
        }
        QUERY_NEXT_ID => {
            result.value = bridge.next_external_id()?;
        }
        QUERY_NODE_INFO => {
            if query.node_id <= 0 {
                return Err("노드 정보 조회에는 양의 노드 ID가 필요합니다".to_owned());
            }
            let handle = bridge
                .handle(query.node_id)
                .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
            let node = bridge
                .document
                .node(handle)
                .ok_or_else(|| "문서 snapshot에서 노드를 찾지 못했습니다".to_owned())?;
            result.exists = 1;
            match node.kind() {
                HostNodeKind::Element(element) => {
                    result.value = 1;
                    let name = if element.namespace() == HTML_NAMESPACE {
                        element.local_name().to_ascii_uppercase()
                    } else {
                        element.local_name().to_owned()
                    };
                    output = name.encode_utf16().collect();
                }
                HostNodeKind::Text(_) => {
                    result.value = 3;
                    output = "#text".encode_utf16().collect();
                }
            }
        }
        QUERY_PARENT => {
            if query.node_id <= 0 {
                return Err("부모 조회에는 양의 노드 ID가 필요합니다".to_owned());
            }
            let handle = bridge
                .handle(query.node_id)
                .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
            if let Some(parent) = bridge.document.parent(handle) {
                result.exists = 1;
                result.value = match parent {
                    HostParent::Root => 0,
                    HostParent::Node(parent) => node_id(bridge, parent)?,
                };
            }
        }
        QUERY_CHILD_COUNT => {
            if query.node_id == 0 {
                result.value = bridge.document.root_children().count() as i32;
            } else {
                let handle = bridge
                    .handle(query.node_id)
                    .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
                result.value = bridge
                    .document
                    .children(handle)
                    .map_or(0, |children| children.count() as i32);
            }
            result.exists = 1;
        }
        QUERY_CHILD_AT => {
            if query.index < 0 {
                return Err("자식 인덱스가 음수입니다".to_owned());
            }
            let document = &bridge.document;
            let child = if query.node_id == 0 {
                document.root_children().nth(query.index as usize)
            } else {
                let handle = bridge
                    .handle(query.node_id)
                    .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
                document
                    .children(handle)
                    .and_then(|mut children| children.nth(query.index as usize))
            };
            if let Some(child) = child {
                result.exists = 1;
                result.value = node_id(bridge, child)?;
            }
        }
        QUERY_NEXT_SIBLING => {
            if query.node_id <= 0 {
                return Err("형제 조회에는 양의 노드 ID가 필요합니다".to_owned());
            }
            let handle = bridge
                .handle(query.node_id)
                .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
            if let Some(next) = bridge.document.next_sibling(handle) {
                result.exists = 1;
                result.value = node_id(bridge, next)?;
            }
        }
        QUERY_TEXT_CONTENT => {
            if query.node_id <= 0 {
                return Err("textContent 조회에는 양의 노드 ID가 필요합니다".to_owned());
            }
            let handle = bridge
                .handle(query.node_id)
                .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
            let text = bridge
                .document
                .text_content(handle)
                .ok_or_else(|| "문서 snapshot에서 textContent를 만들지 못했습니다".to_owned())?;
            output.extend_from_slice(text.code_units());
            result.exists = 1;
        }
        QUERY_ATTRIBUTE => {
            if query.node_id <= 0 {
                return Err("속성 조회에는 양의 노드 ID가 필요합니다".to_owned());
            }
            let name = unsafe { query_name(query)? };
            let name = AttributeName::new(None, name)
                .ok_or_else(|| "속성 이름이 잘못되었습니다".to_owned())?;
            let handle = bridge
                .handle(query.node_id)
                .ok_or_else(|| "알 수 없는 노드 연결 키입니다".to_owned())?;
            let node = bridge
                .document
                .node(handle)
                .ok_or_else(|| "문서 snapshot에서 노드를 찾지 못했습니다".to_owned())?;
            if let HostNodeKind::Element(element) = node.kind()
                && let Some(value) = element.attribute(&name)
            {
                result.exists = 1;
                output.extend_from_slice(value.code_units());
            }
        }
        unknown => return Err(format!("알 수 없는 문서 조회 종류입니다: {unknown}")),
    }
    if output.len() > MAX_QUERY_OUTPUT_UNITS {
        return Err("문서 조회 결과가 허용 길이를 초과했습니다".to_owned());
    }
    result.output_length = output.len();
    Ok((result, output))
}

/// Rust 문서 상태를 읽고 facade 노드 ID를 예약하는 V8 callback입니다.
///
/// # Safety
/// `user_data`는 owner 실행기에서 유일하게 접근 가능한 `HostDocumentBridge`여야 합니다.
/// query/result와 선택적 UTF-16·오류 buffer는 호출 중 유효해야 하고, output capacity는
/// output buffer의 실제 크기와 같아야 합니다.
pub(crate) unsafe extern "C" fn query_callback(
    user_data: *mut c_void,
    query: *const SpinonDocumentQuery,
    output: *mut SpinonDocumentQueryResult,
    error_output: *mut c_char,
    error_capacity: usize,
) -> i32 {
    if user_data.is_null() || query.is_null() || output.is_null() {
        write_error(
            error_output,
            error_capacity,
            "문서 조회 callback 인자가 잘못되었습니다",
        );
        return CALLBACK_INVALID;
    }
    let query = unsafe { &*query };
    let bridge = unsafe { &mut *user_data.cast::<HostDocumentBridge>() };
    let result = catch_unwind(AssertUnwindSafe(|| read_query(bridge, query)));
    match result {
        Ok(Ok((result, value))) => {
            if query.output_capacity < value.len() || (!value.is_empty() && query.output.is_null())
            {
                unsafe { output.write(result) };
                return CALLBACK_BUFFER_TOO_SMALL;
            }
            if !value.is_empty() {
                unsafe {
                    std::ptr::copy_nonoverlapping(value.as_ptr(), query.output, value.len());
                }
            }
            unsafe { output.write(result) };
            CALLBACK_OK
        }
        Ok(Err(error)) => {
            write_error(error_output, error_capacity, &error);
            CALLBACK_REJECTED
        }
        Err(_) => {
            write_error(
                error_output,
                error_capacity,
                "문서 조회 callback에서 패닉을 복구했습니다",
            );
            CALLBACK_PANIC
        }
    }
}

#[cfg(test)]
mod adopted_tests;
#[cfg(test)]
mod editability_tests;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod sheet_tests;
#[cfg(test)]
mod tap_tests;
#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;
#[cfg(test)]
mod validity_tests;
