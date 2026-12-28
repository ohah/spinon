use super::{
    ERR_ARGUMENT, ERR_OUTPUT_TOO_SMALL, RuntimeSession, SpinonRuntimeSession, c_char, write_report,
};

/// 스케줄러 계수를 조회합니다. 실패 시 쓸 수 있는 버퍼는 빈 문자열로 만듭니다.
///
/// # Safety
/// 세션은 NULL이거나 호출 내내 유효해야 합니다. 출력은 NULL이거나 지정한 길이만큼
/// 쓸 수 있어야 하며 세션 또는 다른 호출의 버퍼와 겹치지 않아야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_try_scheduler_report(
    session: *mut SpinonRuntimeSession,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    unsafe {
        *output = 0;
    }
    if session.is_null() {
        return ERR_ARGUMENT;
    }
    let session = unsafe { &*session.cast::<RuntimeSession>() };
    let Some(report) = session.try_scheduler_report() else {
        return -5;
    };
    if !unsafe { write_report(output, output_capacity, &report) } {
        return ERR_OUTPUT_TOO_SMALL;
    }
    0
}
