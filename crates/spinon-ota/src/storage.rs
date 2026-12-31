mod maintenance;
#[cfg(test)]
mod tests;
#[cfg(feature = "local-publisher")]
pub(crate) use maintenance::Live;
pub use maintenance::ReclaimStats;

use crate::release::{Release, Signed, digest};
use crate::{Config, Error, Result, State};
use serde::{Deserialize, Serialize};
use spinon_graph::{Loader, MAX_MANIFEST, Prepared, Snapshot};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

// 파일 손상을 구분하기 위한 검사값이다. OTA 발행자의 서명과는 별개다.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    state: State,
    checksum: String,
}

fn checksum(state: &State) -> Result<String> {
    Ok(digest(
        &serde_json::to_vec(state).map_err(|_| Error::State)?,
    ))
}

pub(crate) struct Store {
    root: PathBuf,
    lock: File,
    owner_pid: u32,
    uncertain: bool,
}

impl Drop for Store {
    fn drop(&mut self) {
        // 같은 열린 파일의 복제본이 남아 있어도 소유자의 수명에 맞춰 잠금을 푼다.
        // 자식에 복제된 관리자는 부모의 잠금을 해제하면 안 된다.
        if self.owner_pid == std::process::id() {
            let _ = self.lock.unlock();
        }
    }
}

// 열린 파일에 건 잠금은 해당 이름이 새 파일로 대체되면 새 경로를 보호하지 못한다.
fn same_file(file: &File, path: &Path) -> Result<()> {
    let entry = fs::symlink_metadata(path).map_err(|_| Error::State)?;
    if !entry.is_file() {
        return Err(Error::State);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let held = file.metadata()?;
        if (entry.dev(), entry.ino()) != (held.dev(), held.ino()) {
            return Err(Error::State);
        }
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

fn regular(path: &Path) -> Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(Error::Format);
    }
    Ok(File::open(path)?)
}

pub(crate) fn bytes(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    regular(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;
    if data.len() > limit {
        return Err(Error::Format);
    }
    Ok(data)
}

pub(crate) fn directory(path: &Path) -> Result<()> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(Error::Format);
    }
    Ok(())
}

pub(crate) fn signed(dir: &Path) -> Result<Signed> {
    directory(dir)?;
    Ok(Signed {
        body: String::from_utf8(bytes(&dir.join("release.json"), 32768)?)
            .map_err(|_| Error::Format)?,
        signature: bytes(&dir.join("release.sig"), 64)?,
    })
}

// 앱 바이너리에서 받은 내장 기준은 쓰기 가능한 저장소에서 다시 읽지 않는다.
pub(crate) struct Embedded {
    pub body: Vec<u8>,
    pub objects: std::collections::HashMap<String, Vec<u8>>,
}

impl Embedded {
    pub fn verify(&self, config: &Config) -> Result<Snapshot> {
        let mut loader = Loader::new(config.host.clone());
        prepare(&mut loader, config, &self.body, None)?
            .load_bytes(|hex, _| {
                self.objects
                    .get(hex)
                    .cloned()
                    .ok_or_else(|| std::io::ErrorKind::NotFound.into())
            })
            .map_err(Error::Graph)?;
        let snapshot = loader.into_active().ok_or(Error::Integrity)?;
        if snapshot.object_count() != self.objects.len() {
            return Err(Error::Integrity);
        }
        Ok(snapshot)
    }
}

// 서명에 결합된 매니페스트를 앱이 실행할 수 있어야 캐시나 새 객체를 읽는다.
pub(crate) fn prepare<'a>(
    loader: &'a mut Loader,
    config: &Config,
    body: &[u8],
    id: Option<&str>,
) -> Result<Prepared<'a>> {
    let graph = loader.prepare(body).map_err(Error::Graph)?;
    if id.is_some_and(|expected| expected != graph.id()) || graph.entry(&config.feature).is_none() {
        return Err(Error::Incompatible);
    }
    Ok(graph)
}

