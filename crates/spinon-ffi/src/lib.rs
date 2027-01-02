use spinon_style::{UA_STYLESHEET, UA_STYLESHEET_PROFILE_ID};
#[cfg(feature = "r10-experiment")]
use std::ffi::CString;
use std::ffi::{CStr, c_char};

/// 앱 바이너리에 내장된 기본 스타일 프로필 식별자를 반환합니다.
///
/// 반환 포인터는 읽기 전용이며 프로세스가 끝날 때까지 유효합니다.
#[unsafe(no_mangle)]
pub extern "C" fn spinon_embedded_ua_stylesheet_profile_id() -> *const c_char {
    UA_STYLESHEET_PROFILE_ID.as_ptr()
}

/// 앱 바이너리에 내장된 기본 스타일 UTF-8 데이터의 시작 주소를 반환합니다.
///
/// 반환 포인터는 읽기 전용이며 프로세스가 끝날 때까지 유효합니다. 데이터 끝에는
/// NUL 바이트가 없으며 길이는 `spinon_embedded_ua_stylesheet_len()`으로 얻습니다.
#[unsafe(no_mangle)]
pub extern "C" fn spinon_embedded_ua_stylesheet_data() -> *const u8 {
    UA_STYLESHEET.as_ptr()
}

/// 앱 바이너리에 내장된 기본 스타일 UTF-8 데이터의 바이트 수를 반환합니다.
#[unsafe(no_mangle)]
pub extern "C" fn spinon_embedded_ua_stylesheet_len() -> usize {
    UA_STYLESHEET.len()
}

#[cfg(feature = "c04-runtime-gpu")]
mod runtime_gpu;
pub(crate) mod runtime_layout;
mod runtime_session;
mod runtime_ua_cascade;

#[cfg(any(
    feature = "c04-12-root-html-fixture-test",
    feature = "c14-1-app-fixture-test",
    feature = "c14-2-app-fixture-test",
    feature = "c14-3-app-fixture-test",
    feature = "s05-counter-app-fixture-test"
))]
mod fixtures;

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

fn write_report(output: *mut c_char, output_capacity: usize, report: &str) -> bool {
    if output.is_null() || output_capacity == 0 {
        return false;
    }
    let output = unsafe { std::slice::from_raw_parts_mut(output.cast::<u8>(), output_capacity) };
    copy_report(report, output)
}

/// V8를 만들고 예제 JavaScript를 평가한 뒤 네이티브 콜백과 역방향 JS 이벤트를 실행합니다.
///
/// 앱 빌드 연결을 검증하는 내부 smoke 경로이며 제품 공개 API가 아닙니다.
///
/// # Safety
///
/// `source`는 NUL 종료된 읽기 가능한 C 문자열을 가리켜야 합니다. `output`은
/// `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_app_run(
    source: *const c_char,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if source.is_null() || output.is_null() || output_capacity == 0 {
        return -1;
    }
    let source = unsafe { CStr::from_ptr(source) }.to_string_lossy();
    let (status, report) = match spinon_runtime::run_bootstrap_smoke(&source) {
        Ok(report) => (0, report),
        Err(spinon_runtime::BootstrapSmokeError::RuntimeUnavailable) => {
            (-2, "V8 Isolate를 만들지 못했습니다".to_owned())
        }
        Err(spinon_runtime::BootstrapSmokeError::JavaScript(error)) => {
            (-4, format!("V8 error: {error}"))
        }
    };
    if !write_report(output, output_capacity, &report) {
        return -3;
    }
    status
}

/// 실제 V8 세션에서 우선순위 선택과 동일 등급 FIFO를 확인하는 내부 진단 함수입니다.
///
/// # Safety
///
/// `output`은 `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_priority_probe(
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return -1;
    }
    let (status, report) = match spinon_runtime::run_priority_probe() {
        Ok(report) => (0, report),
        Err(error) => (-7, error),
    };
    if !write_report(output, output_capacity, &report) {
        return -3;
    }
    status
}

