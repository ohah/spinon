use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host, write_host_coded_result};
use crate::runtime_gpu::{ERR_STALE, RuntimeGpuHost, WaitAndPublishOptions, lock};
use std::ffi::c_char;

impl RuntimeGpuHost {
    fn replace_style(&self, css: &str, timeout: u64) -> Result<String, (i32, String)> {
        let _operation = lock(&self.operation);
        let result = self.session.replace_app_style(css.to_owned());
        if result.status != 0 {
            return Err((result.status, result.report));
        }
        let sequence = self.presentation.invalidate().map_err(|e| (ERR_STALE, e))?;
        self.wait_and_publish(sequence, timeout, WaitAndPublishOptions::default())
    }
}

#[unsafe(no_mangle)]
/// 개발용 문서의 style 요소를 교체하고 같은 세션에서 다음 장면을 준비합니다.
///
/// # Safety
/// host와 버퍼는 호출 동안 유효해야 합니다. 렌더 큐에서만 사용하고 css는 length 바이트를
/// 읽을 수 있어야 하며 output은 capacity 바이트를 쓸 수 있어야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_replace_style(
    host: *mut SpinonRuntimeGpuHost,
    css: *const u8,
    length: usize,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    if css.is_null() || length > 1_048_576 || timeout == 0 || output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Ok(style) = std::str::from_utf8(unsafe { std::slice::from_raw_parts(css, length) }) else {
        return ERR_ARGUMENT;
    };
    write_host_coded_result(host.replace_style(style, timeout), output, capacity)
}
