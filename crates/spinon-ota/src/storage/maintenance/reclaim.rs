//! 정리 목록에 올린 파일과 삭제할 파일이 같은지 확인한다.
use super::{Live, ReclaimStats, Store, directory};
use crate::release::hex_digest;
use crate::{Error, Result};
use sha2::{Digest, Sha256};
use spinon_graph::{MAX_MANIFEST, MAX_OBJECT};
use std::collections::HashSet;
use std::fs::{self, File, Metadata};
use std::io::Read;
use std::path::PathBuf;

struct Candidate {
    name: String,
    original: Metadata,
}

struct Batch {
    path: PathBuf,
    dir: File,
    files: Vec<Candidate>,
}

#[cfg(unix)]
fn same_node(a: &Metadata, b: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (a.dev(), a.ino()) == (b.dev(), b.ino())
}

#[cfg(not(unix))]
fn same_node(a: &Metadata, b: &Metadata) -> bool {
    a.file_type() == b.file_type() && a.created().ok() == b.created().ok()
}

impl Candidate {
    fn check(&self, current: &Metadata) -> Result<()> {
        if !current.is_file()
            || self.original.len() != current.len()
            || !same_node(&self.original, current)
            || self.original.modified().ok() != current.modified().ok()
        {
            return Err(Error::State);
        }
        Ok(())
    }

    // 정리할 때는 객체 전체를 메모리에 보관할 필요가 없다.
    fn matches(&self, file: &mut File) -> Result<bool> {
        self.check(&file.metadata()?)?;
        let mut remaining = self.original.len();
        let mut hash = Sha256::new();
        let mut block = [0; 16384];
        while remaining > 0 {
            let n = remaining.min(block.len() as u64) as usize;
            file.read_exact(&mut block[..n])?;
            hash.update(&block[..n]);
            remaining -= n as u64;
        }
        self.check(&file.metadata()?)?;
        Ok(hex_digest(&hash.finalize()) == self.name)
    }
}

impl Batch {
    fn collect(path: PathBuf, live: &HashSet<String>, limit: u64) -> Result<Self> {
        directory(&path)?;
        let dir = File::open(&path)?;
        let mut batch = Self {
            path,
            dir,
            files: Vec::new(),
        };
        batch.check_directory()?;
        for entry in fs::read_dir(&batch.path)? {
            let entry = entry?;
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if name.len() != 64
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                || live.contains(&name)
                || !entry.file_type()?.is_file()
            {
                continue;
            }
            let original = entry.metadata()?;
            if !original.is_file() || original.len() > limit {
                continue;
            }
            let candidate = Candidate { name, original };
            if candidate.matches(&mut batch.open(&candidate)?)? {
                batch.files.push(candidate);
            }
        }
        Ok(batch)
    }

    fn check_directory(&self) -> Result<()> {
        let current = fs::symlink_metadata(&self.path).map_err(|_| Error::State)?;
        if !current.is_dir() || !same_node(&self.dir.metadata()?, &current) {
            return Err(Error::State);
        }
        Ok(())
    }

    fn check_path(&self, candidate: &Candidate) -> Result<()> {
        let current =
            fs::symlink_metadata(self.path.join(&candidate.name)).map_err(|_| Error::State)?;
        candidate.check(&current)
    }

    #[cfg(unix)]
    fn open(&self, candidate: &Candidate) -> Result<File> {
        use rustix::fs::{Mode, OFlags, openat};
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        Ok(
            openat(&self.dir, candidate.name.as_str(), flags, Mode::empty())
                .map_err(std::io::Error::from)?
                .into(),
        )
    }

    #[cfg(not(unix))]
    fn open(&self, candidate: &Candidate) -> Result<File> {
        self.check_path(candidate)?;
        Ok(File::open(self.path.join(&candidate.name))?)
    }

    fn remove(&self, store: &Store) -> Result<()> {
        for candidate in &self.files {
            let mut file = self.open(candidate)?;
            if !candidate.matches(&mut file)? {
                return Err(Error::State);
            }
            store.require_owner()?;
            self.check_directory()?;
            self.check_path(candidate)?;
            // Unix에서는 검사한 디렉터리 핸들을 기준으로 한 단계 아래 이름만 지운다.
            #[cfg(unix)]
            rustix::fs::unlinkat(
                &self.dir,
                candidate.name.as_str(),
                rustix::fs::AtFlags::empty(),
            )
            .map_err(std::io::Error::from)?;
            #[cfg(not(unix))]
            fs::remove_file(self.path.join(&candidate.name))?;
        }
        self.dir.sync_all()?;
        Ok(())
    }
}

impl Live {
    pub(crate) fn reclaim(
        &self,
        store: &Store,
        apply: bool,
        mut confirm: impl FnMut() -> Result<()>,
    ) -> Result<ReclaimStats> {
        let graphs = Batch::collect(store.root.join("graphs"), &self.graphs, MAX_MANIFEST as u64)?;
        let objects = Batch::collect(store.root.join("objects"), &self.objects, MAX_OBJECT)?;
        let mut stats = ReclaimStats {
            graphs: graphs.files.len() as u64,
            objects: objects.files.len() as u64,
            ..Default::default()
        };
        confirm()?;
        for batch in [&graphs, &objects] {
            batch.check_directory()?;
            for candidate in &batch.files {
                batch.check_path(candidate)?;
                stats.logical_bytes = stats
                    .logical_bytes
                    .checked_add(candidate.original.len())
                    .ok_or(Error::State)?;
            }
        }
        if apply {
            if !graphs.files.is_empty() {
                graphs.remove(store)?;
            }
            if !objects.files.is_empty() {
                if !graphs.files.is_empty() {
                    confirm()?;
                }
                objects.remove(store)?;
            }
        }
        Ok(stats)
    }
}
