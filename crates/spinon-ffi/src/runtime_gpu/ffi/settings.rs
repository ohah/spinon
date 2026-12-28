use super::{RuntimeGpuHost, SpinonRuntimeGpuHost, new_html_host};
use std::{
    ffi::{CStr, c_char},
    path::Path,
    ptr,
};

#[unsafe(no_mangle)]
/// 호스트가 지정한 설정 디렉터리와 앱 ID로 문서 세션을 생성합니다.
///
/// # Safety
/// source와 output은 지정한 길이까지 각각 읽기와 쓰기가 가능해야 합니다.
/// directory와 id, null이 아닌 origin은 호출 동안 유효한 NUL 종료 UTF-8 문자열이어야 합니다.
/// 앱이 소유한 디렉터리를 전달하고 반환한 호스트는 host_free로 한 번 해제합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_new_settings_app(
    source: *const u8,
    source_length: usize,
    directory: *const c_char,
    id: *const c_char,
    origin: *const c_char,
    output: *mut c_char,
    output_capacity: usize,
) -> *mut SpinonRuntimeGpuHost {
    if directory.is_null() || id.is_null() {
        return ptr::null_mut();
    }
    let Ok(path) = unsafe { CStr::from_ptr(directory) }.to_str() else {
        return ptr::null_mut();
    };
    let Ok(id) = unsafe { CStr::from_ptr(id) }.to_str() else {
        return ptr::null_mut();
    };
    let origin = if origin.is_null() {
        None
    } else {
        let Ok(value) = unsafe { CStr::from_ptr(origin) }.to_str() else {
            return ptr::null_mut();
        };
        if value.len() > 2048 {
            return ptr::null_mut();
        }
        Some(value)
    };
    unsafe {
        new_html_host(source, source_length, output, output_capacity, |html| {
            let (session, report) = spinon_runtime::RuntimeSession::new_settings_app(
                html,
                Path::new(path),
                id,
                origin,
            )?;
            let mut host = RuntimeGpuHost::from_session(session);
            host.root_html_default_render = true;
            Ok((host, report))
        })
    }
}
