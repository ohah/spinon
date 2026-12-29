use super::*;

fn state(app: &App) -> PathBuf {
    app.config().root.join("state.json")
}

// 같은 범위에서 정상 절차로 설치한 별도의 상태와 객체를 기존 핸들이 살아 있는 동안 주입한다.
fn newer(app: &App) -> Vec<u8> {
    let other = App::new();
    let mut installed = other.open();
    installed.install(&other.release("D", "A", 9), 10).unwrap();
    drop(installed);
    for name in ["graphs", "objects"] {
        for file in fs::read_dir(other.config().root.join(name)).unwrap() {
            let file = file.unwrap();
            fs::copy(
                file.path(),
                app.config().root.join(name).join(file.file_name()),
            )
            .unwrap();
        }
    }
    let data = fs::read(state(&other)).unwrap();
    fs::write(state(app), &data).unwrap();
    data
}

fn unchanged(app: &App, expected: &[u8]) {
    assert_eq!(fs::read(state(app)).unwrap(), expected);
    let mut reopened = app.open();
    assert_eq!(reopened.high_water(), 9);
    assert!(reopened.report().is_none());
    let d = reopened.begin(12).unwrap();
    assert_eq!((d.source, d.snapshot.id()), (Source::Trial, "D"));
}

#[test]
fn beginning_a_trial_does_not_overwrite_a_newer_install() {
    let app = App::new();
    let mut r = app.stage();
    let saved = newer(&app);
    assert!(matches!(r.begin(11), Err(Error::State)));
    assert_eq!(r.high_water(), 3);
    drop(r);
    unchanged(&app, &saved);
}

#[test]
fn interrupted_start_does_not_spend_rollback_approval_after_state_change() {
    let app = App::new();
    let mut trial = app.stage();
    trial.begin(10).unwrap();
    drop(trial);
    let mut r = app.open();
    let saved = newer(&app);
    assert!(matches!(r.begin(11), Err(Error::State)));
    assert!(r.report().is_none());
    assert_eq!(r.high_water(), 3);
    drop(r);
    unchanged(&app, &saved);
}

#[test]
fn late_render_and_core_ready_cannot_confirm_an_unrelated_install() {
    for gpu in [false, true] {
        let app = App::new();
        let mut r = app.stage();
        let id = r.begin(10).unwrap().attempt;
        let saved = newer(&app);
        if gpu {
            assert_eq!(r.presented(id, true, 11), Err(Error::State));
        } else {
            assert!(matches!(r.observe(id, true, true, 11), Err(Error::State)));
        }
        drop(r);
        unchanged(&app, &saved);
    }
}

#[test]
fn late_failure_cannot_replace_a_newer_install_or_queue_a_report() {
    let app = App::new();
    let mut r = app.stage();
    let id = r.begin(10).unwrap().attempt;
    let saved = newer(&app);
    assert!(matches!(
        r.fail(id, Failure::Javascript, 11),
        Err(Error::State)
    ));
    assert!(r.report().is_none());
    assert_eq!(r.high_water(), 3);
    drop(r);
    unchanged(&app, &saved);
}

#[test]
fn delivered_report_does_not_erase_a_newer_active_pointer() {
    let app = App::new();
    let mut r = app.stage();
    let id = r.begin(10).unwrap().attempt;
    r.fail(id, Failure::Unhealthy, 10).unwrap();
    let pending = r.report().unwrap().clone();
    let saved = newer(&app);
    assert_eq!(r.acknowledge(id), Err(Error::State));
    assert_eq!(r.report(), Some(&pending));
    assert_eq!(r.high_water(), 4);
    drop(r);
    unchanged(&app, &saved);
}

#[test]
fn unchanged_sequence_is_not_enough_to_overwrite_a_lost_start_marker() {
    let app = App::new();
    let mut r = app.stage();
    let installed = fs::read(state(&app)).unwrap();
    let id = r.begin(10).unwrap().attempt;
    fs::write(state(&app), &installed).unwrap();
    assert!(matches!(r.observe(id, true, true, 11), Err(Error::State)));
    assert_eq!(fs::read(state(&app)).unwrap(), installed);
    drop(r);
    let mut r = app.open();
    assert_eq!(r.high_water(), 3);
    assert_eq!(r.begin(12).unwrap().source, Source::Trial);
}

