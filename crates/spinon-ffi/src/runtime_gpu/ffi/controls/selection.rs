use super::{
    ERR_ARGUMENT, ERR_STALE, NodeId, SpinonRuntimeGpuHost, c_char, lock, raw_host,
    write_host_coded_result,
};

fn valid(length: usize, positions: [u32; 2]) -> bool {
    length <= 1_048_576 && positions.iter().all(|&i| i as usize <= length)
}

/// 실제 편집과 함께 읽은 두 UTF-16 위치를 같은 입력 콜백에 전달합니다.
///
/// # Safety
/// host는 렌더 큐에서만 사용합니다. 호출 중 text는 length개, output은 capacity 바이트가 유효해야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_edit_selected(
    host: *mut SpinonRuntimeGpuHost,
    node: u64,
    text: *const u16,
    length: usize,
    anchor: u32,
    caret: u32,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let (Some(host), Some(node)) = (raw_host(host), NodeId::new(node)) else {
        return ERR_ARGUMENT;
    };
    let positions = [anchor, caret];
    if text.is_null()
        || !valid(length, positions)
        || timeout == 0
        || output.is_null()
        || capacity == 0
    {
        return ERR_ARGUMENT;
    }
    let value = unsafe { std::slice::from_raw_parts(text, length) }.to_vec();
    write_host_coded_result(
        host.edit_text(node, value, Some(positions), false, timeout),
        output,
        capacity,
    )
}

// OS가 두 위치를 모두 주지 못한 경우만 별도로 표현한다.
fn input_positions(length: usize, anchor: i32, caret: i32) -> Result<Option<[u32; 2]>, i32> {
    if length > 1_048_576 {
        return Err(ERR_ARGUMENT);
    }
    if (anchor, caret) == (-1, -1) {
        return Ok(None);
    }
    let positions = [anchor as u32, caret as u32];
    if !valid(length, positions) {
        return Err(ERR_ARGUMENT);
    }
    Ok(Some(positions))
}

/// 입력값과 선택, 조합 여부를 같은 OS 편집 통지에서 읽어 전달합니다.
///
/// # Safety
/// host는 렌더 큐 전용이며 호출 중 text는 length개 UTF-16 유닛, output은 capacity 바이트가 유효해야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_editor_input(
    host: *mut SpinonRuntimeGpuHost,
    node: u64,
    text: *const u16,
    length: usize,
    anchor: i32,
    caret: i32,
    composing: i32,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let (Some(host), Some(node), Ok(positions)) = (
        raw_host(host),
        NodeId::new(node),
        input_positions(length, anchor, caret),
    ) else {
        return ERR_ARGUMENT;
    };
    if text.is_null()
        || !matches!(composing, 0 | 1)
        || timeout == 0
        || output.is_null()
        || capacity == 0
    {
        return ERR_ARGUMENT;
    }
    let value = unsafe { std::slice::from_raw_parts(text, length) }.to_vec();
    write_host_coded_result(
        host.edit_text(node, value, positions, composing == 1, timeout),
        output,
        capacity,
    )
}

/// 표시한 장면에서 선택만 변경되었습니다. 장면을 소비하거나 입력 이벤트를 만들지 않습니다.
///
/// # Safety
/// 표시와 같은 렌더 큐에서 호출합니다. host와 length개 UTF-16 유닛은 호출 동안 유효해야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_observe_selection(
    host: *mut SpinonRuntimeGpuHost,
    sequence: u64,
    node: u64,
    text: *const u16,
    length: usize,
    anchor: u32,
    caret: u32,
) -> i32 {
    unsafe { observe(host, sequence, node, text, length, [anchor, caret], None) }
}

fn editor_context(
    flags: u32,
    positions: [u32; 2],
) -> Option<spinon_runtime::EditorSelectionContext> {
    let document_order = flags & 2 != 0;
    if flags & !3 != 0 || (document_order && positions[0] > positions[1]) {
        return None;
    }
    Some(spinon_runtime::EditorSelectionContext {
        focused: flags & 1 != 0,
        document_order,
    })
}

