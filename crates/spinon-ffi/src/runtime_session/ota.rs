use super::modules::SpinonLocalGraph;
use super::{RuntimeSession, SpinonRuntimeSession, TaskPriority};
use spinon_graph::Host;
use spinon_ota::{Boot, Config, Error, Failure, Progress, Recovery, Result};
use std::ffi::{CStr, c_char, c_void};
use std::path::Path;
use std::ptr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[repr(C)]
pub struct SpinonOtaConfig {
    builtin: SpinonLocalGraph,
    root: *const c_char,
    channel: *const c_char,
    data_version: *const c_char,
    key_id: *const c_char,
    public_key: [u8; 32],
    timeout_ms: u32,
}

pub struct SpinonOta {
    recovery: Recovery,
    session: Option<Box<RuntimeSession>>,
    feature: String,
    timeout: Duration,
    attempt: u64,
    ready: bool,
}

unsafe fn string(p: *const c_char) -> Result<String> {
    if p.is_null() {
        return Err(Error::Format);
    }
    unsafe { CStr::from_ptr(p) }
        .to_str()
        .ok()
        .filter(|v| !v.is_empty())
        .map(String::from)
        .ok_or(Error::Format)
}

pub(crate) fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .map_err(|_| Error::State)
}

fn status(outcome: Result<i32>) -> i32 {
    match outcome {
        Ok(v) => v,
        Err(Error::Busy) => -2,
        Err(Error::Stale) => -3,
        Err(Error::BuiltinFailed) => -4,
        Err(Error::Io(_) | Error::State) => -5,
        Err(Error::Replay) => -6,
        Err(Error::Expired) => -7,
        Err(Error::Signature) => -8,
        Err(Error::InsufficientSpace) => -9,
        Err(Error::Size) => -10,
        Err(_) => -1,
    }
}

/// # Safety
/// 입력 구조체와 NUL로 끝나는 UTF-8 문자열은 호출 중 유효해야 한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_open(input: *const SpinonOtaConfig) -> *mut SpinonOta {
    let create = || -> Result<SpinonOta> {
        let c = unsafe { input.as_ref() }.ok_or(Error::Format)?;
        let b = &c.builtin;
        let config = unsafe {
            Config {
                builtin: string(b.directory)?.into(),
                root: string(c.root)?.into(),
                host: Host {
                    application_id: string(b.application_id)?,
                    platform: string(b.platform)?,
                    architecture: string(b.architecture)?,
                    runtime_id: string(b.runtime_id)?,
                },
                feature: string(b.feature)?,
                channel: string(c.channel)?,
                data_version: string(c.data_version)?,
                key_id: string(c.key_id)?,
                public_key: c.public_key,
                timeout: Duration::from_millis(u64::from(c.timeout_ms)),
            }
        };
        let feature = config.feature.clone();
        let timeout = config.timeout;
        let recovery = Recovery::open_or_builtin(config)?;
        Ok(SpinonOta {
            recovery,
            session: None,
            feature,
            timeout,
            attempt: 0,
            ready: false,
        })
    };
    create().map_or(ptr::null_mut(), |ota| Box::into_raw(Box::new(ota)))
}

// 동기 평가가 끝나지 않으면 별도 스레드가 V8 실행을 취소한다.
pub(crate) fn watched<T>(
    session: &RuntimeSession,
    timeout: Duration,
    run: impl FnOnce() -> T,
) -> Result<Option<T>> {
    std::thread::scope(|scope| {
        let (done, rx) = std::sync::mpsc::channel();

        let watchdog = std::thread::Builder::new().spawn_scoped(scope, move || {
            if !matches!(
                rx.recv_timeout(timeout),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                return false;
            }
            while session.cancel() == 1 {
                if !matches!(
                    rx.recv_timeout(Duration::from_millis(1)),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                ) {
                    break;
                }
            }
            true
        })?;
        let response = run();
        let _ = done.send(());
        Ok((!watchdog.join().map_err(|_| Error::State)?).then_some(response))
    })
}

impl SpinonOta {
    fn evaluate(&self, session: &RuntimeSession, boot: Boot) -> Result<Option<Failure>> {
        let response = watched(session, self.timeout, || {
            session.eval_graph(boot.snapshot, &self.feature, TaskPriority::UserVisible)
        })?;
        Ok(match response {
            None => Some(Failure::Timeout),
            Some(result) => (result.status != 0).then_some(Failure::Javascript),
        })
    }

    fn launch(&mut self, mut boot: Boot) -> Result<i32> {
        self.ready = false;
        self.session = None;
        loop {
            self.attempt = boot.attempt;
            let (session, _) = RuntimeSession::new().map_err(|_| Error::State)?;
            if let Some(reason) = self.evaluate(&session, boot)? {
                drop(session);
                boot = self.recovery.fail(self.attempt, reason, now()?)?;
                continue;
            }
            self.session = Some(Box::new(session));
            return Ok(0);
        }
    }
}

/// # Safety
/// 유효한 단독 핸들을 넘긴다. 이 호출은 설치나 정리를 시작하지 않는다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_set_staging_limit(ota: *mut SpinonOta, bytes: u64) -> i32 {
    let Some(ota) = (unsafe { ota.as_mut() }) else {
        return -1;
    };
    ota.recovery.set_staging_limit(bytes);
    0
}

/// # Safety
/// 유효한 단독 핸들을 넘긴다. 전송 설치 중에는 한도를 변경하지 않는다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_set_wire_limit(ota: *mut SpinonOta, bytes: u64) -> i32 {
    let Some(ota) = (unsafe { ota.as_mut() }) else {
        return -1;
    };
    match ota.recovery.set_wire_limit(bytes) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[repr(C)]
pub struct SpinonOtaReclaimStats {
    pub graphs: u64,
    pub objects: u64,
    pub logical_bytes: u64,
}