pub(crate) fn base(config: &Config, expected: Option<&str>) -> Result<(Vec<u8>, Snapshot)> {
    load(&config.builtin, config, expected, None)
}

pub(crate) fn candidate(
    dir: &Path,
    config: &Config,
    release: &Release,
) -> Result<(Vec<u8>, Snapshot)> {
    load(
        dir,
        config,
        Some(&release.graph_sha256),
        Some(&release.snapshot_id),
    )
}

fn load(
    dir: &Path,
    config: &Config,
    expected: Option<&str>,
    id: Option<&str>,
) -> Result<(Vec<u8>, Snapshot)> {
    directory(dir)?;
    let body = bytes(&dir.join("manifest.json"), MAX_MANIFEST)?;
    let snapshot = verify(dir, config, &body, expected, id)?;
    Ok((body, snapshot))
}

fn verify(
    dir: &Path,
    config: &Config,
    body: &[u8],
    expected: Option<&str>,
    id: Option<&str>,
) -> Result<Snapshot> {
    if expected.is_some_and(|hex| digest(body) != hex) {
        return Err(Error::Integrity);
    }
    let mut loader = Loader::new(config.host.clone());
    let graph = prepare(&mut loader, config, body, id)?;
    let objects = dir.join("objects");
    directory(&objects)?;
    graph
        .load(|id| {
            let path = objects.join(id);
            if !fs::symlink_metadata(&path)?.is_file() {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            File::open(path)
        })
        .map_err(Error::Graph)?;
    loader.into_active().ok_or(Error::Integrity)
}

impl Store {
    pub fn open(config: &Config) -> Result<Self> {
        Self::open_root(config.root.clone())
    }

    pub(crate) fn open_root(root: PathBuf) -> Result<Self> {
        Self::open_store(root, true)
    }

    #[cfg(feature = "local-publisher")]
    pub(crate) fn existing(root: PathBuf) -> Result<Self> {
        Self::open_store(root, false)
    }

    fn open_store(root: PathBuf, create: bool) -> Result<Self> {
        if create {
            fs::create_dir_all(&root)?;
        }
        directory(&root)?;
        let lock = root.join("update.lock");
        match fs::symlink_metadata(&lock) {
            Ok(meta) if !meta.is_file() => return Err(Error::Format),
            Err(e) if !create || e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let lock = File::options()
            .create(create)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock)?;
        lock.try_lock().map_err(|_| Error::Busy)?;
        // 아래 디렉터리 검사에서 실패하는 경우에도 잠금 해제 절차가 같다.
        let store = Self {
            root,
            lock,
            owner_pid: std::process::id(),
            uncertain: false,
        };
        for name in ["objects", "graphs"] {
            let path = store.root.join(name);
            if create {
                fs::create_dir_all(&path)?;
            }
            directory(&path)?;
        }
        Ok(store)
    }

    pub(crate) fn require_owner(&self) -> Result<()> {
        if self.uncertain || self.owner_pid != std::process::id() {
            return Err(Error::State);
        }
        directory(&self.root)?;
        same_file(&self.lock, &self.root.join("update.lock"))
    }

    pub(crate) fn initialized(&self) -> Result<bool> {
        let path = self.root.join("initialized");
        match bytes(&path, 1) {
            Ok(data) if data == b"1" => Ok(true),
            Err(Error::Io(std::io::ErrorKind::NotFound)) => Ok(false),
            _ => Err(Error::State),
        }
    }

    pub fn read(&self) -> Result<Option<State>> {
        self.require_owner()?;
        self.read_record(self.initialized()?)
    }

    fn read_record(&self, initialized: bool) -> Result<Option<State>> {
        let path = self.root.join("state.json");
        let body = match bytes(&path, MAX_MANIFEST) {
            Ok(data) => data,
            Err(Error::Io(std::io::ErrorKind::NotFound)) if !initialized => return Ok(None),
            Err(Error::Io(std::io::ErrorKind::NotFound) | Error::Format) => {
                return Err(Error::State);
            }
            Err(error) => return Err(error),
        };
        let record: Record = serde_json::from_slice(&body).map_err(|_| Error::State)?;
        if record.checksum != checksum(&record.state)? {
            return Err(Error::State);
        }
        Ok(Some(record.state))
    }

    // 첫 저장에 실패한 경우 상태 파일만 있고 초기화 표시는 아직 없을 수 있다.
    // 기존 핸들로 쓰거나 정리할 때는 두 파일을 모두 확인한다.
    fn confirm_record(&self, expected: Option<&State>) -> Result<()> {
        let initialized = self.initialized()?;
        if initialized != expected.is_some() || self.read_record(initialized)?.as_ref() != expected
        {
            return Err(Error::State);
        }
        Ok(())
    }

    // 잠금을 소유한 동안만 쓴다. 임시 파일 동기화가 오래 걸릴 수 있으므로 교체 직전에도 확인한다.
    pub(crate) fn replace_if(
        &mut self,
        path: &Path,
        data: &[u8],
        mut confirm: impl FnMut(&Self) -> Result<()>,
    ) -> Result<()> {
        self.require_owner()?;
        confirm(self)?;
        let dir = path.parent().ok_or(Error::State)?;
        directory(dir)?;
        let tmp = dir.join(".pending");
        match fs::symlink_metadata(&tmp) {
            Ok(entry) if entry.file_type().is_symlink() => return Err(Error::State),
            Ok(_) => fs::remove_file(&tmp)?,
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let mut f = File::create_new(&tmp)?;
        let mut install = || -> Result<()> {
            f.write_all(data)?;
            f.sync_all()?;
            self.require_owner()?;
            confirm(self)?;
            directory(dir)?;
            same_file(&f, &tmp)?;
            fs::rename(&tmp, path)?;
            Ok(())
        };
        if let Err(error) = install() {
            if self.require_owner().is_ok() && same_file(&f, &tmp).is_ok() {
                let _ = fs::remove_file(&tmp);
            }
            return Err(error);
        }
        self.uncertain = true;
        File::open(dir)?.sync_all()?;
        self.uncertain = false;
        Ok(())
    }

    pub fn save(&mut self, expected: Option<&State>, next: &State) -> Result<()> {
        self.save_if(next, |store| store.confirm_record(expected))
    }

    pub(crate) fn save_install(
        &mut self,
        current: &State,
        next: &State,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        self.save_if(next, |store| {
            check()?;
            store.require_current(current)
        })
    }

    fn save_if(&mut self, next: &State, confirm: impl FnMut(&Self) -> Result<()>) -> Result<()> {
        self.replace_if(&self.root.join("state.json"), &Self::record(next)?, confirm)
    }

    fn record(state: &State) -> Result<Vec<u8>> {
        let data = serde_json::to_vec(&Record {
            state: state.clone(),
            checksum: checksum(state)?,
        })
        .map_err(|_| Error::State)?;
        if data.len() > MAX_MANIFEST {
            return Err(Error::State);
        }
        Ok(data)
    }

    pub fn initialize(&mut self) -> Result<()> {
        let marker = self.root.join("initialized");
        if !self.initialized()? {
            self.replace_if(&marker, b"1", |store| {
                if store.initialized()? {
                    return Err(Error::State);
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    #[cfg(feature = "local-publisher")]
    pub fn persist(&mut self, graph: &Snapshot, body: &[u8]) -> Result<usize> {
        self.write_missing(graph, body, None, || Ok(()))
    }

    pub fn snapshot(&self, config: &Config, signed: &Signed) -> Result<Snapshot> {
        let release = signed.verify(config)?;
        self.stored_graph(config, &release.graph_sha256, &release.snapshot_id)
    }

    pub(crate) fn stored_graph(&self, config: &Config, hash: &str, id: &str) -> Result<Snapshot> {
        if hash.len() != 64
            || !hash
                .bytes()
                .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
        {
            return Err(Error::Format);
        }
        let body = bytes(&self.root.join("graphs").join(hash), MAX_MANIFEST)?;
        verify(&self.root, config, &body, Some(hash), Some(id))
    }
}
