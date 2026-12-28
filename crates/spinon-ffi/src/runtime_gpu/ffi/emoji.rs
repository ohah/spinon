use spinon_layout::TextLayoutEngine;

type Painter = unsafe extern "C" fn(*const u16, usize, f32, u32, u32, u32, *mut u32) -> i32;

/// 모바일 시스템 이모지 함수를 최초 한 번만 설치한다.
///
/// # Safety
/// 함수는 프로세스 종료까지 유효해야 하며 렌더 스레드들에서 동시에 호출할 수 있어야 한다.
/// UTF-16 `units`개를 읽고 `side * side`개의 ARGB를 쓸 수 있다. 호출 뒤 주소를 보관하거나
/// 예외를 경계 밖으로 전달해서는 안 된다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_install_emoji_painter(painter: Option<Painter>) -> i32 {
    let Some(paint) = painter else { return 0 };
    i32::from(TextLayoutEngine::install_emoji_painter(
        move |text, size, side, x, y, pixels| {
            // 두 슬라이스는 이 동기 호출 동안 살아 있고 출력은 side²개의 초기화된 픽셀이다.
            unsafe {
                paint(
                    text.as_ptr(),
                    text.len(),
                    size,
                    side,
                    x,
                    y,
                    pixels.as_mut_ptr(),
                ) == 1
            }
        },
    ))
}
