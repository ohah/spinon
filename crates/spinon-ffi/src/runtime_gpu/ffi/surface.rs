use super::super::surface_frames::SpinonSurfaceFrame;
use super::{
    ERR_ARGUMENT, ERR_OUTPUT, RuntimeGpuHost, SpinonRuntimeGpuHost, raw_host, renderer_result,
    write_host_coded_result,
};
use crate::runtime_gpu::presentation::SpinonScroll;
use std::ffi::{c_char, c_void};
use std::ptr;

#[unsafe(no_mangle)]
/// Android native window에서 WGPU 표면을 생성합니다. 호출과 이후 표면 접근은 같은 render thread여야 합니다.
///
/// # Safety
/// `host`는 live GPU host이고 `native_window`는 renderer가 파괴될 때까지 유효해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_create_android(
    host: *mut SpinonRuntimeGpuHost,
    native_window: *mut c_void,
    width: u32,
    height: u32,
    backend: u32,
    output: *mut c_char,
    output_capacity: usize,
) -> *mut c_void {
    if output.is_null() || output_capacity == 0 {
        return ptr::null_mut();
    }
    let Some(host) = raw_host(host) else {
        crate::write_report(output, output_capacity, "runtime GPU host가 null입니다");
        return ptr::null_mut();
    };
    match unsafe { host.create_android(native_window, width, height, backend) } {
        Ok(report) => {
            if crate::write_report(output, output_capacity, &report) {
                host as *const RuntimeGpuHost as *mut c_void
            } else {
                let _ = host.destroy_renderer();
                ptr::null_mut()
            }
        }
        Err(error) => {
            crate::write_report(output, output_capacity, &error.to_string());
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
/// UIKit view를 읽어 WGPU surface를 준비합니다. UIKit 접근 때문에 반드시 메인 스레드에서 호출합니다.
///
/// # Safety
/// `host`는 live GPU host이고 `view`는 호출 동안 유효한 UIView여야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_prepare_uikit_surface(
    host: *mut SpinonRuntimeGpuHost,
    view: *mut c_void,
    backend: u32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        crate::write_report(output, output_capacity, "runtime GPU host가 null입니다");
        return ERR_ARGUMENT;
    };
    let result = renderer_result(unsafe { host.prepare_uikit_surface(view, backend) });
    let status = write_host_coded_result(result, output, output_capacity);
    if status == ERR_OUTPUT {
        let _ = host.destroy_renderer();
    }
    status
}

#[unsafe(no_mangle)]
/// 메인 스레드에서 준비한 UIKit surface에 GPU 장치와 renderer를 만듭니다.
///
/// # Safety
/// `host`는 살아 있어야 하며 호출은 다른 renderer 생성·resize·draw·destroy와 직렬화해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_create_uikit(
    host: *mut SpinonRuntimeGpuHost,
    width: u32,
    height: u32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    let result = renderer_result(host.create_uikit(width, height));
    let status = write_host_coded_result(result, output, output_capacity);
    if status == ERR_OUTPUT {
        let _ = host.destroy_renderer();
    }
    status
}

#[unsafe(no_mangle)]
/// UIKit용 GPU 장치 초기화 뒤 surface를 구성합니다. CAMetalLayer 속성 변경 때문에 메인 스레드에서 호출합니다.
///
/// # Safety
/// `host`는 살아 있어야 하며 호출은 renderer 생성·resize·draw·destroy와 직렬화해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_configure_uikit_surface(
    host: *mut SpinonRuntimeGpuHost,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    let result = renderer_result(host.configure_uikit_surface());
    write_host_coded_result(result, output, output_capacity)
}

