use super::{Command, ERR_ARGUMENT, OperationResponse, RuntimeSession, TaskPriority, submit};
use crate::v8::{SpinonV8Runtime, spinon_v8_runtime_eval};
use spinon_graph::Snapshot;
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::Arc;

#[cfg(feature = "cli-document-style")]
pub(super) mod styles;

const IMAGE_PREFIX: &str = "spinon:///images/";

const FONT_PREFIX: &str = "spinon:///fonts/";

fn font_family(id: &str) -> Option<String> {
    let key = id.strip_prefix(FONT_PREFIX)?.strip_suffix(".ttf")?;
    if !(2..=128).contains(&key.len())
        || !key.len().is_multiple_of(2)
        || !key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let bytes = (0..key.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&key[i..i + 2], 16).ok())
        .collect::<Option<Vec<_>>>()?;
    let family = String::from_utf8(bytes).ok()?;
    (family.as_bytes()[0].is_ascii_alphabetic()
        && family.trim() == family
        && !family.contains("  ")
        && family
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b' '))
    .then_some(family)
}

fn valid_font(id: &str, kind: &str, mime: &str, bytes: Option<&[u8]>) -> bool {
    let (Some(family), Some(bytes)) = (font_family(id), bytes) else {
        return false;
    };
    kind == "font"
        && mime == "font/ttf"
        && bytes.len() <= 1048576
        && bytes.starts_with(&[0, 1, 0, 0])
        && spinon_layout::TextLayoutEngine::new_without_system_fonts()
            .register_font(&family, bytes)
            .is_ok()
}

pub(super) enum Input {
    Script(CString),
    Modules {
        graph: Box<Snapshot>,
        entry: usize,
        #[cfg(feature = "cli-document-style")]
        style: Option<String>,
        #[cfg(feature = "cli-document-style")]
        deferred: Option<Box<styles::Styles>>,
    },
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
    #[cfg(feature = "cli-document-style")]
    fn spinon_v8_runtime_eval_styled_graph(
        runtime: *mut SpinonV8Runtime,
        graph: *const Graph,
        activate: unsafe extern "C" fn(*mut std::ffi::c_void, usize) -> i32,
    ) -> i32;
}

impl RuntimeSession {
    /// 검증에 사용한 원본이 큐에서 교체되지 않도록 스냅샷의 소유권을 넘긴다.
    pub fn eval_graph(
        &self,
        graph: Snapshot,
        feature: &str,
        priority: TaskPriority,
    ) -> OperationResponse {
        self.submit_graph(
            graph,
            feature,
            priority,
            #[cfg(feature = "cli-document-style")]
            Default::default(),
        )
    }

    /// 스타일을 먼저 문서에 적용하고, JS가 성공해 PNG와 글꼴을 등록한 뒤
    /// 하나의 문서 스냅샷으로 배치에 제출합니다.
    #[cfg(feature = "cli-document-style")]
    pub fn eval_document_graph(
        &self,
        graph: Snapshot,
        feature: &str,
        priority: TaskPriority,
        style: Option<String>,
    ) -> OperationResponse {
        self.eval_styled_graph(graph, feature, priority, style, HashMap::new())
    }

    /// 검증한 진입 스타일과 지연 청크별로 공유할 루트 CSS를 세션에 전달한다.
    #[cfg(feature = "cli-document-style")]
    pub fn eval_styled_graph(
        &self,
        graph: Snapshot,
        feature: &str,
        priority: TaskPriority,
        initial: Option<String>,
        deferred: HashMap<String, String>,
    ) -> OperationResponse {
        self.submit_graph(graph, feature, priority, (initial, deferred))
    }

    fn submit_graph(
        &self,
        graph: Snapshot,
        feature: &str,
        priority: TaskPriority,
        #[cfg(feature = "cli-document-style")] styles: (Option<String>, HashMap<String, String>),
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
        #[cfg(feature = "cli-document-style")]
        let (style, deferred) = match styles {
            (initial, roots) if !roots.is_empty() => {
                match styles::Styles::bind(&graph, entry, initial, roots) {
                    Ok(ready) => (None, Some(Box::new(ready))),
                    Err(error) => return invalid(error),
                }
            }
            (initial, _) => (initial, None),
        };
        let mut has_font = false;
        for (id, kind, mime, _) in graph.resources() {
            if id.starts_with(FONT_PREFIX) {
                if has_font || !valid_font(id, kind, mime, graph.resource(id)) {
                    return invalid("그래프 글꼴의 이름, 내용 또는 형식 오류");
                }
                has_font = true;
            }
            if let Some(key) = id.strip_prefix(IMAGE_PREFIX)
                && !valid_png(key, kind, mime, graph.resource(id))
            {
                return invalid("그래프 PNG 주소, 형식 또는 크기 오류");
            }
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
                source: Input::Modules {
                    graph: Box::new(graph),
                    entry,
                    #[cfg(feature = "cli-document-style")]
                    style,
                    #[cfg(feature = "cli-document-style")]
                    deferred,
                },
                caller_thread_id,
                reply,
            },
        )
    }
}

