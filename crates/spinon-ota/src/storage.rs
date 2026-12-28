mod maintenance;
#[cfg(feature = "local-publisher")]
pub(crate) use maintenance::Live;
pub use maintenance::ReclaimStats;

use crate::release::{Signed, digest};
use crate::{Config, Error, Result, State};
use serde::{Deserialize, Serialize};
use spinon_graph::{Host, Loader, MAX_MANIFEST, Snapshot};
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
    _lock: File,
    uncertain: bool,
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
    pub fn verify(&self, host: &Host) -> Result<Snapshot> {
        let mut loader = Loader::new(host.clone());
        loader
            .load_bytes(&self.body, |hex, _| {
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

pub(crate) fn load(dir: &Path, host: &Host, expected: Option<&str>) -> Result<(Vec<u8>, Snapshot)> {
    directory(dir)?;
    let body = bytes(&dir.join("manifest.json"), MAX_MANIFEST)?;
    let snapshot = verify(dir, host, &body, expected)?;
    Ok((body, snapshot))
}

fn verify(dir: &Path, host: &Host, body: &[u8], expected: Option<&str>) -> Result<Snapshot> {
    if expected.is_some_and(|hex| digest(body) != hex) {
        return Err(Error::Integrity);
    }
    let objects = dir.join("objects");
    directory(&objects)?;
    let mut loader = Loader::new(host.clone());
    loader
        .load(body, |id| {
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
        for name in ["objects", "graphs"] {
            let path = root.join(name);
            if create {
                fs::create_dir_all(&path)?;
            }
            directory(&path)?;
        }
        Ok(Self {
            root,
            _lock: lock,
            uncertain: false,
        })
    }

    pub fn read(&self) -> Result<Option<State>> {
        let path = self.root.join("state.json");
        if !path.try_exists()? {
            if self.root.join("initialized").try_exists()? {
                return Err(Error::State);
            }
            return Ok(None);
        }
        let body = bytes(&path, MAX_MANIFEST)?;
        let record: Record = serde_json::from_slice(&body).map_err(|_| Error::State)?;
        if record.checksum != checksum(&record.state)? {
            return Err(Error::State);
        }
        Ok(Some(record.state))
    }

    // 같은 디렉터리에서 파일을 교체하고 이름까지 동기화한다. 교체 후 동기화가 실패하면 다시 열어야 한다.
    pub(crate) fn replace(&mut self, path: &Path, data: &[u8]) -> Result<()> {
        if self.uncertain {
            return Err(Error::State);
        }
        let dir = path.parent().ok_or(Error::State)?;
        directory(dir)?;
        let tmp = dir.join(".pending");
        match fs::remove_file(&tmp) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        let mut f = File::create_new(&tmp)?;
        let install = || -> std::io::Result<()> {
            f.write_all(data)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, path)
        };
        if let Err(error) = install() {
            let _ = fs::remove_file(&tmp);
            return Err(error.into());
        }
        self.uncertain = true;
        File::open(dir)?.sync_all()?;
        self.uncertain = false;
        Ok(())
    }

    pub fn save(&mut self, state: &State) -> Result<()> {
        let data = Self::record(state)?;
        self.replace(&self.root.join("state.json"), &data)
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
        if !marker.try_exists()? {
            self.replace(&marker, b"1")?;
        }
        Ok(())
    }

    #[cfg(feature = "local-publisher")]
    pub fn persist(&mut self, graph: &Snapshot, body: &[u8]) -> Result<usize> {
        self.write_missing(graph, body, None)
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
        let graph = verify(&self.root, &config.host, &body, Some(hash))?;
        if graph.id() != id || graph.entry(&config.feature).is_none() {
            return Err(Error::Incompatible);
        }
        Ok(graph)
    }
}
