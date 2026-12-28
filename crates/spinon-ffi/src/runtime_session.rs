mod modules;
mod ota;
mod scheduler;
#[cfg(feature = "ota-preview")]
pub(crate) use ota::{now, watched};
use spinon_runtime::{
    MemoryPressureLevel, ROOT_HTML_SOURCE_MAX_BYTES, RuntimeSession, TaskPriority,
};
use std::ffi::{CStr, c_char};
use std::ptr;

const ERR_ARGUMENT: i32 = -1;
const ERR_OUTPUT_TOO_SMALL: i32 = -3;

#[repr(C)]
pub struct SpinonRuntimeSession {
    _private: [u8; 0],
}

fn task_priority_from_abi(value: i32) -> Option<TaskPriority> {
    match value {
        0 => Some(TaskPriority::UserBlocking),
        1 => Some(TaskPriority::UserVisible),
        2 => Some(TaskPriority::Background),
        _ => None,
    }
}

fn memory_pressure_level_from_abi(value: i32) -> Option<MemoryPressureLevel> {
    match value {
        0 => Some(MemoryPressureLevel::None),
        1 => Some(MemoryPressureLevel::Moderate),
        2 => Some(MemoryPressureLevel::Critical),
        _ => None,
    }
}

fn copy_report(report: &str, output: &mut [u8]) -> bool {
    let bytes = report.as_bytes();
    if output.len() <= bytes.len() {
        if let Some(first) = output.first_mut() {
            *first = 0;
        }
        return false;
    }
    output[..bytes.len()].copy_from_slice(bytes);
    output[bytes.len()] = 0;
    true
}

unsafe fn write_report(output: *mut c_char, capacity: usize, report: &str) -> bool {
    if output.is_null() || capacity == 0 {
        return false;
    }
    let output = unsafe { std::slice::from_raw_parts_mut(output.cast::<u8>(), capacity) };
    copy_report(report, output)
}

fn write_response(
    response: spinon_runtime::OperationResponse,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if !unsafe { write_report(output, output_capacity, &response.report) } {
        return ERR_OUTPUT_TOO_SMALL;
    }
    response.status
}

/// 전용 V8 세션을 만들고 초기화 보고를 출력합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_new(
    output: *mut c_char,
    output_capacity: usize,
) -> *mut SpinonRuntimeSession {
    unsafe { create_session(output, output_capacity, RuntimeSession::new) }
}

/// 플랫폼이 프레임 신호를 보내는 세션을 보류 상태로 생성합니다.
///
/// # Safety
/// 출력 버퍼는 NULL이거나 output_capacity 바이트만큼 쓸 수 있어야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_new_with_animation_frames(
    output: *mut c_char,
    output_capacity: usize,
) -> *mut SpinonRuntimeSession {
    unsafe {
        create_session(
            output,
            output_capacity,
            RuntimeSession::new_with_animation_frames,
        )
    }
}

/// 프레임 세션의 가중 순환 선택기를 사용합니다. 정지 및 해제 계약은 기존과 같습니다.
///
/// # Safety
/// 출력 버퍼는 NULL이거나 output_capacity 바이트만큼 쓸 수 있어야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_new_with_weighted_animation_frames(
    output: *mut c_char,
    output_capacity: usize,
) -> *mut SpinonRuntimeSession {
    unsafe {
        create_session(
            output,
            output_capacity,
            RuntimeSession::new_with_weighted_animation_frames,
        )
    }
}

unsafe fn create_session(
    output: *mut c_char,
    output_capacity: usize,
    create: fn() -> Result<(RuntimeSession, String), String>,
) -> *mut SpinonRuntimeSession {
    if output.is_null() || output_capacity == 0 {
        return ptr::null_mut();
    }
    let (session, report) = match create() {
        Ok(session) => session,
        Err(error) => {
            let _ = unsafe { write_report(output, output_capacity, &error) };
            return ptr::null_mut();
        }
    };
    if !unsafe { write_report(output, output_capacity, &report) } {
        drop(session);
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(session)).cast::<SpinonRuntimeSession>()
}