impl Input {
    pub(super) fn publish_resources(self, worker: &super::ua_cascade::RuntimeUaCascadeHandle) {
        let Self::Modules { graph, .. } = self else {
            return;
        };
        if let Some((id, ..)) = graph
            .resources()
            .find(|(id, ..)| id.starts_with(FONT_PREFIX))
        {
            worker.install_graph_font(
                font_family(id).expect("제출 전에 글꼴 이름을 확인했다"),
                graph
                    .resource(id)
                    .expect("제출 전에 글꼴을 확인했다")
                    .to_vec(),
            );
        }
        let images: Vec<_> = graph
            .resources()
            .filter(|(id, ..)| id.starts_with(IMAGE_PREFIX))
            .map(|(id, _, _, object)| (id.to_owned(), object.to_owned()))
            .collect();
        if images.is_empty() {
            return;
        }
        let mut bytes = graph.into_objects();
        let mut shared = HashMap::new();
        let mut sources = spinon_image::GraphPngSources::new();
        for (id, object) in images {
            let data = shared.entry(object.clone()).or_insert_with(|| {
                Arc::new(
                    bytes
                        .remove(&object)
                        .expect("그래프의 모든 객체는 실행 전에 확인했다"),
                )
            });
            sources.insert(id, Arc::clone(data));
        }
        worker.install_graph_png(sources);
    }

    // 포인터는 세션 소유 스레드에서 만들고 동기 호출이 끝날 때까지 유효하다.
    pub(super) unsafe fn evaluate(
        &self,
        runtime: *mut SpinonV8Runtime,
        #[cfg(feature = "cli-document-style")] styled: bool,
    ) -> i32 {
        let (snapshot, entry) = match self {
            Self::Script(text) => return unsafe { spinon_v8_runtime_eval(runtime, text.as_ptr()) },
            Self::Modules { graph, entry, .. } => (graph, *entry),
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
        #[cfg(feature = "cli-document-style")]
        if styled {
            return unsafe {
                spinon_v8_runtime_eval_styled_graph(runtime, &graph, styles::activate)
            };
        }
        unsafe { spinon_v8_runtime_eval_graph(runtime, &graph) }
    }
}

fn valid_png(key: &str, kind: &str, mime: &str, data: Option<&[u8]>) -> bool {
    let hash = key.strip_suffix(".png").unwrap_or_default();
    kind == "image"
        && mime == "image/png"
        && hash.len() == 64
        && hash
            .bytes()
            .all(|v| v.is_ascii_digit() || (b'a'..=b'f').contains(&v))
        && data.is_some_and(|bytes| {
            bytes.len() <= 1_048_576 && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_font_requires_registered_family_and_exact_id() {
        let id = "spinon:///fonts/4168656d.ttf";
        let bytes = include_bytes!("../../../../tests/fixtures/resources/c15/Ahem.ttf").as_slice();
        assert!(super::valid_font(id, "font", "font/ttf", Some(bytes)));
        for bad in [
            "4168656D",
            "00",
            "20",
            "0",
            "ff",
            "4268656d",
            "41682020656d",
            "../4168656d",
        ] {
            let wrong = format!("spinon:///fonts/{bad}.ttf");
            assert!(!super::valid_font(&wrong, "font", "font/ttf", Some(bytes)));
        }
        assert!(!super::valid_font(id, "font", "image/png", Some(bytes)));
        assert!(!super::valid_font(
            id,
            "font",
            "font/ttf",
            Some(&bytes[..12])
        ));
        assert!(!super::valid_font(
            id,
            "font",
            "font/ttf",
            Some(&vec![1; 1048577])
        ));
    }

    #[test]
    fn graph_png_requires_exact_name_type_and_bounded_signature() {
        let key = format!("{}.png", "a3".repeat(32));
        let png = b"\x89PNG\r\n\x1a\n".as_slice();
        assert!(valid_png(&key, "image", "image/png", Some(png)));
        for other in [
            key.to_uppercase(),
            format!("{key}?1"),
            "a.png".into(),
            format!("../{key}"),
        ] {
            assert!(!valid_png(&other, "image", "image/png", Some(png)));
        }
        assert!(!valid_png(&key, "image", "image/jpeg", Some(png)));
        assert!(!valid_png(&key, "font", "image/png", Some(png)));
        assert!(!valid_png(&key, "image", "image/png", None));
        assert!(!valid_png(&key, "image", "image/png", Some(&png[..7])));
        let mut oversized = png.to_vec();
        oversized.resize(1_048_577, 0);
        assert!(!valid_png(&key, "image", "image/png", Some(&oversized)));
    }
}
