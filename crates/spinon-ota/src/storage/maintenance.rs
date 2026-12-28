//! 앱 전용 저장소 잠금을 소유하는 동안에만 용량을 계산하고 참조에서 벗어난 파일을 정리한다.
use super::{Store, bytes, digest, directory, load};
use crate::{Error, Recovery, Result, State};
use spinon_graph::{MAX_MANIFEST, MAX_OBJECT, Snapshot};
use std::collections::HashSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub(super) struct Budget {
    block: u64,
    remaining: u64,
}

impl Budget {
    fn new(block: u64, available: u64, limit: u64) -> Result<Self> {
        if block == 0 {
            return Err(Error::State);
        }
        let bytes = block.checked_mul(available).ok_or(Error::State)?;
        // 다음 부팅·복구 때 상태 파일을 한 번 더 교체할 여유를 디스크에 남긴다.
        let remaining = bytes
            .checked_sub(MAX_MANIFEST as u64)
            .ok_or(Error::InsufficientSpace)?;
        Ok(Self {
            block,
            remaining: remaining.min(limit),
        })
    }

    #[cfg(unix)]
    fn read(root: &Path, limit: u64) -> Result<Self> {
        let stat = rustix::fs::fstatvfs(File::open(root)?).map_err(std::io::Error::from)?;
        Self::new(stat.f_frsize, stat.f_bavail, limit)
    }

    #[cfg(not(unix))]
    fn read(_: &Path, _: u64) -> Result<Self> {
        Err(Error::Io(std::io::ErrorKind::Unsupported))
    }

    fn charge(&mut self, len: usize) -> Result<()> {
        let cost = (len as u64)
            .max(1)
            .div_ceil(self.block)
            .checked_mul(self.block)
            .ok_or(Error::InsufficientSpace)?;
        self.remaining = self
            .remaining
            .checked_sub(cost)
            .ok_or(Error::InsufficientSpace)?;
        Ok(())
    }
}

impl Store {
    pub(crate) fn require_current(&self, state: &State) -> Result<()> {
        directory(&self.root)?;
        directory(&self.root.join("objects"))?;
        directory(&self.root.join("graphs"))?;
        if self.uncertain || self.read()?.as_ref() != Some(state) {
            return Err(Error::State);
        }
        Ok(())
    }

    pub(crate) fn stage(
        &mut self,
        graph: &Snapshot,
        body: &[u8],
        next: &State,
        limit: u64,
    ) -> Result<()> {
        let mut budget = Budget::read(&self.root, limit)?;
        budget.charge(Self::record(next)?.len())?;
        self.write_missing(graph, body, Some(budget))?;
        Ok(())
    }

    pub(super) fn write_missing(
        &mut self,
        graph: &Snapshot,
        body: &[u8],
        mut budget: Option<Budget>,
    ) -> Result<usize> {
        let objects = self.root.join("objects");
        let graphs = self.root.join("graphs");
        directory(&objects)?;
        directory(&graphs)?;
        let mut pending = Vec::new();
        let mut written = 0;
        let files = graph
            .objects()
            .map(|(id, data)| (objects.join(&id[7..]), data, true))
            .chain([(graphs.join(digest(body)), body, false)]);
        for (path, data, object) in files {
            match fs::symlink_metadata(&path) {
                Ok(meta) if !meta.is_file() => return Err(Error::Format),
                Ok(meta)
                    if meta.len() == data.len() as u64 && bytes(&path, data.len())? == data =>
                {
                    continue;
                }
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
            if let Some(b) = &mut budget {
                b.charge(data.len())?;
            }
            pending.push((path, data));
            written += usize::from(object);
        }
        for (path, data) in pending {
            self.replace(&path, data)?;
        }
        Ok(written)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReclaimStats {
    pub graphs: u64,
    pub objects: u64,
    pub logical_bytes: u64,
}

#[derive(Default)]
pub(crate) struct Live {
    graphs: HashSet<String>,
    objects: HashSet<String>,
}

impl Live {
    pub(crate) fn keep(&mut self, hash: String, graph: Snapshot) {
        self.graphs.insert(hash);
        self.objects
            .extend(graph.objects().map(|(id, _)| id[7..].to_owned()));
    }
}

fn unreferenced(
    dir: &Path,
    protected: &HashSet<String>,
    limit: usize,
) -> Result<Vec<(PathBuf, u64)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.len() != 64
            || !name
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            || protected.contains(&name)
            || !entry.file_type()?.is_file()
        {
            continue;
        }
        let path = entry.path();
        let len = entry.metadata()?.len();
        if len <= limit as u64 && digest(&bytes(&path, limit)?) == name {
            files.push((path, len));
        }
    }
    Ok(files)
}

impl Recovery {
    /// 현재 핸들에서 후보 한 건을 새로 기록할 수 있는 최대 바이트 수다.
    pub fn set_staging_limit(&mut self, bytes: u64) {
        self.staging_limit = bytes;
    }