/// HTML document를 초기 HostDocument로 가져온 V8 세션을 만듭니다.
///
/// # Safety
/// `source`는 `source_length` bytes를 읽을 수 있어야 하며 `output`은
/// `output_capacity` bytes를 쓸 수 있어야 합니다. 두 범위는 서로 겹치지 않아야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_new_with_root_html(
    source: *const c_char,
    source_length: usize,
    output: *mut c_char,
    output_capacity: usize,
) -> *mut SpinonRuntimeSession {
    if output.is_null() || output_capacity == 0 {
        return ptr::null_mut();
    }
    if source_length > ROOT_HTML_SOURCE_MAX_BYTES {
        let _ = unsafe {
            write_report(
                output,
                output_capacity,
                "루트 HTML이 허용 크기를 초과했습니다",
            )
        };
        return ptr::null_mut();
    }
    let source_bytes = if source_length == 0 {
        &[][..]
    } else if source.is_null() {
        let _ = unsafe {
            write_report(
                output,
                output_capacity,
                "루트 HTML source 포인터가 비었습니다",
            )
        };
        return ptr::null_mut();
    } else {
        unsafe { std::slice::from_raw_parts(source.cast::<u8>(), source_length) }
    };
    let source = match std::str::from_utf8(source_bytes) {
        Ok(source) => source,
        Err(_) => {
            let _ = unsafe {
                write_report(
                    output,
                    output_capacity,
                    "루트 HTML source는 UTF-8이어야 합니다",
                )
            };
            return ptr::null_mut();
        }
    };
    let (session, report) = match RuntimeSession::new_with_root_html(source) {
        Ok(session) => session,
        Err(error) => {
            let _ = unsafe { write_report(output, output_capacity, &error) };
            return ptr::null_mut();
        }
    };
    if !unsafe { write_report(output, output_capacity, &report) } {
        drop(session);
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(session)).cast::<SpinonRuntimeSession>()
}

/// 기본 우선순위로 JavaScript를 실행합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_eval(
    session: *mut SpinonRuntimeSession,
    source: *const c_char,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    unsafe {
        session_eval_with_priority(
            session,
            source,
            TaskPriority::UserVisible,
            output,
            output_capacity,
        )
    }
}

/// 지정한 논리 우선순위로 JavaScript를 실행합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_eval_with_priority(
    session: *mut SpinonRuntimeSession,
    source: *const c_char,
    priority: i32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    let Some(priority) = task_priority_from_abi(priority) else {
        return ERR_ARGUMENT;
    };
    unsafe { session_eval_with_priority(session, source, priority, output, output_capacity) }
}

unsafe fn session_eval_with_priority(
    session: *mut SpinonRuntimeSession,
    source: *const c_char,
    priority: TaskPriority,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if session.is_null() || source.is_null() || output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let source = match unsafe { CStr::from_ptr(source) }.to_str() {
        Ok(source) => source,
        Err(_) => return ERR_ARGUMENT,
    };
    let response = unsafe { &*session.cast::<RuntimeSession>() }.eval(source, priority);
    write_response(response, output, output_capacity)
}

#[cfg(test)]
mod root_html_tests {
    use super::spinon_runtime_session_new_with_root_html;
    use std::ffi::CStr;

    #[test]
    fn c_abi_rejects_non_utf8_source_before_creating_a_session() {
        let source = [0xff_u8];
        let mut output = [0_u8; 128];
        let session = unsafe {
            spinon_runtime_session_new_with_root_html(
                source.as_ptr().cast(),
                source.len(),
                output.as_mut_ptr().cast(),
                output.len(),
            )
        };

        assert!(session.is_null());
        let report = unsafe { CStr::from_ptr(output.as_ptr().cast()) }
            .to_str()
            .unwrap();
        assert_eq!(report, "루트 HTML source는 UTF-8이어야 합니다");
    }

    #[test]
    fn c_abi_rejects_oversized_source_before_reading_it() {
        let mut output = [0_u8; 128];
        let session = unsafe {
            spinon_runtime_session_new_with_root_html(
                std::ptr::null(),
                super::ROOT_HTML_SOURCE_MAX_BYTES + 1,
                output.as_mut_ptr().cast(),
                output.len(),
            )
        };

        assert!(session.is_null());
        let report = unsafe { CStr::from_ptr(output.as_ptr().cast()) }
            .to_str()
            .unwrap();
        assert_eq!(report, "루트 HTML이 허용 크기를 초과했습니다");
    }
}

/// 이벤트 작업을 user-blocking 우선순위로 실행합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_dispatch(
    session: *mut SpinonRuntimeSession,
    node_id: i32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    unsafe {
        session_dispatch_with_priority(
            session,
            node_id,
            TaskPriority::UserBlocking,
            output,
            output_capacity,
        )
    }
}

/// 지정한 논리 우선순위로 이벤트 작업을 실행합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_dispatch_with_priority(
    session: *mut SpinonRuntimeSession,
    node_id: i32,
    priority: i32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    let Some(priority) = task_priority_from_abi(priority) else {
        return ERR_ARGUMENT;
    };
    unsafe { session_dispatch_with_priority(session, node_id, priority, output, output_capacity) }
}

unsafe fn session_dispatch_with_priority(
    session: *mut SpinonRuntimeSession,
    node_id: i32,
    priority: TaskPriority,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if session.is_null() || output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let response = unsafe { &*session.cast::<RuntimeSession>() }.dispatch(node_id, priority);
    write_response(response, output, output_capacity)
}

/// 0은 보류, 이전 세대보다 큰 값은 재개입니다.
///
/// # Safety
/// 세션 포인터는 NULL 또는 유효한 세션이어야 합니다. 해제와 겹치면 안 됩니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_set_frame_epoch(
    session: *mut SpinonRuntimeSession,
    epoch: u64,
) -> i32 {
    if session.is_null() {
        return ERR_ARGUMENT;
    }
    unsafe { &*session.cast::<RuntimeSession>() }.set_frame_epoch(epoch)
}

