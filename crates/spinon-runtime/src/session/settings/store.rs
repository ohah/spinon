use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const LIMIT: usize = 1_048_576;
const VALUE_LIMIT: usize = 65_536;
const MAX_NAMES: usize = 256;
const PHYSICAL_LIMIT: u64 = 7 * 1024 * 1024;
type Row = (String, String, String);
type Record = (u32, Vec<Row>);
type Outcome = Result<Option<String>, &'static str>;

pub(in crate::session) struct Store {
    path: PathBuf,
}

fn valid_name(name: &str) -> bool {
    (1..=256).contains(&name.len())
}

fn within_quota(rows: &[Row]) -> bool {
    rows.len() <= MAX_NAMES
        && rows
            .iter()
            .map(|(u, k, v)| u.len() + k.len() + v.len())
            .sum::<usize>()
            <= LIMIT
}

fn open_file(path: &Path, exclusive: bool) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(!exclusive).create_new(exclusive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
}

impl Store {
    pub(super) fn new(directory: &Path, id: &str) -> Option<Self> {
        if !directory.is_absolute()
            || !(1..=64).contains(&id.len())
            || !id.as_bytes()[0].is_ascii_lowercase()
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
        {
            return None;
        }
        Some(Self {
            path: directory.join(format!("spinon-settings-{id}.json")),
        })
    }

    fn read(&self) -> Result<Vec<Row>, &'static str> {
        let meta = match self.path.symlink_metadata() {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err("UnknownError"),
        };
        if !meta.is_file() || meta.len() > PHYSICAL_LIMIT {
            return Err("DataError");
        }
        let mut data = Vec::new();
        File::open(&self.path)
            .and_then(|f| f.take(PHYSICAL_LIMIT + 1).read_to_end(&mut data))
            .map_err(|_| "UnknownError")?;
        if data.len() as u64 > PHYSICAL_LIMIT {
            return Err("DataError");
        }
        let (version, rows): Record = serde_json::from_slice(&data).map_err(|_| "DataError")?;
        let mut seen = BTreeSet::new();
        if version != 1
            || !within_quota(&rows)
            || !rows.iter().all(|(u, k, v)| {
                valid_name(u) && valid_name(k) && v.len() <= VALUE_LIMIT && seen.insert((u, k))
            })
        {
            return Err("DataError");
        }
        Ok(rows)
    }

    fn save(&self, rows: &[Row]) -> io::Result<()> {
        // 잠금 아래 이전에 중단된 임시 파일만 치운다. 대상 파일은 교체 전까지 유지한다.
        let tmp = self.path.with_extension("new");
        if let Ok(meta) = tmp.symlink_metadata() {
            if !meta.is_file() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            fs::remove_file(&tmp)?;
        }
        let mut file = open_file(&tmp, true)?;
        serde_json::to_writer(&mut file, &(1, rows))?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, &self.path)
    }

    pub(super) fn execute(&self, request: &[u8]) -> Outcome {
        let [op, user, key, value]: [String; 4] =
            serde_json::from_slice(request).map_err(|_| "TypeError")?;
        if !valid_name(&user)
            || !matches!(op.as_str(), "get" | "set" | "remove" | "clear")
            || (if op == "clear" {
                !key.is_empty()
            } else {
                !valid_name(&key)
            })
            || (op != "set" && !value.is_empty())
        {
            return Err("TypeError");
        }
        if value.len() > VALUE_LIMIT {
            return Err("QuotaExceededError");
        }
        let lock = self.path.with_extension("lock");
        if lock.symlink_metadata().is_ok_and(|meta| !meta.is_file()) {
            return Err("DataError");
        }
        let guard = open_file(&lock, false).map_err(|_| "UnknownError")?;
        guard.try_lock().map_err(|_| "InvalidStateError")?;
        let mut rows = self.read()?;
        if op == "get" {
            return Ok(rows
                .into_iter()
                .find(|(u, k, _)| u == &user && k == &key)
                .map(|(_, _, v)| v));
        }
        let old_len = rows.len();
        rows.retain(|(u, k, _)| u != &user || (op != "clear" && k != &key));
        if op == "set" {
            rows.push((user, key, value));
            if !within_quota(&rows) {
                return Err("QuotaExceededError");
            }
        } else if rows.len() == old_len {
            return Ok(None);
        }
        self.save(&rows).map_err(|_| "UnknownError")?;
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
