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
        host.edit_text(node, value, Some(positions), timeout),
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
    let (Some(host), Some(node)) = (raw_host(host), NodeId::new(node)) else {
        return ERR_ARGUMENT;
    };
    let positions = [anchor, caret];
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
        .observe_selection(key, node, value, positions)
        .status
}

#[cfg(test)]
mod tests {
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
