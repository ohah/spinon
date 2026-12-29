use super::super::{SpinonRuntimeGpuHost, lock, raw_host};
use super::ERR_ARGUMENT;
use spinon_style::CssStandardFont;

#[unsafe(no_mangle)]
/// 다음 환경 갱신부터 사용할 표준 글꼴 이름을 복사한다. null과 길이 0을 함께 주면 초기화한다.
///
/// # Safety
/// host는 해제와 경합하지 않는 유효한 GPU 호스트여야 한다.
/// name이 null이 아니면 호출 중 len 바이트를 읽을 수 있어야 한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_set_standard_font(
    host: *mut SpinonRuntimeGpuHost,
    name: *const u8,
    len: usize,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    let font = if name.is_null() && len == 0 {
        None
    } else {
        if name.is_null() || len == 0 || len > CssStandardFont::MAX_BYTES {
            return ERR_ARGUMENT;
        }
        let bytes = unsafe { std::slice::from_raw_parts(name, len) };
        let Some(value) = std::str::from_utf8(bytes)
            .ok()
            .and_then(CssStandardFont::new)
        else {
            return ERR_ARGUMENT;
        };
        Some(value)
    };
    *lock(&host.standard_font) = font;
    0
}