#[test]
fn a_failed_confirmation_does_not_latch_the_second_signal() {
    for rendered in [false, true] {
        let app = App::new();
        let mut r = app.stage();
        let id = r.begin(10).unwrap().attempt;
        let saved = fs::read(state(&app)).unwrap();
        assert!(matches!(
            r.observe(id, rendered, !rendered, 10),
            Ok(Progress::Pending)
        ));
        let path = app.config().root.join(".pending");
        fs::create_dir(&path).unwrap();
        assert!(r.observe(id, !rendered, rendered, 10).is_err());
        fs::remove_dir(path).unwrap();
        assert!(matches!(
            r.observe(id, false, false, 10),
            Ok(Progress::Pending)
        ));
        assert_eq!(fs::read(state(&app)).unwrap(), saved);
        assert!(matches!(
            r.observe(id, !rendered, rendered, 11),
            Ok(Progress::Ready)
        ));
        drop(r);
        assert_eq!(app.open().begin(12).unwrap().source, Source::Current);
    }
}

#[test]
fn missing_or_damaged_state_must_survive_a_stale_handle() {
    for broken in [None, Some(b"{".as_slice())] {
        let app = App::new();
        let mut r = app.stage();
        let path = state(&app);
        match broken {
            Some(data) => fs::write(&path, data).unwrap(),
            None => fs::remove_file(&path).unwrap(),
        }
        assert!(matches!(r.begin(12), Err(Error::State)));
        drop(r);
        let mut safe = Recovery::open_or_builtin(app.config()).unwrap();
        assert!(safe.builtin_only());
        assert_eq!(safe.begin(13).unwrap().source, Source::Builtin);
        assert_eq!(fs::read(&path).ok().as_deref(), broken);
    }
}

#[cfg(unix)]
#[test]
fn stale_owner_must_not_write_or_collect_even_when_record_matches() {
    for operation in ["start", "install", "collect"] {
        let app = App::new();
        let mut stale = app.open();
        let root = app.config().root;
        let old = fs::read(state(&app)).unwrap();
        let data = b"unreferenced";
        let path = root.join("objects").join(hash(data));
        fs::write(&path, data).unwrap();
        fs::rename(root.join("update.lock"), root.join("first.lock")).unwrap();
        let mut current = app.open();
        match operation {
            "start" => assert!(matches!(stale.begin(10), Err(Error::State))),
            "install" => assert_eq!(
                stale.install(&app.release("B", "A", 1), 10),
                Err(Error::State)
            ),
            _ => assert_eq!(stale.reclaim(true), Err(Error::State)),
        }
        drop(stale);
        assert_eq!(fs::read(state(&app)).unwrap(), old);
        assert_eq!(fs::read(path).unwrap(), data);
        assert_eq!(fs::read_dir(root.join("objects")).unwrap().count(), 1);
        assert_eq!(current.begin(11).unwrap().source, Source::Builtin);
    }
}

#[cfg(unix)]
#[test]
fn dangling_state_and_marker_paths_are_not_a_fresh_storage_root() {
    use std::os::unix::fs::symlink;
    for name in ["state.json", "initialized"] {
        let app = App::new();
        let root = app.config().root;
        fs::create_dir(&root).unwrap();
        let link = root.join(name);
        symlink("missing", &link).unwrap();
        assert!(Recovery::open(app.config()).is_err());
        let mut r = Recovery::open_or_builtin(app.config()).unwrap();
        assert!(r.builtin_only());
        assert_eq!(r.begin(10).unwrap().source, Source::Builtin);
        assert_eq!(fs::read_link(link).unwrap(), Path::new("missing"));
        assert!(!state(&app).exists());
    }
}