/// 위치와 함께 같은 입력의 포커스와 순서를 알립니다. flags의 비트 0은 포커스, 1은 문서 순서입니다.
///
/// # Safety
/// 표시와 같은 렌더 큐에서 호출합니다. host와 length개 UTF-16 유닛은 호출 동안 유효해야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_observe_editor_selection(
    host: *mut SpinonRuntimeGpuHost,
    sequence: u64,
    node: u64,
    text: *const u16,
    length: usize,
    anchor: u32,
    caret: u32,
    flags: u32,
) -> i32 {
    let positions = [anchor, caret];
    let Some(context) = editor_context(flags, positions) else {
        return ERR_ARGUMENT;
    };
    unsafe { observe(host, sequence, node, text, length, positions, Some(context)) }
}

unsafe fn observe(
    host: *mut SpinonRuntimeGpuHost,
    sequence: u64,
    node: u64,
    text: *const u16,
    length: usize,
    positions: [u32; 2],
    context: Option<spinon_runtime::EditorSelectionContext>,
) -> i32 {
    let (Some(host), Some(node)) = (raw_host(host), NodeId::new(node)) else {
        return ERR_ARGUMENT;
    };
    if text.is_null() || !valid(length, positions) {
        return ERR_ARGUMENT;
    }
    let _operation = lock(&host.operation);
    // JS 큐를 기다리는 동안 표시 장면의 잠금을 보유하지 않는다.
    let key = {
        let (seq, current) = host.presentation.lock_current();
        let Some(scene) = current
            .as_ref()
            .filter(|s| s.presented && s.sequence == seq && seq == sequence)
        else {
            return ERR_STALE;
        };
        if !scene.snapshot.boxes().iter().any(|b| b.node_id() == node) {
            return ERR_STALE;
        }
        scene.snapshot.key()
    };
    let value = unsafe { std::slice::from_raw_parts(text, length) }.to_vec();
    host.session
        .observe_editor_selection(key, node, value, positions, context)
        .status
}

#[cfg(test)]
mod tests {
    #[test]
    fn selection_context_requires_known_flags_and_ordered_document_offsets() {
        use super::editor_context;
        for flags in 0..=3 {
            let c = editor_context(flags, [0, 2]).unwrap();
            assert_eq!(c.focused, flags & 1 != 0);
            assert_eq!(c.document_order, flags & 2 != 0);
            assert_eq!(editor_context(flags, [2, 0]).is_some(), flags < 2);
        }
        assert!(editor_context(3, [1, 1]).is_some());
        assert!(editor_context(4, [0, 0]).is_none());
        assert!(editor_context(u32::MAX, [1, 2]).is_none());
    }

    #[test]
    fn editor_position_pair_distinguishes_missing_selection_from_invalid_offsets() {
        use super::input_positions;
        assert_eq!(input_positions(0, -1, -1), Ok(None));
        assert_eq!(input_positions(0, 0, 0), Ok(Some([0, 0])));
        assert_eq!(input_positions(2, 2, 1), Ok(Some([2, 1])));
        for pair in [[0, -1], [-1, 1], [-2, -2], [0, 3], [3, 0]] {
            assert!(input_positions(2, pair[0], pair[1]).is_err());
        }
        assert!(input_positions(1_048_577, -1, -1).is_err());
    }

    #[test]
    fn selection_limits_keep_empty_reversed_and_surrogate_positions() {
        assert!(super::valid(0, [0, 0]));
        assert!(super::valid(3, [3, 1]));
        assert!(super::valid(1_048_576, [0, 1_048_576]));
        assert!(!super::valid(1_048_577, [0, 0]));
        assert!(!super::valid(1, [2, 0]));
        assert!(!super::valid(2, [1, u32::MAX]));
    }
}
