use super::report::{OperationReport, TaskFailures, append_early_error_context, operation_report};
use super::scheduler::ReadyTask;
use super::trace::send_reply;
use super::transition_events;
use super::ua_cascade::RuntimeUaCascadeHandle;
use super::{
    Command, ERR_CANCELLED, ERR_CLOSED, ERR_JAVASCRIPT, ERR_WORKER, OK, OperationResponse,
    RuntimeControl, SpinonDocumentCollectionStats, SpinonV8Runtime, TaskScheduler,
    current_thread_id, lock,
};
use super::{DispatchTarget, InitialDocument};
use crate::host::{HostDocumentBridge, collect_callback, commit_callback, query_callback};
use crate::v8::{
    spinon_v8_current_thread_id, spinon_v8_runtime_cancel_termination, spinon_v8_runtime_dispatch,
    spinon_v8_runtime_document_collection_stats, spinon_v8_runtime_enable_tasks,
    spinon_v8_runtime_free, spinon_v8_runtime_last_collection_error, spinon_v8_runtime_last_error,
    spinon_v8_runtime_new, spinon_v8_runtime_run_timer, spinon_v8_runtime_timer_delay_us,
    spinon_v8_runtime_was_terminated,
};
use std::ffi::{CStr, c_char, c_void};
use std::ptr;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub(super) struct CallbackState {
    pub(super) callback_count: u64,
    pub(super) created_nodes: u64,
    pub(super) last_node_id: i32,
    pub(super) callback_thread_id: u64,
    pub(super) document: HostDocumentBridge,
    #[cfg(feature = "cli-document-style")]
    pub(super) graph_styles: Option<Box<super::modules::styles::Styles>>,
}

impl CallbackState {
    fn new(root_html: Option<InitialDocument>) -> Result<Self, String> {
        Ok(Self {
            callback_count: 0,
            created_nodes: 0,
            last_node_id: 0,
            callback_thread_id: 0,
            #[cfg(feature = "cli-document-style")]
            graph_styles: None,
            document: match root_html {
                Some(InitialDocument::Dom(parsed)) => {
                    HostDocumentBridge::new_with_parsed_root_html(parsed, false)?
                }
                Some(InitialDocument::Renderer(parsed)) => {
                    HostDocumentBridge::new_with_parsed_root_html(parsed, true)?
                }
                None => HostDocumentBridge::new()?,
            },
        })
    }

    #[cfg(feature = "cli-document-style")]
    fn prepare_styles(&mut self, input: &mut super::modules::Input) -> Result<(), String> {
        if let super::modules::Input::Modules {
            style, deferred, ..
        } = input
        {
            if self.graph_styles.is_some() {
                return Err("이미 지연 스타일을 가진 그래프가 있습니다".into());
            }
            if let Some(css) = style {
                self.document.replace_app_style(css)?;
            }
            self.graph_styles = deferred.take();
        }
        Ok(())
    }

    pub(super) fn reset_operation(&mut self) {
        self.callback_count = 0;
        self.created_nodes = 0;
        self.last_node_id = 0;
        self.callback_thread_id = 0;
    }
}

extern "C" fn on_node(user_data: *mut c_void, node_id: i32, tag: *const c_char) {
    if user_data.is_null() || tag.is_null() {
        return;
    }
    let state = unsafe { &mut *user_data.cast::<CallbackState>() };
    let _tag = unsafe { CStr::from_ptr(tag) }.to_string_lossy();
    state.callback_count = state.callback_count.saturating_add(1);
    state.created_nodes = state.created_nodes.saturating_add(1);
    state.last_node_id = node_id;
    state.callback_thread_id = unsafe { spinon_v8_current_thread_id() };
}

extern "C" fn on_text(user_data: *mut c_void, text: *const c_char) {
    if user_data.is_null() || text.is_null() {
        return;
    }
    let state = unsafe { &mut *user_data.cast::<CallbackState>() };
    let _text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    state.callback_count = state.callback_count.saturating_add(1);
    state.callback_thread_id = unsafe { spinon_v8_current_thread_id() };
}

pub(super) fn v8_error(runtime: *mut SpinonV8Runtime) -> String {
    let error = unsafe { spinon_v8_runtime_last_error(runtime) };
    if error.is_null() {
        return "V8 오류 메시지가 비어 있습니다".to_owned();
    }
    unsafe { CStr::from_ptr(error) }
        .to_string_lossy()
        .replace(['\n', '\r'], " ")
}

