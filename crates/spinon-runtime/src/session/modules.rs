use super::{Command, ERR_ARGUMENT, OperationResponse, RuntimeSession, TaskPriority, submit};
use crate::v8::{SpinonV8Runtime, spinon_v8_runtime_eval};
use spinon_graph::Snapshot;
use std::collections::HashMap;
use std::ffi::CString;

pub(super) enum Input {
    Script(CString),
    Modules(Box<Snapshot>, usize),
}

impl From<CString> for Input {
    fn from(source: CString) -> Self {
        Self::Script(source)
    }
}

#[repr(C)]
struct Span {
    data: *const u8,
    len: usize,
}

impl Span {
    fn new(data: &[u8]) -> Self {
        Self {
            data: data.as_ptr(),
            len: data.len(),
        }
    }
}

#[repr(C)]
struct Module {
    id: Span,
    source: Span,
}

#[repr(C)]
struct Import {
    from: usize,
    to: usize,
    specifier: Span,
    dynamic: i32,
}

#[repr(C)]
struct Graph {
    modules: *const Module,
    count: usize,
    imports: *const Import,
    import_count: usize,
    entry: usize,
}

unsafe extern "C" {
    fn spinon_v8_runtime_eval_graph(runtime: *mut SpinonV8Runtime, graph: *const Graph) -> i32;
}

impl RuntimeSession {
    /// 검증에 사용한 원본이 큐에서 교체되지 않도록 스냅샷의 소유권을 넘긴다.
    pub fn eval_graph(
        &self,
        graph: Snapshot,
        feature: &str,
        priority: TaskPriority,
    ) -> OperationResponse {
        let invalid = |message: &str| OperationResponse {
            status: ERR_ARGUMENT,
            report: message.to_owned(),
        };
        let Some(entry) = graph
            .entry(feature)
            .and_then(|id| graph.chunk_ids().position(|key| key == id))
        else {
            return invalid("등록되지 않은 기능입니다");
        };
        if graph.chunk_ids().count() > 1024 || graph.imports().count() > 16384 {
            return invalid("모듈 개수 한도 초과");
        }
        let mut total = 0usize;
        for id in graph.chunk_ids() {
            let Some(bytes) = graph.javascript(id) else {
                return invalid("JS 원본 누락");
            };
            total = total.saturating_add(bytes.len());
            if total > 64 * 1024 * 1024 || std::str::from_utf8(bytes).is_err() {
                return invalid("모듈 원본 크기 또는 UTF-8 오류");
            }
        }
        submit(
            self,
            priority,
            |sequence, caller_thread_id, trace_cookie, reply| Command::Eval {
                sequence,
                trace_cookie,
                source: Input::Modules(Box::new(graph), entry),
                caller_thread_id,
                reply,
            },
        )
    }
}

impl Input {
    // 포인터는 세션 소유 스레드에서 만들고 동기 호출이 끝날 때까지 유효하다.
    pub(super) unsafe fn evaluate(&self, runtime: *mut SpinonV8Runtime) -> i32 {
        let (snapshot, entry) = match self {
            Self::Script(text) => return unsafe { spinon_v8_runtime_eval(runtime, text.as_ptr()) },
            Self::Modules(snapshot, entry) => (snapshot, *entry),
        };
        let mut ids = HashMap::new();
        let modules: Vec<_> = snapshot
            .chunk_ids()
            .enumerate()
            .map(|(index, id)| {
                ids.insert(id, index);
                Module {
                    id: Span::new(id.as_bytes()),
                    source: Span::new(
                        snapshot
                            .javascript(id)
                            .expect("제출 전에 모든 JS 원본을 확인했다"),
                    ),
                }
            })
            .collect();
        let imports: Vec<_> = snapshot
            .imports()
            .map(|(from, kind, specifier, to)| Import {
                from: ids[from],
                to: ids[to],
                specifier: Span::new(specifier.as_bytes()),
                dynamic: i32::from(kind == "dynamic"),
            })
            .collect();
        let graph = Graph {
            modules: modules.as_ptr(),
            count: modules.len(),
            imports: imports.as_ptr(),
            import_count: imports.len(),
            entry,
        };
        unsafe { spinon_v8_runtime_eval_graph(runtime, &graph) }
    }
}
