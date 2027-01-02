use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host, write_host_status};
use crate::runtime_gpu::{ERR_STALE, RuntimeGpuHost, WaitAndPublishOptions, lock};
use std::ffi::{c_char, c_void};
use std::sync::Arc;

/// 앱 JS의 비동기 문서 변경 알림을 한 번 등록합니다.
///
/// # Safety
/// 유효한 host를 렌더 큐에서만 사용합니다. context와 wake는 host_free 반환까지
/// 유효하며 V8 소유 스레드와 프레임 신호를 전달하는 스레드에서 호출 가능해야 합니다. 콜백은 재진입하거나 대기하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_watch_document(
    host: *mut SpinonRuntimeGpuHost,
    wake: Option<unsafe extern "C" fn(*mut c_void)>,
    context: *mut c_void,
) -> i32 {
    let (Some(host), Some(wake)) = (raw_host(host), wake) else {
        return ERR_ARGUMENT;
    };
    if context.is_null() {
        return ERR_ARGUMENT;
    }
    let address = context.expose_provenance();
    // 세션 종료는 소유 스레드와 합류한 뒤 반환한다.
    host.session
        .register_document_wakeup(Arc::new(move || unsafe {
            wake(std::ptr::with_exposed_provenance_mut(address));
        }))
}

/// 앱 비활성 중 만료된 타이머의 새 선택만 중지합니다.
///
/// # Safety
/// host는 유효한 렌더 큐 소유 포인터이며 해제와 경합하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_pause_timers(
    host: *mut SpinonRuntimeGpuHost,
    paused: i32,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    if !matches!(paused, 0 | 1) {
        return ERR_ARGUMENT;
    }
    host.session.set_timers_paused(paused != 0)
}

impl RuntimeGpuHost {
    fn refresh_document(&self, timeout: u64) -> Result<Option<String>, (i32, String)> {
        let _operation = lock(&self.operation);
        let key = {
            let (seq, scene) = self.presentation.lock_current();
            scene
                .as_ref()
                .filter(|scene| scene.sequence == seq)
                .map(|scene| scene.snapshot.key())
        };
        // 다른 입력이 이미 최신 문서를 그렸다면 스크롤과 표시 세대를 유지한다.
        if key.is_some_and(|key| self.session.is_latest_scene(key)) {
            return Ok(None);
        }
        let sequence = self.invalidate_scene().map_err(|e| (ERR_STALE, e))?;
        self.wait_and_publish(sequence, timeout, WaitAndPublishOptions::default())
            .map(Some)
    }
}

/// 문서가 바뀐 경우에만 최신 장면을 준비합니다. draw 전에 호출합니다.
///
/// # Safety
/// 렌더 큐만 host를 사용합니다. output은 호출 동안 capacity 바이트를 쓸 수 있어야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_refresh_document(
    host: *mut SpinonRuntimeGpuHost,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    if timeout == 0 || output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    match host.refresh_document(timeout) {
        Ok(None) => 0,
        Ok(Some(report)) => write_host_status(1, report, output, capacity),
        Err((status, report)) => write_host_status(status, report, output, capacity),
    }
}
