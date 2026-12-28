use super::*;
use spinon_ota::ReclaimStats;

fn object_path(app: &App, id: &str) -> PathBuf {
    app.config()
        .root
        .join("objects")
        .join(hash(format!("globalThis.boot='{id}'").as_bytes()))
}

fn graph_path(app: &App, id: &str) -> PathBuf {
    let body = fs::read(app.dir.join(id).join("manifest.json")).unwrap();
    app.config().root.join("graphs").join(hash(&body))
}

fn put(dir: &Path, bytes: &[u8]) -> PathBuf {
    let path = dir.join(hash(bytes));
    fs::write(&path, bytes).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn capacity_is_checked_before_writing_and_only_identical_bytes_are_free() {
    let app = App::new();
    let mut r = app.open();
    let b = app.release("B", "A", 1);
    let root = app.config().root;
    let block = rustix::fs::statvfs(&root).unwrap().f_frsize;
    let path = root.join("state.json");
    let before = fs::read(&path).unwrap();
    let obj = object_path(&app, "B");
    let graph = graph_path(&app, "B");
    r.set_staging_limit(3 * block - 1);
    assert_eq!(r.install(&b, 10), Err(Error::InsufficientSpace));
    assert!(!obj.exists() && !graph.exists());
    assert_eq!(fs::read(&path).unwrap(), before);
    let content = b"globalThis.boot='B'";
    fs::write(&obj, [1; 19]).unwrap();
    assert_eq!(fs::metadata(&obj).unwrap().len(), content.len() as u64);
    assert_eq!(r.install(&b, 10), Err(Error::InsufficientSpace));
    assert!(!graph.exists());
    assert_eq!(fs::read(&obj).unwrap(), [1; 19]);
    fs::write(&obj, content).unwrap();
    r.set_staging_limit(2 * block - 1);
    assert_eq!(r.install(&b, 10), Err(Error::InsufficientSpace));
    assert!(!graph.exists());
    fs::copy(b.join("manifest.json"), &graph).unwrap();
    r.set_staging_limit(block - 1);
    assert_eq!(r.install(&b, 10), Err(Error::InsufficientSpace));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(r.high_water(), 0);
    r.set_staging_limit(block);
    r.install(&b, 10).unwrap();
    assert_eq!(r.high_water(), 1);
    assert_eq!(r.begin(10).unwrap().snapshot.id(), "B");
}

#[test]
fn reclaim_respects_snapshot_references_and_rollback_and_reports() {
    let app = App::new();
    let mut r = app.stage();
    let root = app.config().root;
    let builtin = object_path(&app, "A");
    let builtin_graph = graph_path(&app, "A");
    fs::write(&builtin, b"globalThis.boot='A'").unwrap();
    fs::copy(app.dir.join("A/manifest.json"), &builtin_graph).unwrap();
    let obj = object_path(&app, "C");
    let graph = graph_path(&app, "C");
    assert_eq!(r.reclaim(true).unwrap(), ReclaimStats::default());
    let c = r.begin(20).unwrap();
    assert_eq!(r.reclaim(true), Err(Error::Busy));
    let b = r.fail(c.attempt, Failure::Javascript, 20).unwrap();
    assert_eq!(b.snapshot.id(), "B");
    assert_eq!(r.reclaim(false), Err(Error::Busy));
    r.observe(b.attempt, true, true, 20).unwrap();
    let state = fs::read(root.join("state.json")).unwrap();
    let preview = r.reclaim(false).unwrap();
    assert_eq!(
        preview,
        ReclaimStats {
            graphs: 1,
            objects: 1,
            logical_bytes: fs::metadata(&obj).unwrap().len() + fs::metadata(&graph).unwrap().len()
        }
    );
    assert_eq!(r.reclaim(true).unwrap(), preview);
    assert!(!obj.exists() && !graph.exists());
    assert!(builtin.exists() && builtin_graph.exists());
    assert_eq!(r.reclaim(true).unwrap(), ReclaimStats::default());
    assert_eq!(fs::read(root.join("state.json")).unwrap(), state);
    drop(r);
    let mut r = app.open();
    assert_eq!(r.report().unwrap().attempt, c.attempt);
    assert_eq!(r.install(&app.dir.join("C"), 22), Err(Error::Replay));
    assert_eq!(r.begin(22).unwrap().snapshot.id(), "B");
}

#[test]
fn refuses_to_delete_when_recovery_data_or_state_has_changed() {
    let app = App::new();
    let mut r = app.stage();
    let root = app.config().root;
    let orphan = put(&root.join("objects"), b"unused");
    for path in [
        object_path(&app, "B"),
        graph_path(&app, "C"),
        app.dir.join("A/manifest.json"),
        root.join("state.json"),
    ] {
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, b"broken").unwrap();
        assert!(r.reclaim(true).is_err());
        assert!(orphan.exists());
        fs::write(path, bytes).unwrap();
    }
    let path = root.join("state.json");
    let state = fs::read(&path).unwrap();
    let c = r.begin(10).unwrap();
    fs::write(&path, state).unwrap();
    drop(r);
    let mut r = app.open();
    assert_eq!(r.begin(10).unwrap().attempt, c.attempt);
    drop(r);
    let mut r = app.open();
    assert_eq!(r.reclaim(true), Err(Error::Busy));
    assert!(orphan.exists());
}

#[cfg(unix)]
#[test]
fn ignores_unknown_entries_and_refuses_redirected_directories() {
    use std::os::unix::fs::symlink;
    let app = App::new();
    let mut r = app.open();
    let root = app.config().root;
    let objects = root.join("objects");
    let foreign = app.dir.join("foreign");
    fs::create_dir(&foreign).unwrap();
    let external = put(&foreign, b"external");
    let alias = objects.join(hash(b"external"));
    symlink(&external, &alias).unwrap();
    let other = objects.join("untracked");
    let invalid = objects.join(hash(b"missing"));
    let directory = objects.join(hash(b"dir"));
    fs::create_dir(&directory).unwrap();
    fs::write(&other, b"unknown").unwrap();
    fs::write(&invalid, b"different").unwrap();
    let orphan = put(&objects, b"orphan");
    fs::rename(&objects, root.join("old")).unwrap();
    symlink(&foreign, &objects).unwrap();
    assert_eq!(r.reclaim(true), Err(Error::Format));
    assert!(external.exists());
    fs::remove_file(&objects).unwrap();
    fs::rename(root.join("old"), &objects).unwrap();
    assert_eq!(r.reclaim(true).unwrap().objects, 1);
    assert!(!orphan.exists());
    for path in [alias, external, other, invalid, directory] {
        assert!(path.exists());
    }
}
