//! 앱 전용 저장소에서 서명된 업데이트의 시작과 복구를 관리한다.
#[cfg(feature = "local-publisher")]
pub mod publisher;
mod release;
mod storage;
pub mod transfer;

use release::{Release, Signed, digest};
use serde::{Deserialize, Serialize};
use spinon_graph::{Host, Snapshot};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
pub use storage::ReclaimStats;
use storage::Store;

pub struct Config {
    pub root: PathBuf,
    pub builtin: PathBuf,
    pub host: Host,
    pub feature: String,
    pub channel: String,
    pub data_version: String,
    pub key_id: String,
    pub public_key: [u8; 32],
    pub timeout: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Busy,
    Format,
    Signature,
    Replay,
    Incompatible,
    Integrity,
    Expired,
    InsufficientSpace,
    State,
    Stale,
    BuiltinFailed,
    Io(std::io::ErrorKind),
    Graph(spinon_graph::Error),
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
                Self::InsufficientSpace
            }
            kind => Self::Io(kind),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    Javascript,
    Timeout,
    Interrupted,
    Unhealthy,
    InvalidFiles,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Report {
    pub attempt: u64,
    pub snapshot_id: String,
    pub reason: Failure,
    pub fallback: String,
    pub high_water: u64,
}

#[derive(Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct State {
    version: u32,
    scope: String,
    active: Option<Signed>,
    previous: Option<Signed>,
    trial: bool,
    starting: bool,
    attempt: u64,
    high_water: u64,
    blocked: Vec<String>,
    reports: VecDeque<Report>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Source {
    Builtin,
    Trial,
    Current,
    Restored,
}

pub struct Boot {
    pub snapshot: Snapshot,
    pub attempt: u64,
    pub source: Source,
}

struct Running {
    attempt: u64,
    started: Instant,
    rendered: bool,
    core_ready: bool,
}

pub struct Recovery {
    config: Config,
    store: Store,
    state: State,
    embedded: Option<storage::Embedded>,
    builtin_hash: String,
    builtin_id: String,
    running: Option<Running>,
    builtin_only: bool,
    staging_limit: u64,
}

impl Recovery {
    /// 각 배포 대상 전용의 앱 영속 디렉터리를 세션 수명 동안 독점한다.
    pub fn open(config: Config) -> Result<Self> {
        Self::open_inner(config, false, None)
    }

    /// 순번 기록을 신뢰할 수 없으면 저장소를 초기화하지 않고 내장 버전만 실행한다.
    pub fn open_or_builtin(config: Config) -> Result<Self> {
        Self::open_inner(config, true, None)
    }

    /// 바이너리에 고정된 매니페스트 원본과 소문자 16진수 해시별 바이트를 사용한다.
    pub fn open_embedded(
        config: Config,
        body: Vec<u8>,
        objects: std::collections::HashMap<String, Vec<u8>>,
    ) -> Result<Self> {
        Self::open_inner(config, true, Some(storage::Embedded { body, objects }))
    }

    fn builtin(&self) -> Result<Snapshot> {
        match &self.embedded {
            Some(embedded) => embedded.verify(&self.config.host),
            None => Ok(storage::load(
                &self.config.builtin,
                &self.config.host,
                Some(&self.builtin_hash),
            )?
            .1),
        }
    }

    pub fn builtin_only(&self) -> bool {
        self.builtin_only
    }

    fn open_inner(
        config: Config,
        fallback: bool,
        embedded: Option<storage::Embedded>,
    ) -> Result<Self> {
        if config.timeout.is_zero()
            || config.timeout > Duration::from_secs(300)
            || [
                &config.channel,
                &config.data_version,
                &config.key_id,
                &config.feature,
            ]
            .iter()
            .any(|s| {
                s.is_empty()
                    || s.len() > 4096
                    || s.trim() != s.as_str()
                    || s.chars().any(char::is_control)
            })
        {
            return Err(Error::Format);
        }
        let (builtin_hash, graph) = match &embedded {
            Some(bundle) => (digest(&bundle.body), bundle.verify(&config.host)?),
            None => {
                let (body, graph) = storage::load(&config.builtin, &config.host, None)?;
                (digest(&body), graph)
            }
        };
        if graph.entry(&config.feature).is_none() {
            return Err(Error::Incompatible);
        }
        let builtin_id = graph.id().to_owned();
        let host = &config.host;
        let scope = digest(
            &serde_json::to_vec(&[
                &host.application_id,
                &host.platform,
                &host.architecture,
                &host.runtime_id,
                &config.channel,
                &config.data_version,
                &config.feature,
                &config.key_id,
                &digest(&config.public_key),
                &builtin_hash,
            ])
            .map_err(|_| Error::State)?,
        );
        let mut store = Store::open(&config)?;
        let read = || -> Result<State> {
            let state = match store.read()? {
                Some(state) if state.version == 1 && state.scope == scope => state,
                Some(_) => return Err(Error::Incompatible),
                None => {
                    let first = State {
                        version: 1,
                        scope,
                        ..Default::default()
                    };
                    store.save(&first)?;
                    first
                }
            };
            if let Some(active) = &state.active {
                let release = active.verify(&config)?;
                if release.sequence > state.high_water
                    || state.blocked.contains(&release.snapshot_id)
                {
                    return Err(Error::State);
                }
            } else if state.starting || state.trial || state.previous.is_some() {
                return Err(Error::State);
            }
            store.initialize()?;
            Ok(state)
        };
        let (state, builtin_only) = match read() {
            Ok(s) => (s, false),
            Err(_) if fallback => (State::default(), true),
            Err(e) => return Err(e),
        };
        Ok(Self {
            config,
            store,
            state,
            embedded,
            builtin_hash,
            builtin_id,
            running: None,
            builtin_only,
            staging_limit: u64::MAX,
        })
    }