#[unsafe(no_mangle)]
/// Renderer 크기를 변경하고 제출 대기 장면을 무효화합니다.
///
/// # Safety
/// `host` renderer는 살아 있어야 하며 호출은 해당 renderer의 draw·destroy와 직렬화해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_resize(
    host: *mut SpinonRuntimeGpuHost,
    width: u32,
    height: u32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    let result = host
        .resize(width, height)
        .map(|()| "surface resized and prior scene invalidated".to_owned());
    write_host_coded_result(result, output, output_capacity)
}

#[unsafe(no_mangle)]
/// 최신 runtime 장면을 제출합니다. 계산 대기는 하지 않으며 장면이 비어 있으면 배경만 지웁니다.
///
/// # Safety
/// `host` renderer는 살아 있어야 하며 호출은 해당 renderer의 resize·destroy와 직렬화해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_draw(
    host: *mut SpinonRuntimeGpuHost,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    write_host_coded_result(host.draw(None), output, output_capacity)
}

#[unsafe(no_mangle)]
/// 화면의 점(기기의 픽셀)에서 내용을 왼쪽과 위로 옮기려고 할 때 움직일 대상을 찾아 `scroll`에 적습니다. 손가락을
/// 뗄 때까지 이 대상을 `spinon_runtime_gpu_host_scroll_by`로 옮깁니다.
///
/// # Safety
/// `host`는 live GPU host이고 `scroll`은 쓸 수 있는 `SpinonScroll`을 가리켜야 합니다. draw가 장면을 잠그므로
/// draw와 같은 render queue에서 호출합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_scroll_target_at(
    host: *mut SpinonRuntimeGpuHost,
    x_px: f32,
    y_px: f32,
    delta_x_px: i32,
    delta_y_px: i32,
    scroll: *mut SpinonScroll,
) -> i32 {
    let Some(host) = raw_host(host).filter(|_| !scroll.is_null()) else {
        return ERR_ARGUMENT;
    };
    let target = host
        .presentation
        .scroll_target_at([x_px, y_px], [delta_x_px, delta_y_px]);
    unsafe { scroll.write(target.unwrap_or_default()) };
    0
}

#[unsafe(no_mangle)]
/// 화면의 점(기기의 픽셀)에 마우스 포인터가 있을 때의 모양을 `cursor`에 적습니다. 값은 `SpinonCursor`입니다. 장면이
/// 없으면 `SPINON_CURSOR_AUTO`입니다.
///
/// # Safety
/// `host`는 live GPU host이고 `cursor`는 쓸 수 있는 정수를 가리켜야 합니다. draw가 장면을 잠그므로 draw와 같은 render
/// queue에서 호출합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_cursor_at(
    host: *mut SpinonRuntimeGpuHost,
    x_px: f32,
    y_px: f32,
    cursor: *mut u32,
) -> i32 {
    let Some(host) = raw_host(host).filter(|_| !cursor.is_null()) else {
        return ERR_ARGUMENT;
    };
    let found = host.presentation.cursor_at([x_px, y_px]);
    unsafe { cursor.write(found.index()) };
    0
}

#[unsafe(no_mangle)]
/// 문서나 스크롤 상자를 기기의 픽셀만큼 스크롤하고 옮긴 뒤의 자리와 끝을 `scroll`에 적습니다. `target`이 0이면
/// 문서입니다. 다시 배치하지 않으며, 바뀐 자리는 다음 draw에 나타납니다. 이동량이 0이면 현재 자리만 읽습니다. 상자가
/// 문서에서 없어졌으면 문서의 자리를 적습니다.
///
/// # Safety
/// `host`는 live GPU host이고 `scroll`은 쓸 수 있는 `SpinonScroll`을 가리켜야 합니다. draw가 장면을 잠그므로
/// draw와 같은 render queue에서 호출합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_scroll_by(
    host: *mut SpinonRuntimeGpuHost,
    target: u64,
    delta_x_px: i32,
    delta_y_px: i32,
    scroll: *mut SpinonScroll,
) -> i32 {
    let Some(host) = raw_host(host).filter(|_| !scroll.is_null()) else {
        return ERR_ARGUMENT;
    };
    let moved = host
        .presentation
        .scroll_by(target, [delta_x_px, delta_y_px]);
    unsafe { scroll.write(moved.unwrap_or_default()) };
    0
}

