use spinon_core::{EnvironmentRevision, HostDocumentSnapshot, StyleRevision};
use spinon_image::{GraphPngSources, InlinePngCache};
use spinon_style::{
    CascadeDiagnostic, ComputedStyleSnapshot, CssMediaEnvironment, CssViewport, TransitionEvent,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const CSS_CASCADE_WORKER_STACK_SIZE_BYTES: usize = 8 * 1024 * 1024;

mod author_stylesheets;
pub(crate) use author_stylesheets::style_type_is_css;
#[cfg(test)]
mod author_stylesheets_edge_tests;
#[cfg(test)]
mod author_stylesheets_tests;
#[cfg(test)]
mod block_formatting_flow_root_tests;
#[cfg(test)]
mod block_formatting_test_support;
#[cfg(test)]
mod block_formatting_tests;
#[cfg(test)]
mod block_paint_tests;
mod cache;
#[cfg(test)]
mod cache_benchmark;
#[cfg(test)]
mod cache_tests;
mod calculation;
mod dom_layout;
pub(crate) use dom_layout::DomLayoutReader;
mod environment;
#[cfg(test)]
mod incremental_benchmark;
mod invalidation;
#[cfg(test)]
mod invalidation_runtime_tests;
#[cfg(test)]
mod invalidation_test_support;
#[cfg(test)]
mod invalidation_tests;
#[cfg(test)]
mod partial_layout_tests;
#[cfg(test)]
mod registered_properties_tests;
mod runtime_layout;
mod text_engine;
mod transitions;
pub(super) use transitions::{TransitionFrame, TransitionWork};
#[cfg(feature = "c12-4-worker-stack-residency-test")]
mod worker_stack_probe;
use cache::RuntimeCalculationCacheEntry;
#[cfg(test)]
use cache::RuntimeCalculationCacheKey;
use cache::RuntimeStyleCacheEntry;
#[cfg(feature = "c11-3-3-grid-implicit-named-lines-fixture-test")]
use calculation::compute_request_for_block_flex_grid_template_implicit_named_lines;
#[cfg(feature = "c13-3-gesture-fixture-test")]
use calculation::compute_request_for_block_flex_scroll_gesture;
#[cfg(feature = "c19-2-box-paint-opacity-fixture-test")]
use calculation::compute_request_for_c19_box_paint_opacity;
#[cfg(feature = "c04-12-root-html-block-paint-fixture-test")]
use calculation::compute_request_for_root_html_block_paint;
use calculation::compute_request_for_root_html_default_render;
#[cfg(feature = "c04-12-root-html-text-paint-fixture-test")]
use calculation::compute_request_for_root_html_text_paint;
use calculation::{
    RuntimeCalculation, compute_request, compute_request_for_block_flex_grid,
    compute_request_for_block_flex_grid_auto_placement,
    compute_request_for_block_flex_grid_dense_auto_placement,
    compute_request_for_block_flex_grid_placement, compute_request_for_block_flex_grid_template,
    compute_request_for_block_flex_grid_track_sizing, compute_request_for_block_flex_overflow_clip,
    compute_request_for_block_flex_stacking, compute_request_for_block_formatting,
    compute_request_for_block_image, compute_request_for_block_paint,
    compute_request_for_block_positioning, compute_request_for_registered_properties_gpu,
    compute_request_for_root_html, compute_request_for_runtime_gpu,
};
use environment::RuntimeCssEnvironment;
use runtime_layout::layout_failure;
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use runtime_layout::{
    RuntimeC11_4AutoMinmaxSpanOverflowObservation, RuntimeC11_4FitContentAutoNeighborObservation,
    RuntimeC11_4FitContentLimitBoundariesObservation, RuntimeC11_4FitContentZoomedGridObservation,
    RuntimeC11_4OverflowMinimumSource, RuntimeC11_4SingleTrackOverflowAutoMinimumObservation,
    RuntimeGridTrackSizingDiagnostics,
};
pub use runtime_layout::{
    RuntimeLayoutCompleted, RuntimeLayoutFailure, RuntimeLayoutFrame, RuntimeLayoutSnapshot,
    RuntimeLayoutState,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeUaCascadeState {
    NotConfigured,
    Pending,
    Ready,
    Empty,
    Failed,
}

impl RuntimeUaCascadeState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Empty => "empty",
            Self::Failed => "failed",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeUaCascadeError {
    InvalidEnvironment,
    Closed,
    WorkerUnavailable,
    RevisionExhausted,
}

pub(super) fn elapsed_microseconds(started_at: Instant) -> u128 {
    duration_microseconds(started_at.elapsed())
}

fn duration_microseconds(duration: Duration) -> u128 {
    duration.as_nanos().div_ceil(1_000)
}

impl RuntimeUaCascadeError {
    pub const fn status_code(self) -> i32 {
        match self {
            Self::InvalidEnvironment => -1,
            Self::RevisionExhausted => -1,
            Self::Closed => -6,
            Self::WorkerUnavailable => -7,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeUaCascadeKey {
    pub generation: u64,
    pub document_revision: u64,
    pub render_tree_revision: u64,
    pub style_revision: StyleRevision,
    pub environment_revision: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeUaCascadeRoot {
    pub root_node_id: u64,
    pub body_node_id: Option<u64>,
    pub styles: ComputedStyleSnapshot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeUaCascadeCompleted {
    pub key: RuntimeUaCascadeKey,
    pub roots: Arc<[RuntimeUaCascadeRoot]>,
    pub computation_duration_us: u128,
    pub cache_hit: bool,
    pub cascade_recomputed_style_elements: u64,
    pub cascade_reused_style_elements: u64,
    pub cascade_context_style_elements: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RuntimeUaCascadeSnapshot {
    pub state: RuntimeUaCascadeState,
    pub requested: Option<RuntimeUaCascadeKey>,
    pub completed: Option<Arc<RuntimeUaCascadeCompleted>>,
    pub error: Option<String>,
}

struct WorkRequest {
    key: RuntimeUaCascadeKey,
    snapshot: Arc<HostDocumentSnapshot>,
    viewport: CssViewport,
    previous_snapshot: Option<Arc<HostDocumentSnapshot>>,
    force_full: bool,
    invalidation: Option<invalidation::RuntimeStyleInvalidation>,
    previous_styles: Option<Arc<[RuntimeUaCascadeRoot]>>,
}

type CascadeComputer = dyn Fn(&WorkRequest) -> Result<RuntimeCalculation, String> + Send + Sync;

struct State {
    closing: bool,
    worker_available: bool,
    environment: Option<RuntimeCssEnvironment>,
    document: Option<Arc<HostDocumentSnapshot>>,
    style_revision: StyleRevision,
    requested: Option<RuntimeUaCascadeKey>,
    pending: Option<WorkRequest>,
    status: RuntimeUaCascadeState,
    completed: Option<Arc<RuntimeUaCascadeCompleted>>,
    error: Option<String>,
    layout_status: RuntimeLayoutState,
    layout_completed: Option<Arc<RuntimeLayoutCompleted>>,
    layout_diagnostics: Vec<CascadeDiagnostic>,
    layout_error: Option<RuntimeLayoutFailure>,
    /// 대기 중인 요청이 전환의 프레임이면 그 시각입니다.
    sample_time: Option<f64>,
    /// 게시한 장면에서 전환의 값이 다음에 바뀌는 시각입니다.
    next_change: Option<f64>,
    /// 문서와 환경이 마지막으로 바뀐 요청의 스타일 번호입니다. 그 뒤의 번호는 전환의 시각만 다릅니다.
    first_sample: StyleRevision,
    earlier: Option<transitions::EarlierSample>,
    /// 작업 스레드가 잠금을 놓고 다음 요청을 기다리는 중입니다.
    #[cfg(test)]
    is_worker_waiting: bool,
}

impl State {
    fn new() -> Self {
        Self {
            closing: false,
            worker_available: true,
            environment: None,
            document: None,
            style_revision: StyleRevision::INITIAL,
            requested: None,
            pending: None,
            status: RuntimeUaCascadeState::NotConfigured,
            completed: None,
            error: None,
            layout_status: RuntimeLayoutState::NotConfigured,
            layout_completed: None,
            layout_diagnostics: Vec::new(),
            layout_error: None,
            sample_time: None,
            next_change: None,
            first_sample: StyleRevision::INITIAL,
            earlier: None,
            #[cfg(test)]
            is_worker_waiting: false,
        }
    }
}

#[derive(Default)]
struct RenderResources {
    text: text_engine::RuntimeTextEngine,
    transitions: transitions::TransitionHistory,
    partial_layout: spinon_layout::PartialLayout,
    images: InlinePngCache,
    font: Arc<std::sync::OnceLock<(String, Vec<u8>)>>,
}

struct Shared {
    clock: transitions::Clock,
    graph_font: Arc<std::sync::OnceLock<(String, Vec<u8>)>>,
    graph_png: Arc<std::sync::OnceLock<GraphPngSources>>,
    state: Mutex<State>,
    /// JS가 이벤트를 꺼내는 동안 프레임의 계산 요청이 막히지 않도록 `state`와 따로 잠급니다.
    unsent_events: Mutex<transitions::UnsentEvents>,
    wake: Condvar,
    #[cfg(feature = "c12-4-worker-stack-residency-test")]
    worker_stack: Mutex<Option<Result<worker_stack_probe::WorkerStackBounds, String>>>,
}

#[derive(Clone)]
pub(super) struct RuntimeUaCascadeHandle {
    scene: Arc<std::sync::OnceLock<Box<dom_layout::SceneReader>>>,
    shared: Arc<Shared>,
}

pub(super) struct RuntimeUaCascadeCoordinator {
    handle: RuntimeUaCascadeHandle,
    worker: Mutex<Option<JoinHandle<()>>>,
    startup_duration_us: u128,
}

impl RuntimeUaCascadeCoordinator {
    pub(super) fn new() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request))
    }

    pub(super) fn new_runtime_gpu() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_runtime_gpu))
    }

    pub(super) fn new_root_html_document() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_root_html))
    }

    pub(super) fn new_runtime_gpu_root_html_default_render() -> Result<Self, String> {
        Self::start_worker(compute_request_for_root_html_default_render)
    }

    pub(super) fn new_runtime_gpu_registered_properties() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_registered_properties_gpu))
    }

    pub(super) fn new_runtime_gpu_block_paint() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_paint))
    }

    #[cfg(feature = "c04-12-root-html-block-paint-fixture-test")]
    pub(super) fn new_runtime_gpu_root_html_block_paint() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_root_html_block_paint))
    }

    #[cfg(feature = "c04-12-root-html-text-paint-fixture-test")]
    pub(super) fn new_runtime_gpu_root_html_text_paint() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_root_html_text_paint))
    }

    pub(super) fn new_runtime_gpu_block_image() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_image))
    }

    pub(super) fn new_runtime_gpu_block_formatting() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_formatting))
    }

    pub(super) fn new_runtime_gpu_block_positioning() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_positioning))
    }

    pub(super) fn new_runtime_gpu_block_flex_stacking() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_stacking))
    }

    pub(super) fn new_runtime_gpu_block_flex_overflow_clip() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_overflow_clip))
    }

    #[cfg(feature = "c19-2-box-paint-opacity-fixture-test")]
    pub(super) fn new_runtime_gpu_c19_2_box_paint_opacity() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_c19_box_paint_opacity))
    }

    #[cfg(feature = "c13-3-gesture-fixture-test")]
    pub(super) fn new_runtime_gpu_block_flex_scroll_gesture() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_scroll_gesture))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_grid))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid_placement() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_grid_placement))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid_auto_placement() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_grid_auto_placement))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid_dense_auto_placement() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(
            compute_request_for_block_flex_grid_dense_auto_placement,
        ))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid_template() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_grid_template))
    }

    #[cfg(feature = "c11-3-3-grid-implicit-named-lines-fixture-test")]
    pub(super) fn new_runtime_gpu_block_flex_grid_template_implicit_named_lines()
    -> Result<Self, String> {
        Self::new_with_computer(Arc::new(
            compute_request_for_block_flex_grid_template_implicit_named_lines,
        ))
    }

    pub(super) fn new_runtime_gpu_block_flex_grid_track_sizing() -> Result<Self, String> {
        Self::new_with_computer(Arc::new(compute_request_for_block_flex_grid_track_sizing))
    }

    fn new_with_computer(compute: Arc<CascadeComputer>) -> Result<Self, String> {
        Self::start_worker(move |request, _| compute(request))
    }

    fn start_worker(
        compute: impl Fn(&WorkRequest, &mut RenderResources) -> Result<RuntimeCalculation, String>
        + Send
        + 'static,
    ) -> Result<Self, String> {
        let startup_started = Instant::now();
        let shared = Arc::new(Shared {
            clock: Default::default(),
            graph_font: Arc::default(),
            graph_png: Arc::default(),
            state: Mutex::new(State::new()),
            unsent_events: Default::default(),
            wake: Condvar::new(),
            #[cfg(feature = "c12-4-worker-stack-residency-test")]
            worker_stack: Mutex::new(None),
        });
        let worker_shared = Arc::clone(&shared);
        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("spinon-css-cascade".to_owned())
            .stack_size(CSS_CASCADE_WORKER_STACK_SIZE_BYTES)
            .spawn(move || worker_loop(worker_shared, ready_sender, compute))
            .map_err(|error| format!("CSS cascade worker 생성 실패: {error}"))?;
        if ready_receiver.recv().is_err() {
            let _ = worker.join();
            return Err("CSS cascade worker 준비 확인에 실패했습니다".to_owned());
        }
        Ok(Self {
            handle: RuntimeUaCascadeHandle {
                shared,
                scene: Arc::default(),
            },
            worker: Mutex::new(Some(worker)),
            startup_duration_us: elapsed_microseconds(startup_started),
        })
    }

    pub(super) fn handle(&self) -> RuntimeUaCascadeHandle {
        self.handle.clone()
    }

    pub(super) const fn startup_duration_us(&self) -> u128 {
        self.startup_duration_us
    }

    pub(super) fn shutdown(&self) -> Result<(), &'static str> {
        {
            let mut state = lock(&self.handle.shared.state);
            state.closing = true;
            state.pending = None;
        }
        self.handle.shared.wake.notify_all();
        if let Some(worker) = lock(&self.worker).take()
            && worker.join().is_err()
        {
            return Err("CSS cascade worker가 정상 종료되지 않았습니다");
        }
        Ok(())
    }
}

