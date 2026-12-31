use super::*;
use std::cell::Cell;

#[cfg(unix)]
mod reclaim;

fn with_store(name: &str, check: impl FnOnce(&mut Store)) {
    let root = std::env::temp_dir().join(format!("spinon-commit-{}-{name}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut store = Store::open_root(root.clone()).unwrap();
    check(&mut store);
    drop(store);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn duplicate_does_not_extend_store_ownership() {
    let root = std::env::temp_dir().join(format!("spinon-duplicate-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut owner = Store::open_root(root.clone()).unwrap();
    let initial = State::default();
    owner.save(None, &initial).unwrap();
    owner.initialize().unwrap();
    let path = root.join("state.json");
    let record = fs::read(&path).unwrap();
    let duplicate = owner.lock.try_clone().unwrap();
    let busy = || matches!(Store::open_root(root.clone()), Err(Error::Busy));
    assert!(busy());
    assert!(busy());
    drop(owner);

    let next = Store::open_root(root.clone()).unwrap();
    same_file(&duplicate, &root.join("update.lock")).unwrap();
    assert!(next.read().unwrap().as_ref() == Some(&initial));
    assert!(busy());
    drop(duplicate);
    assert!(busy());
    next.require_owner().unwrap();
    assert_eq!(fs::read(&path).unwrap(), record);
    drop(next);
    drop(Store::open_root(root.clone()).unwrap());
    fs::remove_dir_all(root).unwrap();
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn child_descriptor_does_not_extend_store_ownership() {
    use std::process::{Command, Stdio};

    let root = std::env::temp_dir().join(format!("spinon-child-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let owner = Store::open_root(root.clone()).unwrap();
    // 표준 오류에만 복제본을 남긴다. 입출력 한 바이트로 다음 소유자가 열 때까지
    // 자식이 계속 살아 있었음을 확인하고, 열기 결과를 판정하기 전에 회수한다.
    let mut child = Command::new("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(owner.lock.try_clone().unwrap())
        .spawn()
        .unwrap();
    let before = Store::open_root(root.clone());
    drop(owner);
    let next = Store::open_root(root.clone());
    let sent = child.stdin.take().unwrap().write_all(b"x");
    let result = child.wait_with_output().unwrap();
    sent.unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"x");
    assert!(matches!(before, Err(Error::Busy)));
    let next = next.unwrap();
    assert!(matches!(Store::open_root(root.clone()), Err(Error::Busy)));
    next.require_owner().unwrap();
    drop(next);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn inherited_store_cannot_release_another_process_lock() {
    with_store("inherited", |store| {
        // 프로세스가 다른 관리자를 복제 파일과 일치하지 않는 소유자 번호로 재현한다.
        let mut inherited = Store {
            root: store.root.clone(),
            lock: store.lock.try_clone().unwrap(),
            owner_pid: 0,
            uncertain: false,
        };
        assert!(matches!(inherited.read(), Err(Error::State)));
        assert_eq!(inherited.save(None, &State::default()), Err(Error::State));
        drop(inherited);
        assert!(matches!(
            Store::open_root(store.root.clone()),
            Err(Error::Busy)
        ));
        assert!(store.read().unwrap().is_none());
    });
}

#[test]
fn only_a_valid_initial_record_can_recover_a_missing_marker() {
    with_store("marker", |store| {
        let state = State::default();
        store.save(None, &state).unwrap();
        assert!(store.read().unwrap().is_some());
        assert_eq!(store.save(None, &state), Err(Error::State));
        assert_eq!(store.save(Some(&state), &state), Err(Error::State));
        store.initialize().unwrap();
        store.save(Some(&state), &state).unwrap();
        let marker = store.root.join("initialized");
        for value in [b"".as_slice(), b"0", b"11"] {
            fs::write(&marker, value).unwrap();
            assert!(matches!(store.read(), Err(Error::State)));
            assert_eq!(store.save(Some(&state), &state), Err(Error::State));
            assert_eq!(fs::read(&marker).unwrap(), value);
        }
    });
}

#[test]
fn confirms_the_record_after_sync_and_removes_only_own_pending_write() {
    with_store("sync", |store| {
        let path = store.root.join("state.json");
        let pending = store.root.join(".pending");
        let first = State::default();
        let changed = Store::record(&State {
            attempt: 1,
            ..State::default()
        })
        .unwrap();
        store.save(None, &first).unwrap();
        store.initialize().unwrap();
        let calls = Cell::new(0);
        let result = store.replace_if(&path, b"old", |s| {
            calls.set(calls.get() + 1);
            if calls.get() == 2 {
                assert_eq!(fs::read(&pending).unwrap(), b"old");
                fs::write(&path, &changed).unwrap();
            }
            s.confirm_record(Some(&first))
        });
        assert_eq!(calls.get(), 2);
        assert_eq!(result, Err(Error::State));
        assert_eq!(fs::read(path).unwrap(), changed);
        assert!(!pending.exists());
    });
}

#[cfg(unix)]
#[test]
fn changed_pending_identity_is_not_published_or_unlinked() {
    with_store("pending", |store| {
        let path = store.root.join("state.json");
        let pending = store.root.join(".pending");
        let result = store.replace_if(&path, b"trial", |_| {
            if pending.exists() {
                fs::remove_file(&pending).unwrap();
                fs::write(&pending, b"other").unwrap();
            }
            Ok(())
        });
        assert_eq!(result, Err(Error::State));
        assert!(!path.exists());
        assert_eq!(fs::read(pending).unwrap(), b"other");
    });
}