fn v8_collection_error(runtime: *mut SpinonV8Runtime) -> String {
    let error = unsafe { spinon_v8_runtime_last_collection_error(runtime) };
    if error.is_null() {
        return "diagnostic_unavailable".to_owned();
    }
    unsafe { CStr::from_ptr(error) }
        .to_string_lossy()
        .replace(['\n', '\r', ' '], "_")
}

fn v8_collection_stats(runtime: *mut SpinonV8Runtime) -> SpinonDocumentCollectionStats {
    let mut stats = SpinonDocumentCollectionStats::default();
    unsafe { spinon_v8_runtime_document_collection_stats(runtime, &mut stats) };
    stats
}

pub(super) fn actor_loop(
    scheduler: Arc<TaskScheduler>,
    control: Arc<Mutex<RuntimeControl>>,
    ua_cascade: RuntimeUaCascadeHandle,
    root_html: Option<InitialDocument>,
    ready: mpsc::Sender<Result<u64, String>>,
) {
    let mut callbacks = match CallbackState::new(root_html) {
        Ok(callbacks) => callbacks,
        Err(error) => {
            let _ = ready.send(Err(format!(
                "초기 HostDocument를 준비하지 못했습니다: {error}"
            )));
            return;
        }
    };
    callbacks.document.layout = Some(ua_cascade.dom_layout_reader());
    let callback_data = ptr::addr_of_mut!(callbacks).cast::<c_void>();
    let document_data = ptr::addr_of_mut!(callbacks.document).cast::<c_void>();
    if let Err(error) =
        ua_cascade.register_document_snapshot(Arc::new(callbacks.document.snapshot()))
    {
        let _ = ready.send(Err(format!(
            "초기 HostDocument snapshot을 등록하지 못했습니다: {error:?}"
        )));
        return;
    }
    let runtime = unsafe {
        spinon_v8_runtime_new(
            on_node,
            on_text,
            commit_callback,
            query_callback,
            collect_callback,
            callback_data,
            document_data,
        )
    };
    if runtime.is_null() {
        let _ = ready.send(Err("V8 Isolate를 만들지 못했습니다".to_owned()));
        return;
    }

    if unsafe { spinon_v8_runtime_enable_tasks(runtime) } != 0 {
        unsafe { spinon_v8_runtime_free(runtime) };
        let _ = ready.send(Err("V8 작업 큐를 설치하지 못했습니다".to_owned()));
        return;
    }

    if unsafe { crate::v8::spinon_v8_runtime_enable_encoding(runtime, &crate::encoding::HOST) } != 0
    {
        unsafe { spinon_v8_runtime_free(runtime) };
        let _ = ready.send(Err("V8 문자 변환 API를 설치하지 못했습니다".to_owned()));
        return;
    }
    if unsafe { crate::v8::spinon_v8_runtime_enable_url(runtime, crate::url_api::convert) } != 0 {
        unsafe { spinon_v8_runtime_free(runtime) };
        let _ = ready.send(Err("V8 URL API를 설치하지 못했습니다".to_owned()));
        return;
    }
    #[cfg(feature = "network-host")]
    let _network = match super::network::Host::install(&scheduler, runtime) {
        Ok(host) => host,
        Err(message) => {
            unsafe { spinon_v8_runtime_free(runtime) };
            let _ = ready.send(Err(message.to_owned()));
            return;
        }
    };
    #[cfg(feature = "settings-host")]
    let _settings = match super::settings::Host::install(&scheduler, runtime) {
        Ok(host) => host,
        Err(message) => {
            unsafe { spinon_v8_runtime_free(runtime) };
            let _ = ready.send(Err(message.to_owned()));
            return;
        }
    };
    if unsafe { crate::v8::spinon_v8_runtime_enable_fetch_objects(runtime) } != 0 {
        unsafe { spinon_v8_runtime_free(runtime) };
        let _ = ready.send(Err("V8 요청과 응답 객체를 설치하지 못했습니다".to_owned()));
        return;
    }
    let accepts_frames = lock(&scheduler.state).frames.is_some();
    if accepts_frames && unsafe { crate::v8::spinon_v8_runtime_enable_frames(runtime) } != 0 {
        unsafe { spinon_v8_runtime_free(runtime) };
        let _ = ready.send(Err("V8 프레임 콜백을 설치하지 못했습니다".to_owned()));
        return;
    }
    if accepts_frames {
        ua_cascade.enable_transition_events();
    }

    let owner_thread_id = current_thread_id();
    {
        let mut state = lock(&control);
        state.runtime = Some(runtime as usize);
    }
    if ready.send(Ok(owner_thread_id)).is_err() {
        let mut state = lock(&control);
        state.runtime = None;
        drop(state);
        unsafe { spinon_v8_runtime_free(runtime) };
        return;
    }

    let mut failures = TaskFailures::default();
    let mut frames = TaskFailures::default();
    #[cfg(feature = "network-host")]
    let mut network_failures = TaskFailures::default();
    #[cfg(feature = "settings-host")]
    let mut settings_failures = TaskFailures::default();
    loop {
        // 평가, 이벤트, 타이머, 프레임과 그 마이크로태스크를 모두 마친 시점에만 조회한다.
        if accepts_frames {
            let requested = unsafe { crate::v8::spinon_v8_runtime_has_frames(runtime) } != 0;
            let observing = unsafe { crate::v8::spinon_v8_runtime_observes_layout(runtime) } != 0;
            scheduler.update_frame_requests(requested, observing);
        }
        let task = match scheduler
            .receive_until(next_deadline(runtime), callbacks.document.tap_deadline())
        {
            Ok(Some(task)) => task,
            Ok(None) => break,
            Err(super::scheduler::TapExpired) => {
                callbacks.document.release_tap();
                let revision = callbacks.document.document_revision();
                if publish_snapshot(&callbacks, &ua_cascade, revision, true)
                    .is_some_and(|(_, _, submitted)| submitted)
                {
                    wake_document(&control);
                }
                continue;
            }
        };
        let queued = match task {
            ReadyTask::Command(queued) => queued,
            task => {
                let Ok(generation) = begin_execution(&control, runtime) else {
                    // 종료 신호와 만료가 경합해도 대기 명령의 거부 응답은 전달한다.
                    scheduler.stop();
                    continue;
                };
                callbacks.reset_operation();
                let revision = callbacks.document.document_revision();
                let (result, errors) = match task {
                    ReadyTask::Frame(pulse) => (
                        transition_events::run_frame(
                            runtime,
                            &callbacks.document,
                            &ua_cascade,
                            pulse.age_us(),
                        ),
                        &mut frames,
                    ),
                    #[cfg(feature = "network-host")]
                    ReadyTask::Network(reply) => (reply.deliver(runtime), &mut network_failures),
                    #[cfg(feature = "settings-host")]
                    ReadyTask::Settings(reply) => (reply.deliver(runtime), &mut settings_failures),
                    ReadyTask::Timer => (
                        unsafe { spinon_v8_runtime_run_timer(runtime) },
                        &mut failures,
                    ),
                    ReadyTask::Command(_) => unreachable!("일반 명령은 앞에서 분리됩니다"),
                };
                let changed = publish_document_change(&callbacks, &ua_cascade, revision)
                    .is_some_and(|(_, _, submitted)| submitted);
                let terminated = unsafe { spinon_v8_runtime_was_terminated(runtime) != 0 };
                let cancelled = finish_execution(&control, runtime, generation);
                if changed {
                    wake_document(&control);
                }
                if result < 0 {
                    let status = if cancelled && terminated {
                        ERR_CANCELLED
                    } else {
                        ERR_JAVASCRIPT
                    };
                    errors.record(status, &v8_error(runtime));
                }
                continue;
            }
        };
        let queue_residence_us = queued.enqueued_at.elapsed().as_micros();
        let submission_lock_wait_us = queued.submission_lock_wait_us;
        let control_lock_wait_us = queued.control_lock_wait_us;
        let scheduler_lock_wait_us = queued.scheduler_lock_wait_us;
        match queued.command {
            Command::Button(button) => {
                button.dispatch(&control, runtime, &mut callbacks, &ua_cascade);
            }
            Command::Eval {
                sequence,
                trace_cookie,
                source,
                caller_thread_id,
                reply,
            } => {
                let generation = match begin_execution(&control, runtime) {
                    Ok(generation) => generation,
                    Err(mut response) => {
                        append_early_error_context(
                            &mut response,
                            sequence,
                            trace_cookie,
                            "eval",
                            caller_thread_id,
                            Some(owner_thread_id),
                        );
                        send_reply(reply, response, trace_cookie);
                        continue;
                    }
                };
                callbacks.reset_operation();
                let document_revision_before = callbacks.document.document_revision();
                #[cfg(feature = "cli-document-style")]
                let mut source = source;
                #[cfg(feature = "cli-document-style")]
                if let Err(report) = callbacks.prepare_styles(&mut source) {
                    finish_execution(&control, runtime, generation);
                    let mut response = OperationResponse {
                        status: super::ERR_ARGUMENT,
                        report,
                    };
                    append_early_error_context(
                        &mut response,
                        sequence,
                        trace_cookie,
                        "eval",
                        caller_thread_id,
                        Some(owner_thread_id),
                    );
                    send_reply(reply, response, trace_cookie);
                    continue;
                }
                let started_at = Instant::now();
                let v8_result = unsafe {
                    source.evaluate(
                        runtime,
                        #[cfg(feature = "cli-document-style")]
                        callbacks.graph_styles.is_some(),
                    )
                };
                let v8_call_us = started_at.elapsed().as_micros();
                if v8_result == 0 {
                    source.publish_resources(&ua_cascade);
                }
                let snapshot_submission =
                    publish_document_change(&callbacks, &ua_cascade, document_revision_before);
                let collection_error = v8_collection_error(runtime);
                let collection_stats = v8_collection_stats(runtime);
                let v8_was_terminated = unsafe { spinon_v8_runtime_was_terminated(runtime) != 0 };
                let error = if v8_result == 0 {
                    String::new()
                } else {
                    v8_error(runtime)
                };
                let cancel_requested = finish_execution(&control, runtime, generation);
                let status = if v8_result == 0 {
                    OK
                } else if cancel_requested && v8_was_terminated {
                    ERR_CANCELLED
                } else {
                    ERR_JAVASCRIPT
                };
                let mut report = operation_report(OperationReport {
                    sequence,
                    trace_cookie,
                    operation: "eval",
                    status,
                    caller_thread_id,
                    owner_thread_id,
                    callback_thread_id: callbacks.callback_thread_id,
                    submission_lock_wait_us,
                    control_lock_wait_us,
                    scheduler_lock_wait_us,
                    queue_residence_us,
                    v8_call_us,
                    cancel_requested,
                    callbacks: &callbacks,
                    collection_error: &collection_error,
                    collection_stats,
                    error: &error,
                });
                failures.append_to("timer", &mut report);
                frames.append_to("frame", &mut report);
                #[cfg(feature = "network-host")]
                network_failures.append_to("network", &mut report);
                #[cfg(feature = "settings-host")]
                settings_failures.append_to("settings", &mut report);
                append_task_diagnostics(runtime, &mut report);
                append_snapshot_submission_report(&mut report, snapshot_submission);
                send_reply(reply, OperationResponse { status, report }, trace_cookie);
            }
            Command::Dispatch {
                sequence,
                trace_cookie,
                target,
                caller_thread_id,
                reply,
            } => {
                enum Event {
                    Click(i32),
                    Activate(Option<i32>, Option<spinon_core::NodeId>),
                    Selection(i32, bool),
                    Focus {
                        id: i32,
                        from: i32,
                        to: i32,
                        selection: Option<bool>,
                    },
                    Change(i32, Vec<u16>, Option<[u32; 2]>, bool),
                    Viewport(f64, f64),
                }
                let event = match target {
                    #[cfg(feature = "cli-document-style")]
                    DispatchTarget::AppStyle(css) => {
                        let before = callbacks.document.document_revision();
                        let replaced = if callbacks.graph_styles.is_some() {
                            Err("지연 스타일이 있는 그래프는 전체 청크를 다시 로드하세요".into())
                        } else {
                            callbacks.document.replace_app_style(&css)
                        };
                        let (status, mut report) = match replaced {
                            Ok(()) => (OK, String::new()),
                            Err(error) => (super::ERR_ARGUMENT, error),
                        };
                        let submitted = publish_document_change(&callbacks, &ua_cascade, before);
                        append_snapshot_submission_report(&mut report, submitted);
                        send_reply(reply, OperationResponse { status, report }, trace_cookie);
                        continue;
                    }
                    DispatchTarget::Viewport(top, height) => Event::Viewport(top, height),
                    DispatchTarget::External(id) => Event::Click(id),
                    DispatchTarget::Selection(key, node, value, positions, context) => {
                        let from = callbacks.document.focused_input();
                        let observed = callbacks
                            .document
                            .observe_selection(key, node, &value, positions, context);
                        let to = callbacks.document.focused_input();
                        let expanded = positions[0] != positions[1];
                        match observed {
                            Some((id, changed)) if from != to => Event::Focus {
                                id,
                                from: from.unwrap_or(0),
                                to: to.unwrap_or(0),
                                selection: changed.then_some(expanded),
                            },
                            Some((id, true)) => Event::Selection(id, expanded),
                            result => {
                                let status = if result.is_some() {
                                    OK
                                } else {
                                    super::ERR_ARGUMENT
                                };
                                send_reply(
                                    reply,
                                    OperationResponse {
                                        status,
                                        report: String::new(),
                                    },
                                    trace_cookie,
                                );
                                continue;
                            }
                        }
                    }
                    DispatchTarget::Text(key, node, value, positions, composing) => {
                        let Some(id) = callbacks.document.presented_text_target(key, node) else {
                            send_reply(
                                reply,
                                OperationResponse {
                                    status: super::ERR_ARGUMENT,
                                    report: "만료되거나 비활성인 입력 대상입니다".into(),
                                },
                                trace_cookie,
                            );
                            continue;
                        };
                        Event::Change(id, value, positions, composing)
                    }
                    DispatchTarget::Presented { key, node, touch } => {
                        match callbacks.document.presented_target(key, node) {
                            Ok(id) if touch || id.is_some() => {
                                Event::Activate(id, touch.then_some(node))
                            }
                            result => {
                                let (status, report) = if result.is_err() {
                                    (
                                        super::TARGET_REJECTED,
                                        "입력 대상과 현재 문서가 일치하지 않습니다",
                                    )
                                } else {
                                    (0, "클릭할 대상이 없습니다")
                                };
                                send_reply(
                                    reply,
                                    OperationResponse {
                                        status,
                                        report: report.to_owned(),
                                    },
                                    trace_cookie,
                                );
                                continue;
                            }
                        }
                    }
                };
                let actor_started_at = Instant::now();
                let generation = match begin_execution(&control, runtime) {
                    Ok(generation) => generation,
                    Err(mut response) => {
                        append_early_error_context(
                            &mut response,
                            sequence,
                            trace_cookie,
                            "dispatch",
                            caller_thread_id,
                            Some(owner_thread_id),
                        );
                        send_reply(reply, response, trace_cookie);
                        continue;
                    }
                };
                callbacks.reset_operation();
                let document_revision_before = callbacks.document.document_revision();
                let started_at = Instant::now();
                let focus_changed = matches!(event, Event::Focus { .. });
                let tap_changed = matches!(event, Event::Activate(_, Some(_)));
                let v8_result = match event {
                    Event::Viewport(top, height) => unsafe {
                        crate::v8::spinon_v8_runtime_dispatch_viewport(runtime, top, height)
                    },
                    // 빈 문자열과 클릭의 null 포인터를 구별한다. V8은 호출 안에서만 문자열을 읽는다.
                    Event::Change(node_id, value, positions, composing) => {
                        callbacks
                            .document
                            .begin_editor_input(node_id, &value, positions, composing);
                        let result = unsafe {
                            crate::v8::spinon_v8_runtime_dispatch_text(
                                runtime,
                                node_id,
                                if value.is_empty() { &0 } else { value.as_ptr() },
                                value.len() as i32,
                            )
                        };
                        callbacks.document.finish_text_selection();
                        result
                    }
                    // 같은 관찰의 이전·현재 포커스와 선택을 한 번의 JS 실행에 전달한다.
                    Event::Focus {
                        id,
                        from,
                        to,
                        selection,
                    } => {
                        callbacks.document.departing_input = (from != 0).then_some(from);
                        // 같은 문서 소유 스레드에서 동기 전파하는 동안만 이전 입력을 노출한다.
                        let result = unsafe {
                            crate::v8::spinon_v8_runtime_editor_focus(
                                runtime,
                                id,
                                from,
                                to,
                                selection.map_or(-1, i32::from),
                            )
                        };
                        callbacks.document.departing_input = None;
                        result
                    }
                    // 직접 처리기를 실행하지 않고 주어진 입력의 선택 이벤트만 예약한다.
                    Event::Selection(node_id, expanded) => unsafe {
                        crate::v8::spinon_v8_runtime_selection(
                            runtime,
                            node_id,
                            i32::from(expanded),
                        )
                    },
                    // 현재 제출 장면에서 소유권과 활성 여부를 확인한 입력만 DOM click을 만든다.
                    Event::Activate(node_id, hit) => {
                        if let Some(node) = hit {
                            callbacks.document.begin_tap(node, started_at);
                        }
                        // 비활성 버튼도 표시되지만 클릭할 대상은 없다.
                        node_id.map_or(0, |id| unsafe {
                            crate::v8::spinon_v8_runtime_activate(runtime, id)
                        })
                    }
                    Event::Click(node_id) => unsafe {
                        spinon_v8_runtime_dispatch(runtime, node_id)
                    },
                };
                let v8_call_us = started_at.elapsed().as_micros();
                let snapshot_submission = publish_snapshot(
                    &callbacks,
                    &ua_cascade,
                    document_revision_before,
                    focus_changed || tap_changed,
                );
                let post_v8_started_at = Instant::now();
                let collection_error = v8_collection_error(runtime);
                let collection_stats = v8_collection_stats(runtime);
                let v8_was_terminated = unsafe { spinon_v8_runtime_was_terminated(runtime) != 0 };
                let error = if v8_result == 0 {
                    String::new()
                } else {
                    v8_error(runtime)
                };
                let cancel_requested = finish_execution(&control, runtime, generation);
                if focus_changed && snapshot_submission.is_some_and(|(_, _, submitted)| submitted) {
                    wake_document(&control);
                }
                let status = if v8_result == 0 {
                    OK
                } else if cancel_requested && v8_was_terminated {
                    ERR_CANCELLED
                } else {
                    ERR_JAVASCRIPT
                };
                let post_v8_us = post_v8_started_at.elapsed().as_micros();
                let report_started_at = Instant::now();
                let report = operation_report(OperationReport {
                    sequence,
                    trace_cookie,
                    operation: "dispatch",
                    status,
                    caller_thread_id,
                    owner_thread_id,
                    callback_thread_id: callbacks.callback_thread_id,
                    submission_lock_wait_us,
                    control_lock_wait_us,
                    scheduler_lock_wait_us,
                    queue_residence_us,
                    v8_call_us,
                    cancel_requested,
                    callbacks: &callbacks,
                    collection_error: &collection_error,
                    collection_stats,
                    error: &error,
                });
                let report_build_us = report_started_at.elapsed().as_micros();
                let report_finalize_started_at = Instant::now();
                let mut report =
                    format!("{report} post_v8_us={post_v8_us} report_build_us={report_build_us}");
                failures.append_to("timer", &mut report);
                frames.append_to("frame", &mut report);
                #[cfg(feature = "network-host")]
                network_failures.append_to("network", &mut report);
                #[cfg(feature = "settings-host")]
                settings_failures.append_to("settings", &mut report);
                append_task_diagnostics(runtime, &mut report);
                if focus_changed || tap_changed {
                    let changed =
                        callbacks.document.document_revision() != document_revision_before;
                    report.push_str(if focus_changed {
                        " editor_focus_changed=true"
                    } else {
                        " touch_activated=true"
                    });
                    append_snapshot_report(&mut report, snapshot_submission, changed);
                } else {
                    append_snapshot_submission_report(&mut report, snapshot_submission);
                }
                let report_finalize_us = report_finalize_started_at.elapsed().as_micros();
                let actor_before_reply_us = actor_started_at.elapsed().as_micros();
                report.push_str(&format!(
                    " report_finalize_us={report_finalize_us} actor_before_reply_us={actor_before_reply_us}"
                ));
                send_reply(reply, OperationResponse { status, report }, trace_cookie);
            }
            #[cfg(any(
                feature = "s05-button-input-fixture-test",
                feature = "c14-1-live-v8-fixture-test",
                feature = "c11-1-grid-column-flow-mixed-cross-axis-fixture-test",
                feature = "c11-1-grid-intrinsic-tracks-fixture-test",
                feature = "c11-4-grid-track-sizing-fixture-test"
            ))]
            Command::SnapshotDocumentForFixture { reply } => {
                let _ = reply.send(Ok(callbacks.document.snapshot()));
            }
        }
    }

    {
        let mut state = lock(&control);
        state.active = false;
        state.runtime = None;
    }
    unsafe { spinon_v8_runtime_free(runtime) };
}