impl Drop for RuntimeUaCascadeCoordinator {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

impl RuntimeUaCascadeHandle {
    #[cfg(feature = "c12-4-worker-stack-residency-test")]
    pub(super) fn worker_stack_residency_sample_json(&self) -> Result<String, String> {
        let bounds = lock(&self.shared.worker_stack)
            .clone()
            .ok_or_else(|| "CSS worker stack 정보가 아직 준비되지 않았습니다".to_owned())??;
        worker_stack_probe::sample_json(&bounds)
    }

    pub(super) fn install_graph_font(&self, family: String, bytes: Vec<u8>) {
        let _ = self.shared.graph_font.set((family, bytes));
    }

    pub(super) fn install_graph_png(&self, images: GraphPngSources) {
        // V8은 한 세션에서 한 그래프만 승인한다. 다음 제출은 이 원본을 바꾸지 못한다.
        let _ = self.shared.graph_png.set(images);
    }

    pub(super) fn register_document_snapshot(
        &self,
        snapshot: Arc<HostDocumentSnapshot>,
    ) -> Result<(), RuntimeUaCascadeError> {
        self.register_snapshot(snapshot, false)
    }

    // 포커스와 탭은 내용이나 렌더 트리 번호가 같아도 조상과 형제의 선택자 일치를 바꾼다.
    pub(super) fn register_snapshot(
        &self,
        snapshot: Arc<HostDocumentSnapshot>,
        interaction_changed: bool,
    ) -> Result<(), RuntimeUaCascadeError> {
        let mut state = lock(&self.shared.state);
        if state.closing {
            return Err(RuntimeUaCascadeError::Closed);
        }
        let next_style_revision = if state
            .document
            .as_ref()
            .is_some_and(|previous| previous.generation() != snapshot.generation())
        {
            StyleRevision::INITIAL
        } else if interaction_changed
            || matches!(
                invalidation::classify_style_invalidation(state.document.as_deref(), &snapshot),
                invalidation::RuntimeStyleInvalidation::Subtrees { .. }
            )
        {
            state
                .style_revision
                .checked_next()
                .ok_or(RuntimeUaCascadeError::RevisionExhausted)?
        } else {
            state.style_revision
        };
        let previous = state.document.replace(Arc::clone(&snapshot));
        state.style_revision = next_style_revision;
        request_latest(&self.shared, &mut state, previous, interaction_changed);
        Ok(())
    }

