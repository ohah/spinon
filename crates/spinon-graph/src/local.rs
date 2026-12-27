use super::{Error, Host, Loader, MAX_MANIFEST, Snapshot};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

fn regular(path: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    File::open(path)
}

/// 신뢰하는 호스트의 고정 디렉터리에서 원본을 읽어, 검증한 바이트를 소유한 스냅샷을 돌려준다.
pub fn open_local(dir: &Path, host: Host) -> Result<Snapshot, Error> {
    let read = |e: io::Error| Error::Read(e.kind());
    let mut body = Vec::new();
    regular(&dir.join("manifest.json"))
        .map_err(read)?
        .take((MAX_MANIFEST + 1) as u64)
        .read_to_end(&mut body)
        .map_err(read)?;
    let store = dir.join("objects");
    if !fs::symlink_metadata(&store).map_err(read)?.is_dir() {
        return Err(Error::Read(io::ErrorKind::InvalidInput));
    }
    let mut loader = Loader::new(host);
    loader.load(&body, |hex| regular(&store.join(hex)))?;
    loader.active.ok_or(Error::Reference)
}
