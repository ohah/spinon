//! 발행 도구의 출력은 동기화를 마친 뒤 비어 있는 이름에 한 번만 놓는다.
#[cfg(any(target_vendor = "apple", target_os = "linux", target_os = "android"))]
use crate::Error;
use crate::release::Signed;
use crate::{Config, Result, transfer};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[cfg(all(
    test,
    any(target_vendor = "apple", target_os = "linux", target_os = "android")
))]
mod tests;

/// 전송 파일을 새 이름에 저장한다. 기존 파일은 교체하지 않는다.
pub fn pack_file(
    config: &Config,
    candidate: &Path,
    out: &Path,
    now: u64,
    max_wire_bytes: u64,
) -> Result<transfer::Summary> {
    create(out, |path| {
        let mut file = File::create_new(path)?;
        let report = transfer::pack_with_limit(config, candidate, &mut file, now, max_wire_bytes)?;
        file.sync_all()?;
        Ok(report)
    })
}

pub(crate) fn write_graph(
    out: &Path,
    graph: &spinon_graph::Snapshot,
    manifest: &[u8],
    signed: &Signed,
) -> Result<()> {
    create(out, |dir| {
        fs::create_dir(dir)?;
        let objects = dir.join("objects");
        fs::create_dir(&objects)?;
        for (id, data) in graph.objects() {
            output(&objects.join(&id[7..]), data)?;
        }
        File::open(&objects)?.sync_all()?;
        output(&dir.join("manifest.json"), manifest)?;
        output(&dir.join("release.sig"), &signed.signature)?;
        output(&dir.join("release.json"), signed.body.as_bytes())?;
        File::open(dir)?.sync_all()?;
        Ok(())
    })
}

fn output(path: &Path, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}

// 같은 볼륨에서 이동한다. 목적지에 만들어 둔 빈 폴더도 다른 작성자의 결과일 수 있다.
#[cfg(any(target_vendor = "apple", target_os = "linux", target_os = "android"))]
fn create<T>(out: &Path, write: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    use ring::rand::{SecureRandom, SystemRandom};
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    use std::io::{Error as IoError, ErrorKind};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};

    match fs::symlink_metadata(out) {
        Ok(_) => return Err(IoError::from(ErrorKind::AlreadyExists).into()),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let parent = out.parent().ok_or(Error::Format)?;
    let mut random = [0u8; 16];
    SystemRandom::new()
        .fill(&mut random)
        .map_err(|_| Error::State)?;
    let scratch = parent.join(format!(
        ".spinon-output-{:032x}",
        u128::from_ne_bytes(random)
    ));
    fs::DirBuilder::new().mode(0o700).create(&scratch)?;
    let held = match File::open(&scratch) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_dir(&scratch);
            return Err(error.into());
        }
    };
    let owned = || -> Result<()> {
        let entry = fs::symlink_metadata(&scratch)?;
        let opened = held.metadata()?;
        if !entry.is_dir() || (entry.dev(), entry.ino()) != (opened.dev(), opened.ino()) {
            return Err(Error::State);
        }
        Ok(())
    };
    let result = write(&scratch.join("result")).and_then(|value| {
        owned()?;
        renameat_with(&held, "result", CWD, out, RenameFlags::NOREPLACE).map_err(IoError::from)?;
        Ok(value)
    });
    // 공개한 뒤에는 비어 있는 우리 작업 폴더만 지운다. 목적지는 정리 대상이 아니다.
    if owned().is_ok() {
        if result.is_ok() {
            let _ = fs::remove_dir(&scratch);
        } else {
            let _ = fs::remove_dir_all(&scratch);
        }
    }
    result
}

// 배타적 이동을 제공하지 않는 호스트에서는 개별 파일과 폴더의 배타적 생성을 사용한다.
#[cfg(not(any(target_vendor = "apple", target_os = "linux", target_os = "android")))]
fn create<T>(out: &Path, write: impl FnOnce(&Path) -> Result<T>) -> Result<T> {
    write(out)
}