/// 같은 세대에서 더 새로운 프레임 신호 한 개를 대기 없이 접수합니다.
///
/// # Safety
/// 세션 포인터는 NULL 또는 유효한 세션이어야 합니다. 해제와 겹치면 안 됩니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_try_submit_frame(
    session: *mut SpinonRuntimeSession,
    epoch: u64,
    id: u64,
    age_us: u64,
) -> i32 {
    if session.is_null() {
        return ERR_ARGUMENT;
    }
    unsafe { &*session.cast::<RuntimeSession>() }.try_submit_frame(epoch, id, age_us)
}

/// 호스트가 타이머 작업 선택을 보류(1)하거나 재개(0)합니다.
///
/// # Safety
/// 세션 포인터는 NULL이거나 아직 해제하지 않은 유효한 세션이어야 합니다.
/// 이 호출과 같은 포인터의 해제를 동시에 실행하면 안 됩니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_set_timers_paused(
    session: *mut SpinonRuntimeSession,
    paused: i32,
) -> i32 {
    if session.is_null() || !matches!(paused, 0 | 1) {
        return ERR_ARGUMENT;
    }
    unsafe { &*session.cast::<RuntimeSession>() }.set_timers_paused(paused == 1)
}

/// 실행 중인 JavaScript 취소를 런타임에 요청합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_cancel(session: *mut SpinonRuntimeSession) -> i32 {
    if session.is_null() {
        return ERR_ARGUMENT;
    }
    unsafe { &*session.cast::<RuntimeSession>() }.cancel()
}

/// 호스트가 선택한 메모리 압박 단계를 V8에 전달합니다. 자동 OS 신호 연결은 하지 않습니다.
///
/// # Safety
/// `session`은 `NULL`이거나 아직 해제되지 않은 `spinon_runtime_session_new` 반환 포인터여야
/// 합니다. 이 함수를 실행하는 동안 같은 포인터를 `spinon_runtime_session_free`에 넘기면 안 됩니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_notify_memory_pressure(
    session: *mut SpinonRuntimeSession,
    level: i32,
) -> i32 {
    if session.is_null() {
        return ERR_ARGUMENT;
    }
    let Some(level) = memory_pressure_level_from_abi(level) else {
        return ERR_ARGUMENT;
    };
    unsafe { &*session.cast::<RuntimeSession>() }.notify_memory_pressure(level)
}

/// 모든 세션 호출이 끝난 뒤 세션을 종료합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_session_free(session: *mut SpinonRuntimeSession) {
    if !session.is_null() {
        drop(unsafe { Box::from_raw(session.cast::<RuntimeSession>()) });
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ERR_ARGUMENT, ERR_OUTPUT_TOO_SMALL, copy_report, memory_pressure_level_from_abi,
        task_priority_from_abi,
    };
    use spinon_runtime::{MemoryPressureLevel, TaskPriority};
    use std::ptr;

    #[test]
    fn c_abi_priority_values_match_the_runtime_priorities() {
        assert_eq!(task_priority_from_abi(0), Some(TaskPriority::UserBlocking));
        assert_eq!(task_priority_from_abi(1), Some(TaskPriority::UserVisible));
        assert_eq!(task_priority_from_abi(2), Some(TaskPriority::Background));
        assert_eq!(task_priority_from_abi(3), None);
    }

    #[test]
    fn c_abi_memory_pressure_values_match_the_runtime_levels() {
        assert_eq!(
            memory_pressure_level_from_abi(0),
            Some(MemoryPressureLevel::None)
        );
        assert_eq!(
            memory_pressure_level_from_abi(1),
            Some(MemoryPressureLevel::Moderate)
        );
        assert_eq!(
            memory_pressure_level_from_abi(2),
            Some(MemoryPressureLevel::Critical)
        );
        assert_eq!(memory_pressure_level_from_abi(3), None);
        assert_eq!(memory_pressure_level_from_abi(-1), None);
    }

    #[test]
    fn report_copy_is_nul_terminated_and_rejects_short_buffers() {
        let mut short = [0_u8; 4];
        assert!(!copy_report("four", &mut short));
        assert_eq!(short[0], 0);

        let mut exact = [0_u8; 5];
        assert!(copy_report("four", &mut exact));
        assert_eq!(&exact, b"four\0");

        assert_eq!(
            unsafe {
                super::spinon_runtime_session_eval_with_priority(
                    ptr::null_mut(),
                    c"".as_ptr(),
                    3,
                    ptr::null_mut(),
                    0,
                )
            },
            ERR_ARGUMENT
        );
        assert_ne!(ERR_OUTPUT_TOO_SMALL, ERR_ARGUMENT);
    }
}
