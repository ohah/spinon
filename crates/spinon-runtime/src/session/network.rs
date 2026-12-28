#[cfg(test)]
mod tests;
mod transport;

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
use url::Url;

const MAX_PENDING: usize = 8;

pub(super) struct Reply {
    pub(super) ready: Instant,
    id: u32,
    data: Option<(Vec<u8>, Vec<u8>)>,
}

#[derive(Default)]
pub(super) struct Queue {
    active: HashMap<u32, AbortHandle>,
    pub(super) replies: VecDeque<Reply>,
}

impl Queue {
    pub(super) fn stop(&mut self) {
        for (_, handle) in self.active.drain() {
            handle.abort();
        }
        self.replies.clear();
    }

    pub(super) fn take(&mut self) -> Option<Reply> {
        let reply = self.replies.pop_front()?;
        self.active.remove(&reply.id);
        Some(reply)
    }

    fn cancel(&mut self, id: u32) {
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
        let mut scheduler = TaskScheduler::with_frames();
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
        Ok(Some(host))
    }

    fn submit(&self, id: u32, meta: &[u8], body: &[u8]) -> bool {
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
        let task = executor.spawn(async move {
            let data = transport::send(client, request).await;
            let Some(scheduler) = weak.upgrade() else {
                return;
            };
            let mut state = lock(&scheduler.state);
            if !state.stopped && state.network.active.contains_key(&id) {
                state.network.replies.push_back(Reply {
                    id,
                    data,
                    ready: Instant::now(),
                });
                scheduler.wake();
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

unsafe extern "C" fn cancel(user: *mut c_void, id: u32) {
    if let Some(host) = unsafe { user.cast::<Host>().as_ref() } {
        lock(&host.scheduler.state).network.cancel(id);
    }
}

impl Reply {
    pub(super) fn deliver(self, runtime: *mut SpinonV8Runtime) -> i32 {
        let (meta, body) = self.data.unwrap_or_default();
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
