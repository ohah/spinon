#[cfg(test)]
mod tests;
mod transport;
mod upload;

#[cfg(feature = "settings-host")]
pub(super) fn parse_origin(value: &str) -> Option<Url> {
    transport::origin(value)
}

use super::scheduler::TaskScheduler;
use super::{
    InitialDocument, ParsedRootHtml, RootHtmlEnvironmentMetadata, RuntimeCssProfile,
    RuntimeSession, SpinonV8Runtime, lock,
};
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::sync::Arc;
use std::time::Instant;
use tokio::runtime::{Builder, Runtime};
use tokio::task::AbortHandle;
use transport::Part;
use url::Url;

const MAX_PENDING: usize = 8;

pub(super) struct Reply {
    pub(super) ready: Instant,
    id: u32,
    data: Part,
}

#[derive(Default)]
pub(super) struct Queue {
    active: HashMap<u32, AbortHandle>,
    uploads: HashMap<u32, upload::Upload>,
    pub(super) replies: VecDeque<Reply>,
}

impl Queue {
    pub(super) fn stop(&mut self) {
        for (_, handle) in self.active.drain() {
            handle.abort();
        }
        self.uploads.clear();
        self.replies.clear();
    }

    pub(super) fn take(&mut self) -> Option<Reply> {
        let reply = self.replies.pop_front()?;
        if reply.data.terminal() {
            self.active.remove(&reply.id);
            self.uploads.remove(&reply.id);
        }
        Some(reply)
    }

    fn publish(&mut self, id: u32, data: Part) -> bool {
        if !self.active.contains_key(&id) {
            return false;
        }
        if matches!(data, Part::Ready)
            && !self
                .uploads
                .get_mut(&id)
                .is_some_and(upload::Upload::request)
        {
            return false;
        }
        // 일시 정지 중에도 작은 HTTP 조각 수만큼 큐 항목이 늘어나지 않게 한다.
        if let Part::Bytes(bytes) = &data
            && let Some(previous) = self.replies.iter_mut().rev().find(|r| r.id == id)
            && let Part::Bytes(queued) = &mut previous.data
        {
            queued.extend_from_slice(bytes);
            return true;
        }
        self.replies.push_back(Reply {
            id,
            data,
            ready: Instant::now(),
        });
        true
    }

    fn supply(&mut self, id: u32, end: bool, body: &[u8]) -> bool {
        let accepted = self
            .uploads
            .get_mut(&id)
            .is_some_and(|upload| upload.supply(end, body));
        if accepted && end {
            self.uploads.remove(&id);
        }
        accepted
    }

    fn cancel(&mut self, id: u32) {
        self.uploads.remove(&id);
        if let Some(task) = self.active.remove(&id) {
            task.abort();
            self.replies.retain(|r| r.id != id);
        }
    }
}

impl RuntimeSession {
    /// 빌드가 허용한 출처 하나에만 요청할 수 있는 문서 앱을 생성한다.
    pub fn new_network_app(source: &str, allowed: &str) -> Result<(Self, String), String> {
        let origin = transport::origin(allowed).ok_or("요청 출처가 올바르지 않습니다")?;
        let parsed = ParsedRootHtml::parse(source)?;
        let environment = RootHtmlEnvironmentMetadata::from_document(&parsed);
        let mut scheduler = TaskScheduler::for_document();
        scheduler.origin = Some(origin);
        Self::start(
            RuntimeCssProfile::RootHtmlDefaultRender,
            Some(InitialDocument::Renderer(parsed)),
            Some(environment),
            scheduler,
        )
    }
}

pub(super) struct Host {
    executor: Option<Runtime>,
    client: reqwest::Client,
    scheduler: Arc<TaskScheduler>,
    origin: Url,
}

type Start = unsafe extern "C" fn(*mut c_void, u32, *const u8, usize, *const u8, usize) -> i32;
type Cancel = unsafe extern "C" fn(*mut c_void, u32);

unsafe extern "C" {
    fn spinon_v8_runtime_png_validator(
        runtime: *mut SpinonV8Runtime,
        validate: unsafe extern "C" fn(*const u8, usize) -> i32,
    ) -> i32;
    fn spinon_v8_runtime_network_host(
        runtime: *mut SpinonV8Runtime,
        user: *mut c_void,
        start: Start,
        cancel: Cancel,
    ) -> i32;
    fn spinon_v8_runtime_network_reply(
        runtime: *mut SpinonV8Runtime,
        id: u32,
        meta: *const u8,
        meta_len: usize,
        body: *const u8,
        body_len: usize,
    ) -> i32;
}