    pub(super) fn set_environment(
        &self,
        width_css_px: f32,
        height_css_px: f32,
        device_scale_factor: f32,
        media_environment: CssMediaEnvironment,
    ) -> Result<EnvironmentRevision, RuntimeUaCascadeError> {
        let candidate = RuntimeCssEnvironment {
            width_css_px,
            height_css_px,
            device_scale_factor,
            media_environment,
            revision: EnvironmentRevision::INITIAL,
        };
        candidate
            .viewport()
            .validate()
            .map_err(|_| RuntimeUaCascadeError::InvalidEnvironment)?;

        let mut state = lock(&self.shared.state);
        if state.closing {
            return Err(RuntimeUaCascadeError::Closed);
        }
        if !state.worker_available {
            return Err(RuntimeUaCascadeError::WorkerUnavailable);
        }
        if let Some(current) = state.environment
            && current.same_input(candidate)
        {
            return Ok(current.revision);
        }
        let revision = match state.environment {
            None => EnvironmentRevision::INITIAL,
            Some(previous) => previous
                .revision
                .checked_next()
                .ok_or(RuntimeUaCascadeError::RevisionExhausted)?,
        };
        state.environment = Some(RuntimeCssEnvironment {
            revision,
            ..candidate
        });
        request_latest(&self.shared, &mut state, None, true);
        Ok(revision)
    }