// 두 환경의 단조 시계 원점은 공유하지 않고 남은 시간만 전달한다.
fn next_deadline(runtime: *mut SpinonV8Runtime) -> Option<Instant> {
    let delay = unsafe { spinon_v8_runtime_timer_delay_us(runtime) };
    if delay == i64::MAX {
        return None;
    }
    let now = Instant::now();
    let delta = Duration::from_micros(delay.unsigned_abs());
    Some(if delay < 0 {
        now.checked_sub(delta).unwrap_or(now)
    } else {
        now + delta
    })
}

fn append_task_diagnostics(runtime: *mut SpinonV8Runtime, report: &mut String) {
    // Isolate 소유 스레드에서만 읽고 다음 회수 전에 문자열을 복사한다.
    let value = unsafe { crate::v8::spinon_v8_runtime_take_diagnostics(runtime) };
    if !value.is_null() {
        report.push_str(&unsafe { CStr::from_ptr(value) }.to_string_lossy());
    }
}

pub(super) fn wake_document(control: &Mutex<RuntimeControl>) {
    // 종료나 취소와 경합해도 호스트 함수 호출 중에는 세션 잠금을 잡지 않는다.
    let wake = {
        let state = lock(control);
        state.document_wakeup.clone().filter(|_| !state.closing)
    };
    if let Some(wake) = wake {
        wake();
    }
}

