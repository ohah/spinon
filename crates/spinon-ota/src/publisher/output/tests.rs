use super::*;
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::PathBuf;

struct Root(PathBuf);

impl Root {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("spinon-output-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn write(path: &Path, folder: bool, bytes: &[u8]) -> Result<()> {
    if folder {
        fs::create_dir(path)?;
        fs::create_dir(path.join("objects"))?;
        fs::write(path.join("objects/data"), bytes)?;
    } else {
        File::create_new(path)?.write_all(bytes)?;
    }
    Ok(())
}

#[test]
fn incomplete_output_is_private_and_retryable_after_storage_errors() {
    let mut observations = Vec::new();
    for folder in [false, true] {
        for failure in [ErrorKind::StorageFull, ErrorKind::QuotaExceeded] {
            let root = Root::new("partial");
            let out = root.0.join("out");
            let mut visible = false;
            let result = create(&out, |path| {
                write(path, folder, b"part")?;
                visible = out.try_exists()?;
                Err::<(), _>(std::io::Error::from(failure).into())
            });
            assert_eq!(result, Err(Error::InsufficientSpace));
            let leftovers = fs::read_dir(&root.0).unwrap().count();
            let retry = create(&out, |path| write(path, folder, b"complete"));
            println!(
                "저장 폴더={folder} 오류={failure:?} 작성중노출={visible} 잔여={leftovers} 재시도={retry:?}"
            );
            observations.push((visible, leftovers, retry.is_ok()));
            if retry.is_ok() {
                let file = if folder {
                    out.join("objects/data")
                } else {
                    out
                };
                assert_eq!(fs::read(file).unwrap(), b"complete");
                assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
            }
        }
    }
    assert_eq!(observations, [(false, 0, true); 4]);
}

#[test]
fn another_owner_can_win_the_name_while_output_is_written() {
    for folder in [false, true] {
        for kind in ["file", "empty", "folder", "link"] {
            let root = Root::new("race");
            let out = root.0.join("destination");
            let mut inode = None;
            let result = create(&out, |path| {
                write(path, folder, b"new")?;
                assert!(!out.try_exists()?);
                match kind {
                    "file" => fs::write(&out, b"other")?,
                    "empty" => fs::create_dir(&out)?,
                    "folder" => write(&out, true, b"other")?,
                    "link" => symlink("absent", &out)?,
                    _ => unreachable!(),
                }
                inode = Some(fs::symlink_metadata(&out)?.ino());
                Ok(())
            });
            assert!(result.is_err());
            assert_eq!(Some(fs::symlink_metadata(&out).unwrap().ino()), inode);
            match kind {
                "file" => assert_eq!(fs::read(&out).unwrap(), b"other"),
                "empty" => assert_eq!(fs::read_dir(&out).unwrap().count(), 0),
                "folder" => assert_eq!(fs::read(out.join("objects/data")).unwrap(), b"other"),
                "link" => assert_eq!(fs::read_link(&out).unwrap(), Path::new("absent")),
                _ => unreachable!(),
            }
            assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
            create::<()>(&out, |_| panic!("기존 이름에 저장 시도")).unwrap_err();
        }
    }
}

#[test]
fn replaced_private_directory_is_never_published_or_removed() {
    for fail in [true, false] {
        let root = Root::new("swap");
        let out = root.0.join("received");
        let held = root.0.join("held");
        let mut replacement = None;
        let result = create(&out, |path| {
            let dir = path.parent().unwrap();
            assert_eq!(dir.parent(), Some(root.0.as_path()));
            write(path, false, b"own")?;
            fs::rename(dir, &held)?;
            fs::create_dir(dir)?;
            fs::write(path, b"other")?;
            replacement = Some(path.to_owned());
            if fail {
                Err(Error::InsufficientSpace)
            } else {
                Ok(())
            }
        });
        assert!(result.is_err());
        assert!(!out.try_exists().unwrap());
        assert_eq!(fs::read(replacement.unwrap()).unwrap(), b"other");
    }
}