    pub(super) fn snapshot(&self) -> RuntimeUaCascadeSnapshot {
        let state = lock(&self.shared.state);
        RuntimeUaCascadeSnapshot {
            state: state.status,
            requested: state.requested,
            completed: state.completed.clone(),
            error: state.error.clone(),
        }
    }

    pub(super) fn wait_for_snapshot(&self, timeout: Duration) -> RuntimeUaCascadeSnapshot {
        const MAX_CONDITION_WAIT: Duration = Duration::from_secs(60);
        let deadline = Instant::now().checked_add(timeout);
        let mut state = lock(&self.shared.state);
        while state.status == RuntimeUaCascadeState::Pending && !state.closing {
            let remaining = deadline
                .map(|deadline| deadline.saturating_duration_since(Instant::now()))
                .unwrap_or(MAX_CONDITION_WAIT)
                .min(MAX_CONDITION_WAIT);
            if remaining.is_zero() {
                break;
            }
            let (next, timed_out) = self
                .shared
                .wake
                .wait_timeout(state, remaining)
                .unwrap_or_else(PoisonError::into_inner);
            state = next;
            if timed_out.timed_out() && deadline.is_some_and(|deadline| Instant::now() >= deadline)
            {
                break;
            }
        }
        RuntimeUaCascadeSnapshot {
            state: state.status,
            requested: state.requested,
            completed: state.completed.clone(),
            error: state.error.clone(),
        }
    }
}

fn request_latest(
    shared: &Shared,
    state: &mut State,
    previous_snapshot: Option<Arc<HostDocumentSnapshot>>,
    force_full: bool,
) {
    state.sample_time = None;
    state.first_sample = state.style_revision;
    state.earlier = None;
    let (Some(environment), Some(snapshot)) = (state.environment, state.document.as_ref()) else {
        state.status = RuntimeUaCascadeState::NotConfigured;
        state.requested = None;
        state.pending = None;
        state.completed = None;
        state.error = None;
        state.layout_status = RuntimeLayoutState::NotConfigured;
        state.layout_completed = None;
        state.layout_diagnostics.clear();
        state.layout_error = None;
        state.next_change = None;
        return;
    };
    let key = key_for_with_style_revision(snapshot, environment.revision, state.style_revision);
    state.requested = Some(key);
    state.completed = None;
    state.error = None;
    state.layout_status = RuntimeLayoutState::Pending;
    state.layout_completed = None;
    state.layout_diagnostics.clear();
    state.layout_error = None;
    if !state.worker_available {
        state.status = RuntimeUaCascadeState::Failed;
        state.error = Some("CSS cascade worker를 사용할 수 없습니다".to_owned());
        state.layout_status = RuntimeLayoutState::Failed;
        state.layout_error = Some(layout_failure("worker_unavailable", None, None));
        state.pending = None;
        return;
    }
    state.status = RuntimeUaCascadeState::Pending;
    let (previous_snapshot, force_full) = match state.pending.take() {
        Some(pending) => {
            let contiguous = previous_snapshot.as_ref().is_some_and(|previous| {
                pending.snapshot.generation() == previous.generation()
                    && pending.snapshot.document_revision() == previous.document_revision()
            });
            if contiguous {
                (pending.previous_snapshot, force_full || pending.force_full)
            } else {
                (None, true)
            }
        }
        None => (previous_snapshot, force_full),
    };
    state.pending = Some(WorkRequest {
        key,
        snapshot: Arc::clone(snapshot),
        viewport: environment.viewport(),
        previous_snapshot,
        force_full,
        invalidation: None,
        previous_styles: None,
    });
    shared.wake.notify_all();
}

#[cfg(test)]
fn key_for(
    snapshot: &HostDocumentSnapshot,
    environment_revision: EnvironmentRevision,
) -> RuntimeUaCascadeKey {
    key_for_with_style_revision(snapshot, environment_revision, StyleRevision::INITIAL)
}

fn key_for_with_style_revision(
    snapshot: &HostDocumentSnapshot,
    environment_revision: EnvironmentRevision,
    style_revision: StyleRevision,
) -> RuntimeUaCascadeKey {
    RuntimeUaCascadeKey {
        generation: snapshot.generation().get(),
        document_revision: snapshot.document_revision().get(),
        render_tree_revision: snapshot.render_tree_revision().get(),
        style_revision,
        environment_revision: environment_revision.get(),
    }
}

fn worker_loop(
    shared: Arc<Shared>,
    ready: mpsc::SyncSender<()>,
    compute: impl Fn(&WorkRequest, &mut RenderResources) -> Result<RuntimeCalculation, String>,
) {
    #[cfg(feature = "c12-4-worker-stack-residency-test")]
    {
        *lock(&shared.worker_stack) = Some(worker_stack_probe::capture(
            CSS_CASCADE_WORKER_STACK_SIZE_BYTES,
        ));
    }
    let _ = ready.send(());
    // 세션별 작업 스레드가 픽셀을 소유한다. 문서 잠금은 디코드 중에 잡지 않는다.
    let mut resources = RenderResources {
        text: Default::default(),
        transitions: Default::default(),
        partial_layout: Default::default(),
        images: InlinePngCache::with_graph(Arc::clone(&shared.graph_png)),
        font: Arc::clone(&shared.graph_font),
    };
    let mut cache: Option<RuntimeCalculationCacheEntry> = None;
    let mut style_cache: Option<RuntimeStyleCacheEntry> = None;
    loop {
        let (mut request, sample_time) = {
            let mut state = lock(&shared.state);
            while state.pending.is_none() && !state.closing {
                #[cfg(test)]
                {
                    state.is_worker_waiting = true;
                }
                state = shared
                    .wake
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            #[cfg(test)]
            {
                state.is_worker_waiting = false;
            }
            if state.closing {
                return;
            }
            let request = state.pending.take();
            (
                request.expect("대기 중인 cascade 요청이 있어야 합니다"),
                state.sample_time.take(),
            )
        };
        request.invalidation = Some(if request.force_full {
            invalidation::RuntimeStyleInvalidation::Full
        } else {
            invalidation::classify_style_invalidation(
                request.previous_snapshot.as_deref(),
                &request.snapshot,
            )
        });
        request.previous_snapshot = None;
        request.previous_styles = style_cache
            .as_ref()
            .and_then(|entry| entry.styles_for_request(&request));
        let cached = cache.as_ref().and_then(|entry| entry.rekey_for(&request));
        if cached.is_none() {
            cache = None;
        }
        if let Some(calculation) = cached {
            publish_result(
                &shared,
                &request,
                Ok(calculation),
                Vec::new(),
                true,
                &mut cache,
                &mut style_cache,
            );
            continue;
        }
        if request.force_full {
            resources.partial_layout = Default::default();
        }
        let time = sample_time.unwrap_or_else(|| shared.clock.before(Duration::ZERO));
        resources.transitions.begin(request.key.generation, time);
        let result = catch_unwind(AssertUnwindSafe(|| compute(&request, &mut resources)));
        match result {
            Ok(computed) => {
                let published = publish_result(
                    &shared,
                    &request,
                    computed,
                    resources.transitions.take_events(),
                    false,
                    &mut cache,
                    &mut style_cache,
                );
                resources.transitions.finish(published);
                if !published {
                    resources.images.clear();
                    resources.partial_layout = Default::default();
                }
            }
            Err(_) => {
                fail_worker(&shared, "CSS runtime worker 내부에서 panic이 발생했습니다");
                return;
            }
        }
    }
}

fn publish_result(
    shared: &Shared,
    request: &WorkRequest,
    computed: Result<RuntimeCalculation, String>,
    events: Vec<TransitionEvent>,
    cache_hit: bool,
    cache: &mut Option<RuntimeCalculationCacheEntry>,
    style_cache: &mut Option<RuntimeStyleCacheEntry>,
) -> bool {
    let key = request.key;
    let mut state = lock(&shared.state);
    if state.closing || state.requested != Some(key) {
        drop(state);
        shared.wake.notify_all();
        return false;
    }
    let published = computed.as_ref().is_ok_and(|value| {
        value.cascade_error.is_none() && value.layout.is_ok() && !value.roots.is_empty()
    });
    let next_change = computed.as_ref().ok().and_then(|value| value.next_change);
    state.next_change = next_change.filter(|_| published);
    if published {
        lock(&shared.unsent_events).add(key.generation, events);
    }
    match computed {
        Ok(calculation) => {
            let cascade_error = calculation.cascade_error.clone();
            if cascade_error.is_some() {
                *cache = None;
                *style_cache = None;
            } else if !cache_hit && calculation.layout.is_ok() {
                *cache = Some(RuntimeCalculationCacheEntry::new(
                    request,
                    calculation.clone(),
                ));
                *style_cache = RuntimeStyleCacheEntry::new(request, &calculation);
            } else {
                *style_cache = RuntimeStyleCacheEntry::new(request, &calculation);
            }
            state.status = if cascade_error.is_some() {
                RuntimeUaCascadeState::Failed
            } else if calculation.roots.is_empty() {
                RuntimeUaCascadeState::Empty
            } else {
                RuntimeUaCascadeState::Ready
            };
            state.completed = if cascade_error.is_some() {
                None
            } else {
                Some(Arc::new(RuntimeUaCascadeCompleted {
                    key,
                    roots: Arc::clone(&calculation.roots),
                    computation_duration_us: calculation.cascade_duration_us,
                    cache_hit,
                    cascade_recomputed_style_elements: calculation
                        .cascade_recomputed_style_elements,
                    cascade_reused_style_elements: calculation.cascade_reused_style_elements,
                    cascade_context_style_elements: calculation.cascade_context_style_elements,
                }))
            };
            state.error = cascade_error;
            state.layout_diagnostics = calculation.layout_diagnostics;
            match calculation.layout {
                Ok(layout) => {
                    state.layout_status = if layout.frames.is_empty() {
                        RuntimeLayoutState::Empty
                    } else {
                        RuntimeLayoutState::Ready
                    };
                    let mut layout = layout.clone();
                    layout.cache_hit = cache_hit;
                    state.layout_completed = Some(Arc::new(layout));
                    state.layout_error = None;
                }
                Err(error) => {
                    state.layout_status = RuntimeLayoutState::Failed;
                    state.layout_completed = None;
                    state.layout_error = Some(error);
                }
            }
        }
        Err(error) => {
            *style_cache = None;
            state.status = RuntimeUaCascadeState::Failed;
            state.completed = None;
            state.layout_status = RuntimeLayoutState::Failed;
            state.layout_completed = None;
            state.layout_error = Some(layout_failure("cascade_failed", None, Some(error.clone())));
            state.error = Some(error);
        }
    }
    drop(state);
    shared.wake.notify_all();
    published
}

fn fail_worker(shared: &Shared, message: &str) {
    let mut state = lock(&shared.state);
    state.worker_available = false;
    state.pending = None;
    if !state.closing && state.requested.is_some() {
        state.status = RuntimeUaCascadeState::Failed;
        state.completed = None;
        state.error = Some(message.to_owned());
        state.layout_status = RuntimeLayoutState::Failed;
        state.layout_completed = None;
        state.layout_error = Some(layout_failure("worker_failed", None, None));
    }
    drop(state);
    shared.wake.notify_all();
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "ua_cascade/tests.rs"]
mod tests;