pub(super) fn publish_document_change(
    callbacks: &CallbackState,
    ua_cascade: &RuntimeUaCascadeHandle,
    previous_revision: u64,
) -> Option<(u128, u128, bool)> {
    publish_snapshot(callbacks, ua_cascade, previous_revision, false)
}

fn publish_snapshot(
    callbacks: &CallbackState,
    ua_cascade: &RuntimeUaCascadeHandle,
    previous_revision: u64,
    interaction_changed: bool,
) -> Option<(u128, u128, bool)> {
    if interaction_changed || callbacks.document.document_revision() != previous_revision {
        let clone_started = Instant::now();
        let snapshot = Arc::new(callbacks.document.snapshot());
        let snapshot_clone_us = super::ua_cascade::elapsed_microseconds(clone_started);
        let submit_started = Instant::now();
        let submitted = ua_cascade
            .register_snapshot(snapshot, interaction_changed)
            .is_ok();
        let submit_us = super::ua_cascade::elapsed_microseconds(submit_started);
        Some((snapshot_clone_us, submit_us, submitted))
    } else {
        None
    }
}

fn append_snapshot_submission_report(report: &mut String, submission: Option<(u128, u128, bool)>) {
    append_snapshot_report(report, submission, submission.is_some());
}

fn append_snapshot_report(
    report: &mut String,
    submission: Option<(u128, u128, bool)>,
    changed: bool,
) {
    match submission {
        Some((clone_us, submit_us, submitted)) => report.push_str(&format!(
            " host_document_changed={changed} ua_snapshot_clone_us={clone_us} ua_snapshot_submit_us={submit_us} ua_snapshot_submitted={submitted}"
        )),
        None => report.push_str(" host_document_changed=false"),
    }
}

pub(super) fn begin_execution(
    control: &Mutex<RuntimeControl>,
    runtime: *mut SpinonV8Runtime,
) -> Result<u64, OperationResponse> {
    let mut state = lock(control);
    if state.closing {
        return Err(OperationResponse {
            status: ERR_CLOSED,
            report: "세션 종료 중이라 명령을 실행하지 않았습니다".to_owned(),
        });
    }
    if state.runtime != Some(runtime as usize) || state.active {
        return Err(OperationResponse {
            status: ERR_WORKER,
            report: "실행기 소유권 상태가 올바르지 않습니다".to_owned(),
        });
    }
    state.active = true;
    Ok(state.cancel_generation)
}

pub(super) fn finish_execution(
    control: &Mutex<RuntimeControl>,
    runtime: *mut SpinonV8Runtime,
    generation: u64,
) -> bool {
    let cancelled = {
        let mut state = lock(control);
        let cancelled = state.cancel_generation != generation;
        state.active = false;
        cancelled
    };
    if cancelled {
        // 취소 플래그 정리는 다음 V8 작업을 시작하기 전에 소유 스레드에서 수행합니다.
        unsafe { spinon_v8_runtime_cancel_termination(runtime) };
    }
    cancelled
}