    fn commit(&mut self, next: State) -> Result<()> {
        if !self.builtin_only {
            self.store.save(&next)?;
        }
        self.state = next;
        Ok(())
    }

    /// 승인과 이전 버전의 연결을 먼저 확인하고, 저장된 바이트까지 읽은 뒤에만 시험 실행을 예약한다.
    pub fn install(&mut self, directory: &Path, now: u64) -> Result<()> {
        self.installable()?;
        let signed = storage::signed(directory)?;
        let release = signed.verify(&self.config)?;
        self.check_candidate(&release, now)?;
        if let Some(active) = &self.state.active {
            self.store.snapshot(&self.config, active)?;
        }
        let (body, snapshot) =
            storage::load(directory, &self.config.host, Some(&release.graph_sha256))?;
        self.activate(signed, &release, &body, snapshot, || Ok(now))
    }

    fn installable(&self) -> Result<()> {
        if self.builtin_only {
            return Err(Error::State);
        }
        if self.running.is_some() || self.state.starting || self.state.trial {
            return Err(Error::Busy);
        }
        Ok(())
    }

    fn check_candidate(&self, release: &Release, now: u64) -> Result<()> {
        self.installable()?;
        if release.sequence <= self.state.high_water
            || self.state.blocked.contains(&release.snapshot_id)
        {
            return Err(Error::Replay);
        }
        if release.rollback_expires_at <= now {
            return Err(Error::Expired);
        }
        if self.state.blocked.len() >= 256 {
            return Err(Error::State);
        }
        let base = match &self.state.active {
            Some(active) => {
                let previous = active.verify(&self.config)?;
                if previous.snapshot_id == release.snapshot_id {
                    return Err(Error::Replay);
                }
                previous.graph_sha256
            }
            None => self.builtin_hash.clone(),
        };
        if release.base_sha256 != base || release.snapshot_id == self.builtin_id {
            return Err(Error::Incompatible);
        }
        Ok(())
    }

    fn activate(
        &mut self,
        signed: Signed,
        release: &Release,
        body: &[u8],
        snapshot: Snapshot,
        mut clock: impl FnMut() -> Result<u64>,
    ) -> Result<()> {
        self.check_candidate(release, clock()?)?;
        if snapshot.id() != release.snapshot_id || snapshot.entry(&self.config.feature).is_none() {
            return Err(Error::Incompatible);
        }
        let mut next = self.state.clone();
        next.previous = next.active.replace(signed);
        next.trial = true;
        next.high_water = release.sequence;
        self.store.require_current(&self.state)?;
        self.store
            .stage(&snapshot, body, &next, self.staging_limit)?;
        drop(snapshot);
        self.store
            .snapshot(&self.config, next.active.as_ref().ok_or(Error::State)?)?;
        self.check_candidate(release, clock()?)?;
        self.store.require_current(&self.state)?;
        self.commit(next)
    }

    /// 미완료 상태는 지난 프로세스가 첫 실행을 마치지 못한 흔적이다.
    pub fn begin(&mut self, now: u64) -> Result<Boot> {
        if self.running.is_some() {
            return Err(Error::Busy);
        }
        if self.state.starting {
            self.reject(Failure::Interrupted, now)?;
        }
        loop {
            let source = match &self.state.active {
                None => Source::Builtin,
                Some(_) if self.state.trial => Source::Trial,
                Some(active) if active.verify(&self.config)?.sequence < self.state.high_water => {
                    Source::Restored
                }
                Some(_) => Source::Current,
            };
            let mut next = self.state.clone();
            next.attempt = next.attempt.checked_add(1).ok_or(Error::State)?;
            next.starting = next.active.is_some();
            self.commit(next)?;
            let snapshot = match &self.state.active {
                Some(active) => match self.store.snapshot(&self.config, active) {
                    Ok(graph) => graph,
                    Err(_) => {
                        self.reject(Failure::InvalidFiles, now)?;
                        continue;
                    }
                },
                None => self.builtin()?,
            };
            let attempt = self.state.attempt;
            self.running = Some(Running {
                attempt,
                started: Instant::now(),
                rendered: false,
                core_ready: false,
            });
            return Ok(Boot {
                snapshot,
                attempt,
                source,
            });
        }
    }