/// 실제 V8 세션에서 높은 우선순위 작업 유입 중 낮은 등급 대기 작업의 선택 순서를 확인합니다.
///
/// # Safety
///
/// `output`은 `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[unsafe(no_mangle)]
#[cfg(any(target_os = "android", target_os = "ios"))]
pub unsafe extern "C" fn spinon_runtime_priority_fairness_probe(
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return -1;
    }
    let (status, report) = match spinon_runtime::run_priority_fairness_probe() {
        Ok(report) => (0, report),
        Err(error) => (-7, error),
    };
    if !write_report(output, output_capacity, &report) {
        return -3;
    }
    status
}

/// 실제 V8 세션의 종료·대기 작업·종료 후 접수 경계를 확인하는 내부 진단 함수입니다.
///
/// # Safety
///
/// `output`은 `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_shutdown_probe(
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return -1;
    }
    let (status, report) = match spinon_runtime::run_shutdown_probe() {
        Ok(report) => (0, report),
        Err(error) => (-7, error),
    };
    if !write_report(output, output_capacity, &report) {
        return -3;
    }
    status
}

/// 명시적으로 실행된 개발용 Taffy 실험의 결과를 호출자 버퍼에 씁니다.
///
/// # Safety
///
/// `output`은 `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[cfg(feature = "r10-experiment")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_taffy_r10_run(
    width: f32,
    height: f32,
    scale: f32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return -1;
    }

    let report = match spinon_style_layout_spike::r10::run_report(width, height, scale) {
        Ok(report) => report,
        Err(error) => {
            let report = CString::new(error).expect("오류 메시지에 NUL 바이트가 없습니다");
            let output_slice =
                unsafe { std::slice::from_raw_parts_mut(output.cast::<u8>(), output_capacity) };
            if !copy_report(
                report.to_str().unwrap_or("R10 오류 인코딩 실패"),
                output_slice,
            ) {
                return -3;
            }
            return -2;
        }
    };

    let output_slice =
        unsafe { std::slice::from_raw_parts_mut(output.cast::<u8>(), output_capacity) };
    if copy_report(&report, output_slice) {
        0
    } else {
        -3
    }
}

