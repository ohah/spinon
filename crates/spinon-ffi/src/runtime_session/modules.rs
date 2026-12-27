use super::{ERR_ARGUMENT, RuntimeSession, SpinonRuntimeSession, TaskPriority, write_response};
use spinon_graph::{Host, open_local};
use spinon_runtime::OperationResponse;
use std::ffi::{CStr, c_char};
use std::path::Path;

#[repr(C)]
pub struct SpinonLocalGraph {
    pub(super) directory: *const c_char,
    pub(super) application_id: *const c_char,
    pub(super) platform: *const c_char,
    pub(super) architecture: *const c_char,
    pub(super) runtime_id: *const c_char,
    pub(super) feature: *const c_char,
}

/// 호출자 스레드에서 로컬 파일을 검증하고 세션 소유 스레드에서만 평가한다.
///
/// # Safety
/// 세션과 입력 구조체는 호출 중 유효해야 한다. 입력 문자열은 NUL로 끝나고,
/// 출력은 다른 인자와 겹치지 않는 output_capacity 바이트의 쓰기 가능한 버퍼여야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_eval_local_graph(
    session: *mut SpinonRuntimeSession,
    input: *const SpinonLocalGraph,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if session.is_null() || input.is_null() || output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let input = unsafe { &*input };
    let [
        Some(dir),
        Some(app),
        Some(platform),
        Some(architecture),
        Some(runtime),
        Some(feature),
    ] = [
        input.directory,
        input.application_id,
        input.platform,
        input.architecture,
        input.runtime_id,
        input.feature,
    ]
    .map(|p| {
        if p.is_null() {
            None
        } else {
            unsafe { CStr::from_ptr(p) }
                .to_str()
                .ok()
                .filter(|s| !s.is_empty())
        }
    })
    else {
        return ERR_ARGUMENT;
    };
    let host = Host {
        application_id: app.into(),
        platform: platform.into(),
        architecture: architecture.into(),
        runtime_id: runtime.into(),
    };
    let response = match open_local(Path::new(dir), host) {
        Ok(snapshot) => unsafe { &*session.cast::<RuntimeSession>() }.eval_graph(
            snapshot,
            feature,
            TaskPriority::UserVisible,
        ),
        Err(error) => OperationResponse {
            status: ERR_ARGUMENT,
            report: format!("로컬 그래프 검증 오류 {error:?}"),
        },
    };
    write_response(response, output, output_capacity)
}
