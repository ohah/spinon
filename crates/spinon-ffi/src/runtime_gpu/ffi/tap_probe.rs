//! 실제 제출 장면을 소비한 탭의 선택만 복사한다. 좌표로 다시 조회하지 않는다.

use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host, write_host_coded_result};
use std::ffi::c_char;

#[repr(C)]
#[derive(Default)]
pub struct SpinonTapSelection {
    status: i32,
    sequence: u64,
    generation: u64,
    document: u64,
    render: u64,
    node: u64,
}

impl SpinonTapSelection {
    fn record(
        &mut self,
        sequence: u64,
        key: spinon_render::RuntimeRenderKey,
        node: Option<spinon_core::NodeId>,
    ) {
        self.sequence = sequence;
        self.generation = key.generation().get();
        self.document = key.document_revision().get();
        self.render = key.render_tree_revision().get();
        self.node = node.map_or(0, spinon_core::NodeId::get);
    }
}

#[unsafe(no_mangle)]
/// 개발 앱의 일반 탭과 같은 작업에서 소비한 장면과 노드를 반환한다.
///
/// # Safety
/// tap과 동일하게 유효한 호스트의 렌더 큐에서 호출한다. output은 호출이 끝날 때까지
/// output_capacity 바이트를 쓸 수 있어야 한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_tap_with_selection(
    host: *mut SpinonRuntimeGpuHost,
    x: f32,
    y: f32,
    timeout: u64,
    output: *mut c_char,
    output_capacity: usize,
) -> SpinonTapSelection {
    let mut choice = SpinonTapSelection {
        status: ERR_ARGUMENT,
        ..Default::default()
    };
    if let Some(host) = raw_host(host).filter(|_| !output.is_null() && output_capacity > 0) {
        let result = host.tap([x, y], timeout, true, |sequence, key, node| {
            choice.record(sequence, key, node)
        });
        choice.status = write_host_coded_result(result, output, output_capacity);
    }
    choice
}

#[unsafe(no_mangle)]
/// 같은 버튼 재검사에서 허용 시 1, 거절 시 최초 불일치의 음수 코드를 돌려준다.
///
/// # Safety
/// 같은 호스트의 렌더 큐에서만 호출한다. 허용 뒤 판정한 탭을 한 번만 전달한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_check_button(
    host: *mut SpinonRuntimeGpuHost,
    from: u64,
    to: u64,
    x: f32,
    y: f32,
) -> i32 {
    super::controls::check_button(raw_host(host), from, to, [x, y])
        .map_or_else(|why| why as i32, |()| 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_host_does_not_report_a_selection() {
        // 유효하지 않은 호스트는 두 API 모두 탭을 허용하지 않는다.
        unsafe {
            assert_eq!(
                spinon_runtime_gpu_host_check_button(std::ptr::null_mut(), 1, 2, 0., 0.),
                -1
            );
            assert_eq!(
                super::super::controls::spinon_runtime_gpu_host_same_button(
                    std::ptr::null_mut(),
                    1,
                    2,
                    0.,
                    0.
                ),
                0
            );
        }
        let choice = unsafe {
            spinon_runtime_gpu_host_tap_with_selection(
                std::ptr::null_mut(),
                1.,
                2.,
                20,
                std::ptr::null_mut(),
                0,
            )
        };
        assert_eq!(choice.status, ERR_ARGUMENT);
        assert_eq!(
            [
                choice.sequence,
                choice.generation,
                choice.document,
                choice.render,
                choice.node
            ],
            [0; 5]
        );
    }

    #[test]
    fn empty_hit_still_has_the_consumed_scene() {
        let scene = crate::runtime_gpu::tests::page_scene([341., 900.], [true; 2]);
        let key = scene.key();
        let mut choice = SpinonTapSelection::default();
        choice.record(17, key, spinon_core::NodeId::new(3));
        assert_eq!(choice.node, 3);
        choice.record(18, key, None);
        assert_eq!(choice.node, 0);
        assert_eq!(choice.sequence, 18);
        assert_eq!(choice.generation, key.generation().get());
        assert_eq!(choice.document, key.document_revision().get());
        assert_eq!(choice.render, key.render_tree_revision().get());
    }
}