/// 일반 빌드에서는 Taffy 실험 코드를 연결하지 않고, 명시 실행 요청에 비활성 이유를 돌려줍니다.
///
/// # Safety
///
/// `output`은 `output_capacity` 바이트만큼 쓸 수 있는 메모리를 가리켜야 합니다.
#[cfg(not(feature = "r10-experiment"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_taffy_r10_run(
    _width: f32,
    _height: f32,
    _scale: f32,
    output: *mut c_char,
    output_capacity: usize,
) -> i32 {
    if output.is_null() || output_capacity == 0 {
        return -1;
    }
    let output_slice =
        unsafe { std::slice::from_raw_parts_mut(output.cast::<u8>(), output_capacity) };
    if copy_report(
        "R10 실험이 꺼져 있습니다. SPINON_ENABLE_R10_EXPERIMENT=1로 다시 빌드하세요.",
        output_slice,
    ) {
        -4
    } else {
        -3
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CStr;
    use std::ptr;

    #[repr(C)]
    struct TestV8Runtime {
        _private: [u8; 0],
    }

    // FFI 테스트 바이너리의 네이티브 V8 참조를 해소하는 링크 스텁입니다.
    // 이 스텁은 V8 동작을 검증하지 않으며, 해당 검증은 런타임 테스트에서 따로 합니다.
    type NodeCallback = extern "C" fn(*mut std::ffi::c_void, i32, *const std::ffi::c_char);
    type TextCallback = extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char);
    #[repr(C)]
    struct TestDocumentOperation {
        _private: [u8; 0],
    }
    #[repr(C)]
    struct TestDocumentReceipt {
        _private: [u8; 0],
    }
    #[repr(C)]
    struct TestDocumentQuery {
        _private: [u8; 0],
    }
    #[repr(C)]
    struct TestDocumentQueryResult {
        _private: [u8; 0],
    }
    #[repr(C)]
    #[derive(Default)]
    struct TestDocumentCollectionStats {
        scan_count: u64,
        deferred_count: u64,
        scanned_handle_count: u64,
        live_handle_count: u64,
        empty_handle_count: u64,
        last_scan_start_ns: u64,
        last_scan_duration_us: u64,
        wrapper_root_buffer_bytes: u64,
        reclaimed_node_buffer_bytes: u64,
        runtime_poisoned: u32,
    }
    type DocumentCommitCallback = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        i32,
        *const TestDocumentOperation,
        usize,
        *mut TestDocumentReceipt,
        *mut std::ffi::c_char,
        usize,
    ) -> i32;
    type DocumentQueryCallback = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const TestDocumentQuery,
        *mut TestDocumentQueryResult,
        *mut std::ffi::c_char,
        usize,
    ) -> i32;
    type DocumentCollectCallback = unsafe extern "C" fn(
        *mut std::ffi::c_void,
        *const i32,
        usize,
        *mut i32,
        usize,
        *mut usize,
        *mut std::ffi::c_char,
        usize,
    ) -> i32;

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_new(
        _node_callback: NodeCallback,
        _text_callback: TextCallback,
        _document_commit_callback: DocumentCommitCallback,
        _document_query_callback: DocumentQueryCallback,
        _document_collect_callback: DocumentCollectCallback,
        _user_data: *mut std::ffi::c_void,
        _document_user_data: *mut std::ffi::c_void,
    ) -> *mut TestV8Runtime {
        std::ptr::null_mut()
    }

    type TestWrite = unsafe extern "C" fn(*mut std::ffi::c_void, *const u8, usize) -> i32;
    type TestUrl = unsafe extern "C" fn(*const u8, usize, TestWrite, *mut std::ffi::c_void) -> i32;

    #[cfg(feature = "settings-host")]
    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_settings_host(
        _: *mut TestV8Runtime,
        _: *mut std::ffi::c_void,
        _: unsafe extern "C" fn(*mut std::ffi::c_void, u32, *const u8, usize) -> i32,
    ) -> i32 {
        -1
    }

    #[cfg(feature = "settings-host")]
    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_settings_reply(
        _: *mut TestV8Runtime,
        _: u32,
        _: *const u8,
        _: usize,
    ) -> i32 {
        -1
    }

    #[cfg(feature = "network-host")]
    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_png_validator(
        _: *mut TestV8Runtime,
        _: unsafe extern "C" fn(*const u8, usize) -> i32,
    ) -> i32 {
        -1
    }

    #[cfg(feature = "network-host")]
    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_network_host(
        _: *mut TestV8Runtime,
        _: *mut std::ffi::c_void,
        _: unsafe extern "C" fn(
            *mut std::ffi::c_void,
            u32,
            *const u8,
            usize,
            *const u8,
            usize,
        ) -> i32,
        _: unsafe extern "C" fn(*mut std::ffi::c_void, u32),
    ) -> i32 {
        -1
    }

    #[cfg(feature = "network-host")]
    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_network_reply(
        _: *mut TestV8Runtime,
        _: u32,
        _: *const u8,
        _: usize,
        _: *const u8,
        _: usize,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_enable_fetch_objects(_: *mut TestV8Runtime) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_enable_url(_: *mut TestV8Runtime, _: TestUrl) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_enable_encoding(
        _: *mut TestV8Runtime,
        _: *const std::ffi::c_void,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_enable_frames(_runtime: *mut TestV8Runtime) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_has_frames(_runtime: *mut TestV8Runtime) -> i32 {
        0
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_observes_layout(_runtime: *mut TestV8Runtime) -> i32 {
        0
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_run_frame(
        _runtime: *mut TestV8Runtime,
        _age_us: u64,
        _transitions: *const std::ffi::c_void,
        _transition_count: usize,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_enable_tasks(_runtime: *mut TestV8Runtime) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_take_diagnostics(
        _runtime: *mut TestV8Runtime,
    ) -> *const std::ffi::c_char {
        std::ptr::null()
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_timer_delay_us(_runtime: *mut TestV8Runtime) -> i64 {
        i64::MAX
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_run_timer(_runtime: *mut TestV8Runtime) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_eval_styled_graph(
        _runtime: *mut TestV8Runtime,
        _graph: *const std::ffi::c_void,
        _activate: unsafe extern "C" fn(*mut std::ffi::c_void, usize) -> i32,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_eval_graph(
        _runtime: *mut TestV8Runtime,
        _graph: *const std::ffi::c_void,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_eval(
        _runtime: *mut TestV8Runtime,
        _source: *const std::ffi::c_char,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_dispatch_viewport(
        _runtime: *mut TestV8Runtime,
        _top: f64,
        _height: f64,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_dispatch_text(
        _runtime: *mut TestV8Runtime,
        _node_id: i32,
        _text: *const u16,
        _length: i32,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_editor_focus(
        _runtime: *mut TestV8Runtime,
        _node_id: i32,
        _from: i32,
        _to: i32,
        _selection: i32,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_selection(
        _runtime: *mut TestV8Runtime,
        _node_id: i32,
        _expanded: i32,
    ) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_activate(_runtime: *mut TestV8Runtime, _node_id: i32) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_dispatch(_runtime: *mut TestV8Runtime, _node_id: i32) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_last_error(
        _runtime: *mut TestV8Runtime,
    ) -> *const std::ffi::c_char {
        c"테스트용 V8 오류".as_ptr()
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_last_collection_error(
        _runtime: *mut TestV8Runtime,
    ) -> *const std::ffi::c_char {
        c"".as_ptr()
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_document_collection_stats(
        _runtime: *mut TestV8Runtime,
        stats: *mut TestDocumentCollectionStats,
    ) {
        if !stats.is_null() {
            unsafe { *stats = TestDocumentCollectionStats::default() };
        }
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_was_terminated(_runtime: *mut TestV8Runtime) -> i32 {
        0
    }

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_free(_runtime: *mut TestV8Runtime) {}

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_terminate(_runtime: *mut TestV8Runtime) {}

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_runtime_cancel_termination(_runtime: *mut TestV8Runtime) {}

    #[unsafe(no_mangle)]
    extern "C" fn spinon_v8_current_thread_id() -> u64 {
        1
    }

    #[test]
    fn embedded_ua_stylesheet_ffi_returns_stable_read_only_bytes() {
        let profile_id_pointer = super::spinon_embedded_ua_stylesheet_profile_id();
        assert_eq!(
            profile_id_pointer,
            super::spinon_embedded_ua_stylesheet_profile_id()
        );
        let profile_id = unsafe { CStr::from_ptr(profile_id_pointer) };
        assert_eq!(profile_id.to_bytes(), b"spinon-html-ua/0.1.0-draft");

        let data = super::spinon_embedded_ua_stylesheet_data();
        assert_eq!(data, super::spinon_embedded_ua_stylesheet_data());
        let length = super::spinon_embedded_ua_stylesheet_len();
        assert_eq!(length, super::spinon_embedded_ua_stylesheet_len());
        assert!(!data.is_null());
        assert!(length > 0);
        let bytes = unsafe { std::slice::from_raw_parts(data, length) };
        assert_eq!(bytes, super::UA_STYLESHEET.as_bytes());
        assert!(!bytes.contains(&0));
        assert!(std::str::from_utf8(bytes).is_ok());
    }

    #[cfg(feature = "r10-experiment")]
    #[test]
    fn taffy_experiment_writes_a_machine_readable_success_report() {
        let mut output = [0_i8; 2048];
        let result = unsafe {
            super::spinon_taffy_r10_run(402.0, 874.0, 3.0, output.as_mut_ptr(), output.len())
        };
        assert_eq!(result, 0);
        let report = unsafe { CStr::from_ptr(output.as_ptr()) }.to_string_lossy();
        assert!(report.contains("rtl=PASS"));
        assert!(report.contains("text-metrics=synthetic"));
    }

    #[cfg(not(feature = "r10-experiment"))]
    #[test]
    fn taffy_experiment_is_excluded_from_default_builds() {
        let mut output = [0_i8; 128];
        let result = unsafe {
            super::spinon_taffy_r10_run(402.0, 874.0, 3.0, output.as_mut_ptr(), output.len())
        };
        assert_eq!(result, -4);
        let report = unsafe { CStr::from_ptr(output.as_ptr()) }.to_string_lossy();
        assert!(report.contains("SPINON_ENABLE_R10_EXPERIMENT=1"));
    }

    #[test]
    fn shutdown_probe_rejects_each_invalid_output_shape_before_starting_a_runtime() {
        assert_eq!(
            unsafe { super::spinon_runtime_shutdown_probe(ptr::null_mut(), 1) },
            -1
        );
        let mut output = [0_i8; 1];
        assert_eq!(
            unsafe { super::spinon_runtime_shutdown_probe(output.as_mut_ptr(), 0) },
            -1
        );
        assert_eq!(
            unsafe { super::spinon_runtime_shutdown_probe(ptr::null_mut(), 0) },
            -1
        );
    }
}
