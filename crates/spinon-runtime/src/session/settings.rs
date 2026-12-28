mod store;

use super::scheduler::TaskScheduler;
use super::{
    InitialDocument, ParsedRootHtml, RootHtmlEnvironmentMetadata, RuntimeCssProfile,
    RuntimeSession, SpinonV8Runtime, lock,
};
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Instant;

pub(super) use store::Store;

impl RuntimeSession {
    /// 앱이 명시한 설정 영역만 열고 허용한 경우에만 네트워크도 연결한다.
    pub fn new_settings_app(
        source: &str,
        directory: &Path,
        id: &str,
        origin: Option<&str>,
    ) -> Result<(Self, String), String> {
        let parsed = ParsedRootHtml::parse(source)?;
        let environment = RootHtmlEnvironmentMetadata::from_document(&parsed);
        let mut scheduler = TaskScheduler::for_document();
        scheduler.settings = Some(Store::new(directory, id).ok_or("설정 경로 또는 앱 ID 오류")?);
        if let Some(allowed) = origin {
            #[cfg(feature = "network-host")]
            {
                scheduler.origin = Some(
                    super::network::parse_origin(allowed).ok_or("요청 출처가 올바르지 않습니다")?,
                );
            }
            #[cfg(not(feature = "network-host"))]
            {
                let _ = allowed;
                return Err("전송 기능이 없는 앱입니다".into());
            }
        }
        Self::start(
            RuntimeCssProfile::RootHtmlDefaultRender,
            Some(InitialDocument::Renderer(parsed)),
            Some(environment),
            scheduler,
        )
    }
}

type Submit = unsafe extern "C" fn(*mut c_void, u32, *const u8, usize) -> i32;
unsafe extern "C" {
    fn spinon_v8_runtime_settings_host(
        runtime: *mut SpinonV8Runtime,
        user: *mut c_void,
        submit: Submit,
    ) -> i32;
    fn spinon_v8_runtime_settings_reply(
        runtime: *mut SpinonV8Runtime,
        id: u32,
        data: *const u8,
        len: usize,
    ) -> i32;
}

pub(super) struct Reply {
    pub(super) ready: Instant,
    id: u32,
    data: Vec<u8>,
}

impl Reply {
    pub(super) fn deliver(self, runtime: *mut SpinonV8Runtime) -> i32 {
        unsafe {
            spinon_v8_runtime_settings_reply(runtime, self.id, self.data.as_ptr(), self.data.len())
        }
    }
}

type Job = (u32, Vec<u8>);
pub(super) struct Host {
    sender: Option<mpsc::SyncSender<Job>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Host {
    pub(super) fn install(
        scheduler: &Arc<TaskScheduler>,
        runtime: *mut SpinonV8Runtime,
    ) -> Result<Option<Box<Self>>, &'static str> {
        if scheduler.settings.is_none() {
            return Ok(None);
        }
        let (sender, receiver) = mpsc::sync_channel::<Job>(32);
        let shared = Arc::clone(scheduler);
        let worker = thread::Builder::new()
            .name("spinon-settings".into())
            .spawn(move || {
                let store = shared
                    .settings
                    .as_ref()
                    .expect("설정이 있는 세션에서만 시작했다");
                while let Ok((id, request)) = receiver.recv() {
                    let result = match store.execute(&request) {
                        Ok(data) => ("", data),
                        Err(code) => (code, None),
                    };
                    let data = serde_json::to_vec(&result).expect("문자열과 null은 JSON 값이다");
                    let mut state = lock(&shared.state);
                    if state.stopped {
                        break;
                    }
                    state.settings.push_back(Reply {
                        ready: Instant::now(),
                        id,
                        data,
                    });
                    drop(state);
                    shared.wake();
                }
            })
            .map_err(|_| "설정 작업 스레드 생성 실패")?;
        let host = Box::new(Self {
            sender: Some(sender),
            worker: Some(worker),
        });
        let ptr = std::ptr::from_ref(host.as_ref()).cast_mut().cast();
        if unsafe { spinon_v8_runtime_settings_host(runtime, ptr, submit) } != 0 {
            return Err("설정 API 연결 실패");
        }
        Ok(Some(host))
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

// 세션 스레드가 살아 있는 동안에만 호출한다. V8에서 빌린 입력은 큐에 넘기기 전에 복사한다.
unsafe extern "C" fn submit(user: *mut c_void, id: u32, data: *const u8, len: usize) -> i32 {
    if user.is_null() || data.is_null() || id == 0 || !(1..=409_600).contains(&len) {
        return -1;
    }
    let host = unsafe { &*user.cast::<Host>() };
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    if host
        .sender
        .as_ref()
        .is_some_and(|sender| sender.try_send((id, bytes.to_vec())).is_ok())
    {
        0
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::scheduler::ReadyTask;
    use std::time::Duration;

    #[test]
    fn weighted_settings_reply_scores_before_a_timer_with_the_same_deadline() {
        let scheduler = TaskScheduler::weighted_frames();
        let due = Instant::now();
        lock(&scheduler.state).settings.push_back(Reply {
            ready: due,
            id: 3,
            data: Vec::new(),
        });
        assert!(matches!(scheduler.receive(Some(due)), Some(ReadyTask::Settings(r)) if r.id==3));
        let stats: serde_json::Value =
            serde_json::from_str(&scheduler.try_report().unwrap()).unwrap();
        assert_eq!(stats["selected"]["settings"], 1);
        assert_eq!(stats["depth"], serde_json::json!([0, 0, 0]));
        assert!(matches!(
            scheduler.receive(Some(due)),
            Some(ReadyTask::Timer)
        ));
    }

    #[test]
    fn settings_reply_waits_during_pause_and_stops_with_the_session() {
        let scheduler = TaskScheduler::with_frames();
        let push = |id| {
            lock(&scheduler.state).settings.push_back(Reply {
                ready: Instant::now(),
                id,
                data: Vec::new(),
            });
        };
        scheduler.set_timers_paused(true);
        push(7);
        push(9);
        thread::scope(|scope| {
            let (tx, rx) = mpsc::channel();
            let owner = &scheduler;
            scope.spawn(move || {
                for _ in 0..2 {
                    let Some(ReadyTask::Settings(reply)) = owner.receive(None) else {
                        panic!("설정 결과 누락")
                    };
                    tx.send(reply.id).unwrap();
                }
            });
            let paused = rx.recv_timeout(Duration::from_millis(20));
            scheduler.set_timers_paused(false);
            assert!(paused.is_err());
            assert_eq!(rx.recv_timeout(Duration::from_secs(1)), Ok(7));
            assert_eq!(rx.recv_timeout(Duration::from_secs(1)), Ok(9));
        });
        push(11);
        scheduler.stop();
        assert!(lock(&scheduler.state).settings.is_empty());
    }
}
