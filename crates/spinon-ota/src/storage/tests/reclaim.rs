//! 목록 작성과 삭제 사이에 파일을 바꿔 공통 정리 경로를 검사한다.
use super::with_store;
use crate::storage::maintenance::Live;
use crate::{Error, ReclaimStats, digest};
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn changed_entries_survive_cleanup() {
    with_store("reclaim-change", |store| {
        let root = &store.root;
        let original = b"candidate";
        let name = digest(original);
        let foreign = root.join("foreign");
        let saved = root.join("saved");
        let external = foreign.join(&name);
        fs::create_dir(&foreign).unwrap();
        fs::write(&external, original).unwrap();
        for group in ["graphs", "objects"] {
            let dir = root.join(group);
            let file = dir.join(&name);
            for change in [
                "same-size",
                "short",
                "long",
                "same-bytes",
                "link",
                "removed",
                "directory",
                "redirect",
                "new-directory",
            ] {
                fs::write(&file, original).unwrap();
                let result = Live::default().reclaim(store, true, || {
                    match change {
                        "same-size" => fs::write(&file, b"different")?,
                        "short" => fs::write(&file, b"tiny")?,
                        "long" => fs::write(&file, b"replacement")?,
                        "same-bytes" | "link" | "removed" | "directory" => {
                            fs::rename(&file, &saved)?;
                            match change {
                                "same-bytes" => fs::write(&file, original)?,
                                "link" => symlink(&external, &file)?,
                                "directory" => fs::create_dir(&file)?,
                                _ => {}
                            }
                        }
                        "redirect" | "new-directory" => {
                            fs::rename(&dir, &saved)?;
                            if change == "redirect" {
                                symlink(&foreign, &dir)?;
                            } else {
                                fs::create_dir(&dir)?;
                                fs::write(&file, original)?;
                            }
                        }
                        _ => unreachable!(),
                    }
                    Ok(())
                });
                assert_eq!(
                    result,
                    Err(Error::State),
                    "{group} {change} exists={}",
                    file.exists()
                );
                assert_eq!(fs::read(&external).unwrap(), original);
                match change {
                    "same-size" => assert_eq!(fs::read(&file).unwrap(), b"different"),
                    "short" => assert_eq!(fs::read(&file).unwrap(), b"tiny"),
                    "long" => assert_eq!(fs::read(&file).unwrap(), b"replacement"),
                    "same-bytes" => assert_eq!(fs::read(&file).unwrap(), original),
                    "removed" => assert!(!file.exists()),
                    "link" => assert_eq!(fs::read_link(&file).unwrap(), external),
                    "directory" => assert!(file.is_dir()),
                    "redirect" => assert_eq!(fs::read_link(&dir).unwrap(), foreign),
                    "new-directory" => assert_eq!(fs::read(&file).unwrap(), original),
                    _ => unreachable!(),
                }
                if saved.is_file() {
                    assert_eq!(fs::read(&saved).unwrap(), original);
                    fs::remove_file(&saved).unwrap();
                } else if saved.is_dir() {
                    assert_eq!(fs::read(saved.join(&name)).unwrap(), original);
                    fs::remove_dir_all(&saved).unwrap();
                }
                if dir.is_symlink() {
                    fs::remove_file(&dir).unwrap();
                } else {
                    fs::remove_dir_all(&dir).unwrap();
                }
                fs::create_dir(&dir).unwrap();
                println!("group={group} change={change} rejected=State preserved=true");
            }
        }
    });
}

#[test]
fn changed_state_invalidates_preview_and_apply() {
    with_store("reclaim-guard", |store| {
        let root = &store.root;
        for data in [&b""[..], b"object"] {
            let file = root.join("objects").join(digest(data));
            fs::write(&file, data).unwrap();
            for apply in [false, true] {
                let result = Live::default().reclaim(store, apply, || Err(Error::State));
                assert_eq!(result, Err(Error::State), "apply={apply}");
                assert_eq!(fs::read(&file).unwrap(), data);
            }
            let stats = ReclaimStats {
                objects: 1,
                logical_bytes: data.len() as u64,
                ..Default::default()
            };
            assert_eq!(Live::default().reclaim(store, true, || Ok(())), Ok(stats));
        }
    });
}

