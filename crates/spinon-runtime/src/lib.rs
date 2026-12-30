mod bootstrap;
mod encoding;
mod host;
mod root_html;
mod session;
mod url_api;
mod v8;

pub use root_html::RootHtmlEnvironmentSnapshot;

/// 최대 UTF-8 루트 HTML source 크기입니다.
pub const ROOT_HTML_SOURCE_MAX_BYTES: usize = 1_048_576;

pub use bootstrap::{BootstrapSmokeError, run_bootstrap_smoke};
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub use session::run_priority_fairness_probe;
pub use session::{
    EditorSelectionContext, MemoryPressureLevel, OperationResponse, RootHtmlCanvasError,
    RootHtmlCanvasSnapshot, RuntimeButtonAdmissionError, RuntimeButtonDispatchError,
    RuntimeButtonReply, RuntimeLayoutCompleted, RuntimeLayoutFailure, RuntimeLayoutFrame,
    RuntimeLayoutSnapshot, RuntimeLayoutState, RuntimeSession, RuntimeUaCascadeCompleted,
    RuntimeUaCascadeError, RuntimeUaCascadeKey, RuntimeUaCascadeRoot, RuntimeUaCascadeSnapshot,
    RuntimeUaCascadeState, TaskPriority, run_priority_probe, run_shutdown_probe,
};
#[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
pub use session::{
    RuntimeC11_4AutoMinmaxSpanOverflowObservation, RuntimeC11_4FitContentAutoNeighborObservation,
    RuntimeC11_4FitContentLimitBoundariesObservation, RuntimeC11_4FitContentZoomedGridObservation,
    RuntimeC11_4OverflowMinimumSource, RuntimeC11_4SingleTrackOverflowAutoMinimumObservation,
    RuntimeGridTrackSizingDiagnostics,
};