impl Host {
    // Box의 주소는 V8 해제까지 고정한다. 워커는 이 주소와 V8을 보지 않는다.
    pub(super) fn install(
        scheduler: &Arc<TaskScheduler>,
        runtime: *mut SpinonV8Runtime,
    ) -> Result<Option<Box<Self>>, &'static str> {
        let Some(origin) = scheduler.origin.clone() else {
            return Ok(None);
        };
        let client = transport::client().map_err(|_| "전송 클라이언트 초기화 실패")?;
        let executor = Builder::new_multi_thread()
            .worker_threads(1)
            .max_blocking_threads(2)
            .thread_name("spinon-network")
            .enable_all()
            .build()
            .map_err(|_| "전송 스레드 초기화 실패")?;
        let host = Box::new(Self {
            executor: Some(executor),
            client,
            scheduler: scheduler.clone(),
            origin,
        });
        let user = std::ptr::from_ref(host.as_ref()).cast_mut().cast();
        if unsafe { spinon_v8_runtime_network_host(runtime, user, start, cancel) } != 0 {
            return Err("전송 호스트 연결 실패");
        }
        if unsafe { spinon_v8_runtime_png_validator(runtime, validate_png) } != 0 {
            return Err("PNG 검사기 연결 실패");
        }
        Ok(Some(host))
    }

    fn submit(&self, id: u32, meta: &[u8], body: &[u8]) -> bool {
        if matches!(meta, b"+" | b".") {
            return lock(&self.scheduler.state)
                .network
                .supply(id, meta == b".", body);
        }
        let Some(request) = transport::parse(&self.origin, meta, body) else {
            return false;
        };
        let Some(executor) = self.executor.as_ref() else {
            return false;
        };
        let mut state = lock(&self.scheduler.state);
        if state.stopped
            || state.network.active.len() >= MAX_PENDING
            || state.network.active.contains_key(&id)
        {
            return false;
        }
        let weak = Arc::downgrade(&self.scheduler);
        let client = self.client.clone();
        let publish = move |part| {
            let Some(scheduler) = weak.upgrade() else {
                return false;
            };
            let mut state = lock(&scheduler.state);
            if state.stopped || !state.network.publish(id, part) {
                return false;
            }
            scheduler.wake();
            true
        };
        let source = request.stream.then(|| {
            let notify = publish.clone();
            let (upload, source) = upload::Upload::pair(move || notify(Part::Ready));
            state.network.uploads.insert(id, upload);
            source
        });
        let task = executor.spawn(async move {
            if transport::send(client, request, source, &publish)
                .await
                .is_none()
            {
                publish(Part::Failure);
            }
        });
        state.network.active.insert(id, task.abort_handle());
        true
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Some(executor) = self.executor.take() {
            executor.shutdown_background();
        }
    }
}

// V8 소유 스레드에서만 호출한다. meta와 body는 호출 중 유효하며 즉시 복사한다.
unsafe extern "C" fn start(
    user: *mut c_void,
    id: u32,
    meta: *const u8,
    n: usize,
    body: *const u8,
    m: usize,
) -> i32 {
    if user.is_null()
        || id == 0
        || meta.is_null()
        || n > transport::META_LIMIT
        || m > transport::BODY_LIMIT
        || (m != 0 && body.is_null())
    {
        return -1;
    }
    let host = unsafe { &*user.cast::<Host>() };
    let meta = unsafe { std::slice::from_raw_parts(meta, n) };
    let body = if m == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(body, m) }
    };
    if host.submit(id, meta, body) { 0 } else { -1 }
}

// V8은 공유·가변 버퍼를 제외하며 바이트는 이 호출 동안만 빌린다.
// 압축 해제 전에 IHDR 크기를 제한한다. 청크와 본문은 렌더러와 같은 디코더에서 검사한다.
unsafe extern "C" fn validate_png(data: *const u8, len: usize) -> i32 {
    if data.is_null() || !(33..=262_144).contains(&len) {
        return -1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if &bytes[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"
        || !(1..=1024).contains(&width)
        || !(1..=1024).contains(&height)
        || bytes[24] != 8
        || !matches!(bytes[25], 2 | 6)
        || bytes[26..29] != [0; 3]
    {
        return -1;
    }
    let stride = 1 + width as usize * if bytes[25] == 2 { 3 } else { 4 };
    if png_rows(&bytes[33..], stride, height as usize)
        && spinon_image::PngDecoder.decode(bytes).is_ok()
    {
        0
    } else {
        -1
    }
}

// 일반 디코더가 요청한 높이만 채우고 여분의 행을 버릴 수 있어 스트림 끝을 별도로 확인한다.
fn png_rows(mut chunks: &[u8], stride: usize, height: usize) -> bool {
    use flate2::{Decompress, FlushDecompress, Status};
    let mut compressed = Vec::new();
    while chunks.len() >= 12 {
        let len = u32::from_be_bytes([chunks[0], chunks[1], chunks[2], chunks[3]]) as usize;
        if len > chunks.len() - 12 {
            return false;
        }
        match &chunks[4..8] {
            b"IDAT" => compressed.extend_from_slice(&chunks[8..8 + len]),
            b"IEND" if len == 0 && chunks.len() == 12 && !compressed.is_empty() => {
                // 입력은 256 KiB, IHDR에서 확인한 폭·높이는 각각 1,024 이하다.
                let size = stride * height;
                let mut rows = vec![0; size + 1];
                let mut decoder = Decompress::new(true);
                return matches!(
                    decoder.decompress(&compressed, &mut rows, FlushDecompress::Finish),
                    Ok(Status::StreamEnd)
                ) && decoder.total_in() == compressed.len() as u64
                    && decoder.total_out() == size as u64
                    && rows[..size].chunks_exact(stride).all(|row| row[0] <= 4);
            }
            _ => return false,
        }
        chunks = &chunks[12 + len..];
    }
    false
}

unsafe extern "C" fn cancel(user: *mut c_void, id: u32) {
    if let Some(host) = unsafe { user.cast::<Host>().as_ref() } {
        lock(&host.scheduler.state).network.cancel(id);
    }
}

impl Reply {
    pub(super) fn deliver(self, runtime: *mut SpinonV8Runtime) -> i32 {
        let (meta, body): (&[u8], &[u8]) = match &self.data {
            Part::Ready => (b"?", &[]),
            Part::Headers { meta, .. } => (meta, &[]),
            Part::Bytes(bytes) => (b"+", bytes),
            Part::End => (b".", &[]),
            Part::Failure => (&[], &[]),
        };
        unsafe {
            spinon_v8_runtime_network_reply(
                runtime,
                self.id,
                meta.as_ptr(),
                meta.len(),
                body.as_ptr(),
                body.len(),
            )
        }
    }
}
