use super::spinon_runtime_gpu_host_new_with_root_html;
use std::ffi::CStr;

fn rejected_root_html(source: *const u8, source_length: usize) -> String {
    let mut output = [0_i8; 512];
    let host = unsafe {
        spinon_runtime_gpu_host_new_with_root_html(
            source,
            source_length,
            output.as_mut_ptr(),
            output.len(),
        )
    };
    assert!(host.is_null());
    unsafe { CStr::from_ptr(output.as_ptr()) }
        .to_str()
        .expect("FFI error report should be UTF-8")
        .to_owned()
}

#[test]
fn root_html_constructor_rejects_null_and_empty_sources() {
    assert!(rejected_root_html(std::ptr::null(), 1).contains("비어 있거나 null"));

    let empty = [];
    assert!(rejected_root_html(empty.as_ptr(), 0).contains("비어 있거나 null"));
}

#[test]
fn root_html_constructor_rejects_oversize_and_malformed_utf8_sources() {
    let oversized = vec![b' '; spinon_runtime::ROOT_HTML_SOURCE_MAX_BYTES + 1];
    assert!(rejected_root_html(oversized.as_ptr(), oversized.len(),).contains("바이트까지 허용"));

    let malformed = [0xff];
    assert!(rejected_root_html(malformed.as_ptr(), malformed.len()).contains("UTF-8이 잘못"));
}

#[test]
fn document_wakeup_rejects_missing_host() {
    use super::document_wakeup::*;
    use std::ptr::null_mut;

    unsafe {
        assert_eq!(
            spinon_runtime_gpu_host_watch_document(null_mut(), None, null_mut()),
            super::ERR_ARGUMENT
        );
        assert_eq!(
            spinon_runtime_gpu_host_pause_timers(null_mut(), 1),
            super::ERR_ARGUMENT
        );
        assert_eq!(
            spinon_runtime_gpu_host_refresh_document(null_mut(), 10, null_mut(), 0),
            super::ERR_ARGUMENT
        );
    }
}

#[test]
fn rejected_scroll_reservation_does_not_leave_an_old_frame() {
    use super::surface::spinon_runtime_gpu_host_reserve_scroll_frame as reserve;
    use crate::runtime_gpu::surface_frames::SpinonSurfaceFrame;
    use std::ptr::null_mut;
    let mut frame = SpinonSurfaceFrame {
        surface_generation: 8,
        frame_id: 33,
    };
    assert_eq!(
        unsafe { reserve(null_mut(), null_mut()) },
        super::ERR_ARGUMENT
    );
    assert_eq!(
        unsafe { reserve(null_mut(), &mut frame) },
        super::ERR_ARGUMENT
    );
    assert_eq!(frame, SpinonSurfaceFrame::default());
}
