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