/// # Safety
/// 단독 핸들과 겹치지 않는 쓰기 가능한 결과 포인터를 넘긴다. 성공 시에만 결과를 기록한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_reclaim(
    ota: *mut SpinonOta,
    apply: u32,
    out: *mut SpinonOtaReclaimStats,
) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        if apply > 1 || out.is_null() {
            return Err(Error::Format);
        }
        let stats = ota.recovery.reclaim(apply == 1)?;
        unsafe {
            out.write(SpinonOtaReclaimStats {
                graphs: stats.graphs,
                objects: stats.objects,
                logical_bytes: stats.logical_bytes,
            });
        }
        Ok(0)
    })())
}

/// # Safety
/// 유효한 단독 핸들과 NUL로 끝나는 디렉터리 이름을 넘긴다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_install(ota: *mut SpinonOta, dir: *const c_char) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        ota.recovery
            .install_with_clock(Path::new(&unsafe { string(dir) }?), now)?;
        Ok(0)
    })())
}

/// # Safety
/// 핸들은 살아 있고 다른 호출이 없어야 한다. 기존 세션 대여를 먼저 끝낸다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_start(ota: *mut SpinonOta) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        let boot = ota.recovery.begin(now()?)?;
        ota.launch(boot)
    })())
}

/// # Safety
/// 핸들에 대한 다른 호출 없이 쓰기 가능한 실행 번호 포인터를 넘긴다.
/// 반환 세션은 호스트에 빌려준다. 다음 상태 변경 전에 모든 세션 호출을 마친다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_session(
    ota: *mut SpinonOta,
    attempt: *mut u64,
) -> *mut SpinonRuntimeSession {
    let (Some(ota), Some(attempt)) = (unsafe { ota.as_mut() }, unsafe { attempt.as_mut() }) else {
        return ptr::null_mut();
    };
    *attempt = ota.attempt;
    ota.session
        .as_deref_mut()
        .map_or(ptr::null_mut(), |s| ptr::from_mut(s).cast())
}

/// # Safety
/// 세션 대여를 끝내고 직렬로 호출한다. 복구 시 기존 세션은 폐기한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_observe(
    ota: *mut SpinonOta,
    attempt: u64,
    signals: u32,
) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        if signals > 4 {
            return Err(Error::Format);
        }
        if ota.ready || ota.attempt != attempt || ota.session.is_none() {
            return Err(Error::Stale);
        }
        let next = if signals == 4 {
            ota.recovery.fail(attempt, Failure::Unhealthy, now()?)?
        } else {
            match ota
                .recovery
                .observe(attempt, signals & 1 != 0, signals & 2 != 0, now()?)?
            {
                Progress::Ready => {
                    ota.ready = true;
                    return Ok(1);
                }
                Progress::Pending => return Ok(0),
                Progress::Restart(next) => *next,
            }
        };
        ota.launch(next)?;
        Ok(2)
    })())
}

type Deliver = unsafe extern "C" fn(*mut c_void, *const u8, usize) -> i32;

/// # Safety
/// 콜백은 호출 동안에만 JSON 바이트를 읽는다. 같은 핸들로 재진입할 수 없다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_flush(
    ota: *mut SpinonOta,
    send: Option<Deliver>,
    user: *mut c_void,
) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        let send = send.ok_or(Error::Format)?;
        let mut sent = 0;
        while let Some(report) = ota.recovery.report() {
            let data = serde_json::to_vec(report).map_err(|_| Error::State)?;
            if unsafe { send(user, data.as_ptr(), data.len()) } != 1 {
                break;
            }
            ota.recovery.acknowledge(report.attempt)?;
            sent += 1;
        }
        Ok(sent)
    })())
}

/// # Safety
/// 유효한 소유 핸들을 모든 대여와 호출이 끝난 뒤 한 번만 해제한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_close(ota: *mut SpinonOta) {
    if !ota.is_null() {
        drop(unsafe { Box::from_raw(ota) });
    }
}

/// # Safety
/// 유효한 핸들로만 호출하며 호출 중 상태를 변경하지 않는다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_builtin_only(ota: *const SpinonOta) -> i32 {
    unsafe { ota.as_ref() }.map_or(-1, |ota| i32::from(ota.recovery.builtin_only()))
}

type ReadPart = unsafe extern "C" fn(*mut c_void, *mut u8, usize) -> i32;

struct Body {
    callback: ReadPart,
    user: *mut c_void,
}

impl std::io::Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let capacity = buf.len().min(64 * 1024);
        // 호출자는 install_stream이 반환할 때까지 사용자 문맥과 함수를 보존한다.
        let n = unsafe { (self.callback)(self.user, buf.as_mut_ptr(), capacity) };
        if n < 0 || n as usize > capacity {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(n as usize)
    }
}

/// # Safety
/// 단독 핸들과 읽기 콜백·문맥을 반환할 때까지 유지한다. 재진입하거나 출력 포인터를
/// 보관하지 않는다. 콜백은 용량 이하만 쓰고 자체 대기 제한을 두며 EOF에서 0을 반환한다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_ota_install_stream(
    ota: *mut SpinonOta,
    read: Option<ReadPart>,
    user: *mut c_void,
    timeout_ms: u32,
) -> i32 {
    status((|| {
        let ota = unsafe { ota.as_mut() }.ok_or(Error::Format)?;
        let body = Body {
            callback: read.ok_or(Error::Format)?,
            user,
        };
        // 한도 검사보다 앞에서 읽기 콜백을 버퍼링하면 남은 용량을 넘어 미리 읽게 된다.
        ota.recovery
            .install_stream(body, Duration::from_millis(u64::from(timeout_ms)), now)?;
        Ok(0)
    })())
}