    fn check(&self, attempt: u64) -> Result<&Running> {
        self.running
            .as_ref()
            .filter(|r| r.attempt == attempt)
            .ok_or(Error::Stale)
    }

    /// 호스트의 프레임 표시와 필수 기능 성공을 별도로 누적한다. 시간 초과 시 새 세션이 필요하다.
    pub fn observe(
        &mut self,
        attempt: u64,
        rendered: bool,
        core_ready: bool,
        now: u64,
    ) -> Result<Progress> {
        if self.check(attempt)?.started.elapsed() >= self.config.timeout {
            return self
                .fail(attempt, Failure::Timeout, now)
                .map(Box::new)
                .map(Progress::Restart);
        }
        self.signals(rendered, core_ready)
    }

    /// 이미 제출된 GPU 장면을 확인한다. 지연된 경우 복구 버전의 시작은 다음 실행까지 미룬다.
    pub fn presented(&mut self, attempt: u64, core_ready: bool, now: u64) -> Result<bool> {
        if self.check(attempt)?.started.elapsed() >= self.config.timeout {
            self.stop(attempt, Failure::Timeout, now)?;
            return Ok(false);
        }
        Ok(matches!(self.signals(true, core_ready)?, Progress::Ready))
    }

    fn signals(&mut self, rendered: bool, core_ready: bool) -> Result<Progress> {
        let run = self.running.as_mut().ok_or(Error::Stale)?;
        run.rendered |= rendered;
        run.core_ready |= core_ready;
        if !run.rendered || !run.core_ready {
            return Ok(Progress::Pending);
        }
        let mut next = self.state.clone();
        next.starting = false;
        next.trial = false;
        self.commit(next)?;
        self.running = None;
        Ok(Progress::Ready)
    }

    pub fn fail(&mut self, attempt: u64, reason: Failure, now: u64) -> Result<Boot> {
        self.stop(attempt, reason, now)?;
        self.begin(now)
    }

    fn stop(&mut self, attempt: u64, reason: Failure, now: u64) -> Result<()> {
        self.check(attempt)?;
        if self.state.active.is_none() {
            self.running = None;
            return Err(Error::BuiltinFailed);
        }
        self.reject(reason, now)?;
        self.running = None;
        Ok(())
    }

    fn reject(&mut self, reason: Failure, now: u64) -> Result<()> {
        let mut next = self.state.clone();
        let active = next.active.take().ok_or(Error::BuiltinFailed)?;
        let failed = active.verify(&self.config)?;
        let mut fallback = self.builtin_id.clone();
        // 1회용 승인이다. 복구 후 이전 승인 체인을 따라 더 오래된 OTA로 이동하지 않는다.
        if let Some(previous) = next.previous.take()
            && failed.sequence == next.high_water
            && failed.rollback_sequence > next.high_water
            && now < failed.rollback_expires_at
            && let Ok(base) = previous.verify(&self.config)
            && base.graph_sha256 == failed.base_sha256
            && base.sequence < failed.sequence
            && !next.blocked.contains(&base.snapshot_id)
        {
            next.high_water = failed.rollback_sequence;
            next.active = Some(previous);
            fallback = base.snapshot_id;
        }
        next.blocked.push(failed.snapshot_id.clone());
        next.trial = false;
        next.starting = false;
        next.reports.push_back(Report {
            attempt: next.attempt,
            snapshot_id: failed.snapshot_id,
            reason,
            fallback,
            high_water: next.high_water,
        });
        self.commit(next)
    }

    pub fn high_water(&self) -> u64 {
        self.state.high_water
    }
    pub fn report(&self) -> Option<&Report> {
        self.state.reports.front()
    }
    /// 전송 계층이 수신 확인을 반환한 첫 항목만 지운다.
    pub fn acknowledge(&mut self, attempt: u64) -> Result<()> {
        if self.report().map(|r| r.attempt) != Some(attempt) {
            return Err(Error::Stale);
        }
        let mut next = self.state.clone();
        next.reports.pop_front();
        self.commit(next)
    }
}

pub enum Progress {
    Pending,
    Ready,
    Restart(Box<Boot>),
}