#[unsafe(no_mangle)]
/// platform surface generation을 무효화하고 대기 중인 surface 사용을 끝낸 뒤 render queue에서 WGPU renderer를 파괴합니다.
///
/// # Safety
/// `host`는 live GPU host여야 하며 호출은 draw·resize와 같은 render queue에서 직렬화해야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_destroy_renderer(
    host: *mut SpinonRuntimeGpuHost,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return ERR_ARGUMENT;
    }
    if let Some(host) = raw_host(host) {
        return write_host_coded_result(
            host.destroy_renderer()
                .map(|()| "renderer destroyed".to_owned()),
            output,
            output_capacity,
        );
    }
    ERR_ARGUMENT
}

#[unsafe(no_mangle)]
/// background executor 종료 후, render queue를 비운 다음 GPU host를 해제합니다.
///
/// # Safety
/// `host`는 null 또는 `spinon_runtime_gpu_host_new`가 반환한 live 포인터여야 합니다. 다른 host
/// 호출이 실행 중이지 않아야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_free(host: *mut SpinonRuntimeGpuHost) {
    if !host.is_null() {
        #[cfg(feature = "c13-3-gesture-fixture-test")]
        super::fixtures::c13_3::unregister_host(host as usize);
        drop(unsafe { Box::from_raw(host.cast::<RuntimeGpuHost>()) });
    }
}

#[unsafe(no_mangle)]
/// 같은 호스트의 현재 표면과 발행된 장면에 대한 다음 제출을 예약한다.
///
/// # Safety
/// 살아 있는 host의 렌더 큐에서 표면 변경·다른 제출과 직렬화한다.
/// frame은 호출 중 쓰기 가능한 한 개의 구조체여야 한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_reserve_surface_frame(
    host: *mut SpinonRuntimeGpuHost,
    frame: *mut SpinonSurfaceFrame,
) -> i32 {
    unsafe { reserve(host, frame, false) }
}

/// 이미 제출한 장면에서 움직이지 않은 스크롤은 1, 새 예약은 0, 오류는 음수다.
///
/// # Safety
/// 유효한 host의 렌더 큐에서 화면 범위 동기화 뒤 호출한다. frame은 호출 중 쓰기 가능한
/// 구조체 한 개를 가리킨다. 0을 반환한 경우에만 예약 번호를 사용할 수 있다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_reserve_scroll_frame(
    host: *mut SpinonRuntimeGpuHost,
    frame: *mut SpinonSurfaceFrame,
) -> i32 {
    unsafe { reserve(host, frame, true) }
}

unsafe fn reserve(
    host: *mut SpinonRuntimeGpuHost,
    frame: *mut SpinonSurfaceFrame,
    scroll: bool,
) -> i32 {
    let Some(frame) = (unsafe { frame.as_mut() }) else {
        return ERR_ARGUMENT;
    };
    *frame = SpinonSurfaceFrame::default();
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    match host.reserve_surface_frame(scroll) {
        Ok(None) => 1,
        Ok(Some(next)) => {
            *frame = next;
            0
        }
        Err(status) => status,
    }
}

#[unsafe(no_mangle)]
/// 예약한 표면과 장면이 여전히 유효할 때 한 번만 제출한다.
///
/// # Safety
/// 유효한 host에서 렌더 큐 호출과 직렬화하고 output에는 capacity 바이트를 쓸 수 있어야 한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_draw_reserved(
    host: *mut SpinonRuntimeGpuHost,
    frame: SpinonSurfaceFrame,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    if output.is_null() || capacity == 0 || frame.surface_generation == 0 || frame.frame_id == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    write_host_coded_result(host.draw(Some(frame)), output, capacity)
}