#[test]
fn content_is_verified_even_when_size_and_timestamp_match() {
    with_store("reclaim-same-time", |store| {
        for group in ["graphs", "objects"] {
            let mut data = vec![1_u8; 32769];
            let file = store.root.join(group).join(digest(&data));
            fs::write(&file, &data).unwrap();
            let stamp = fs::metadata(&file).unwrap().modified().unwrap();
            data[32768] = 2;
            let result = Live::default().reclaim(store, true, || {
                fs::write(&file, &data)?;
                fs::File::options()
                    .write(true)
                    .open(&file)?
                    .set_modified(stamp)?;
                assert_eq!(fs::metadata(&file)?.modified()?, stamp);
                Ok(())
            });
            assert_eq!(result, Err(Error::State));
            assert_eq!(fs::read(&file).unwrap(), data);
            assert_eq!(
                Live::default().reclaim(store, true, || Ok(())).unwrap(),
                ReclaimStats::default()
            );
            assert_eq!(fs::read(&file).unwrap(), data);
            println!("restored-time={group} changed-byte=32769 rejected=State preserved=true");
        }
    });
}

#[test]
fn changed_state_between_groups_leaves_objects_retryable() {
    with_store("reclaim-between", |store| {
        let graph = store.root.join("graphs").join(digest(b"first"));
        let object = store.root.join("objects").join(digest(b"second"));
        let marker = store.root.join("initialized");
        let state = crate::State::default();
        store.save(None, &state).unwrap();
        store.initialize().unwrap();
        fs::write(&graph, b"first").unwrap();
        fs::write(&object, b"second").unwrap();
        let live = Live::default();
        let result = live.reclaim(store, true, || {
            if !graph.exists() {
                fs::write(&marker, b"0")?;
            }
            store.require_current(&state)
        });
        assert_eq!(result, Err(Error::State));
        assert!(!graph.exists());
        assert_eq!(fs::read(&object).unwrap(), b"second");
        fs::write(&marker, b"1").unwrap();
        let expected = ReclaimStats {
            graphs: 0,
            objects: 1,
            logical_bytes: 6,
        };
        for apply in [false, true] {
            assert_eq!(
                live.reclaim(store, apply, || store.require_current(&state)),
                Ok(expected)
            );
        }
        assert!(!object.exists());
        println!("between=State remaining=1 retry=1");
    });
}

#[test]
fn replacement_lock_prevents_removal_after_a_successful_check() {
    with_store("reclaim-lock", |store| {
        let file = store.root.join("objects").join(digest(b"orphan"));
        fs::write(&file, b"orphan").unwrap();
        let lock = store.root.join("update.lock");
        let result = Live::default().reclaim(store, true, || {
            store.require_owner()?;
            fs::rename(&lock, store.root.join("saved"))?;
            fs::write(&lock, b"new")?;
            Ok(())
        });
        assert_eq!(result, Err(Error::State));
        assert_eq!(fs::read(file).unwrap(), b"orphan");
        println!("replaced-lock=State preserved=true");
    });
}

#[test]
fn bounded_handles_for_many_objects_and_hash_block_boundaries() {
    with_store("reclaim-count", |store| {
        let mut bytes = 0;
        for i in 0..128u8 {
            let data = vec![
                i;
                [0, 1, 16383, 16384, 16385, 32768, 32769]
                    .get(i as usize)
                    .copied()
                    .unwrap_or(8)
            ];
            bytes += data.len() as u64;
            fs::write(store.root.join("objects").join(digest(&data)), data).unwrap();
        }
        let expected = ReclaimStats {
            graphs: 0,
            objects: 128,
            logical_bytes: bytes,
        };
        let live = Live::default();
        for apply in [false, true] {
            assert_eq!(
                live.reclaim(store, apply, || store.require_owner()),
                Ok(expected)
            );
        }
        assert_eq!(
            live.reclaim(store, true, || store.require_owner()).unwrap(),
            ReclaimStats::default()
        );
        println!("objects=128 preview={bytes} removed={bytes} remaining=0");
    });
}