    fn live_files(&self) -> Result<Live> {
        let mut live = Live::default();
        let (_, builtin) = load(
            &self.config.builtin,
            &self.config.host,
            Some(&self.builtin_hash),
        )?;
        live.keep(self.builtin_hash.clone(), builtin);
        if let Some(active) = &self.state.active {
            let release = active.verify(&self.config)?;
            live.keep(
                release.graph_sha256,
                self.store.snapshot(&self.config, active)?,
            );
            if let Some(previous) = &self.state.previous {
                let base = previous.verify(&self.config)?;
                if base.graph_sha256 != release.base_sha256 || base.sequence >= release.sequence {
                    return Err(Error::State);
                }
                live.keep(
                    base.graph_sha256,
                    self.store.snapshot(&self.config, previous)?,
                );
            }
        }
        Ok(live)
    }

    /// 내장·활성·시험·직전 복구 그래프 어디에도 속하지 않는 확인된 파일만 집계한다.
    /// 실행 시에는 같은 잠금을 유지한 채 목록을 다시 구하고 삭제한다.
    pub fn reclaim(&mut self, apply: bool) -> Result<ReclaimStats> {
        if self.builtin_only {
            return Err(Error::State);
        }
        if self.running.is_some() || self.state.starting {
            return Err(Error::Busy);
        }
        self.store.require_current(&self.state)?;
        let live = self.live_files()?;
        live.reclaim(&self.store.root, apply, || {
            self.store.require_current(&self.state)
        })
    }
}

impl Live {
    pub(crate) fn reclaim(
        &self,
        root: &Path,
        apply: bool,
        confirm: impl FnOnce() -> Result<()>,
    ) -> Result<ReclaimStats> {
        let graphs = root.join("graphs");
        let objects = root.join("objects");
        let old_graphs = unreferenced(&graphs, &self.graphs, MAX_MANIFEST)?;
        let old_objects = unreferenced(&objects, &self.objects, MAX_OBJECT as usize)?;
        let mut stats = ReclaimStats {
            graphs: old_graphs.len() as u64,
            objects: old_objects.len() as u64,
            ..Default::default()
        };
        for (_, size) in old_graphs.iter().chain(&old_objects) {
            stats.logical_bytes = stats.logical_bytes.checked_add(*size).ok_or(Error::State)?;
        }
        if apply {
            confirm()?;
            for (dir, files) in [(graphs, old_graphs), (objects, old_objects)] {
                if files.is_empty() {
                    continue;
                }
                for (path, _) in files {
                    fs::remove_file(path)?;
                }
                File::open(dir)?.sync_all()?;
            }
        }
        Ok(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_rounds_each_file_and_preserves_recovery_space() {
        for limit in [12288, u64::MAX] {
            let mut budget = Budget::new(4096, 1027, limit).unwrap();
            budget.charge(0).unwrap();
            budget.charge(4097).unwrap();
            assert_eq!(budget.charge(1), Err(Error::InsufficientSpace));
        }
        let mut b = Budget::new(4096, 1027, 12287).unwrap();
        b.charge(1).unwrap();
        assert_eq!(b.charge(4097), Err(Error::InsufficientSpace));
        assert!(matches!(
            Budget::new(4096, 1023, u64::MAX),
            Err(Error::InsufficientSpace)
        ));
        assert!(matches!(Budget::new(4096, u64::MAX, 0), Err(Error::State)));
        assert!(matches!(Budget::new(0, 1, 1), Err(Error::State)));
    }
}
