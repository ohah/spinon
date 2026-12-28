use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host};
use std::ffi::c_void;
use std::sync::Arc;

/// 프레임 요청이 남아 있을 때 한 번만 OS 신호를 예약하도록 알립니다.
///
/// # Safety
/// 렌더 큐의 유효한 host를 사용합니다. wake와 context는 host_free 반환까지
/// 유효해야 합니다. V8과 렌더 큐에서 호출하며 재진입하거나 대기하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_watch_frames(
    host: *mut SpinonRuntimeGpuHost,
    wake: Option<unsafe extern "C" fn(*mut c_void, u64)>,
    context: *mut c_void,
) -> i32 {
    let (Some(host), Some(wake)) = (raw_host(host), wake) else {
        return ERR_ARGUMENT;
    };
    if context.is_null() {
        return ERR_ARGUMENT;
    }
    let address = context.expose_provenance();
    host.session
        .register_frame_wakeup(Arc::new(move |epoch| unsafe {
            wake(std::ptr::with_exposed_provenance_mut(address), epoch);
        }))
}

/// 0이면 보류하고 새 양수 세대로 재개합니다.
///
/// # Safety
/// 렌더 큐가 소유한 host를 사용하며 해제와 경합하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_frame_epoch(
    host: *mut SpinonRuntimeGpuHost,
    epoch: u64,
) -> i32 {
    raw_host(host).map_or(ERR_ARGUMENT, |host| host.session.set_frame_epoch(epoch))
}

/// 현재 세대에서 증가하는 OS 시각과 경과 마이크로초를 전달합니다.
///
/// # Safety
/// 렌더 큐가 소유한 host를 사용하며 해제와 경합하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_submit_frame(
    host: *mut SpinonRuntimeGpuHost,
    epoch: u64,
    id: u64,
    age_us: u64,
) -> i32 {
    raw_host(host).map_or(ERR_ARGUMENT, |host| {
        host.session.try_submit_frame(epoch, id, age_us)
    })
}
