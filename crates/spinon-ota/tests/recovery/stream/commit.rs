//! 실제로 기록된 임시 파일을 기준으로 시계가 바뀌는 위치를 정한다.
use super::*;

#[test]
fn expiry_after_sync_preserves_the_previous_record() {
    for stream in [true, false] {
        for (pending, orphans) in [
            (".pending", (1, 1)),
            ("graphs/.pending", (0, 1)),
            ("objects/.pending", (0, 0)),
        ] {
            let app = App::new();
            let dir = app.release("B", "A", 1);
            let (wire, summary) = bundle(&app, "A", &dir);
            let mut r = app.open();
            let root = app.config().root;
            let state = root.join("state.json");
            let before = fs::read(&state).unwrap();
            let file = root.join(pending);
            let mut seen = false;
            let mut clock = || {
                if file.exists() {
                    assert!(fs::metadata(&file).unwrap().len() > 0);
                    seen = true;
                    Ok(500)
                } else {
                    Ok(499)
                }
            };
            let result = if stream {
                r.install_stream(&wire[..], TIME, &mut clock).map(|_| ())
            } else {
                r.install_with_clock(&dir, &mut clock)
            };
            assert_eq!(result, Err(Error::Expired), "{pending} seen={seen}");
            assert!(seen);
            assert!(!file.exists());
            assert_eq!(r.high_water(), 0);
            assert_eq!(r.report(), None);
            assert_eq!(fs::read(&state).unwrap(), before);
            let stats = r.reclaim(false).unwrap();
            assert_eq!((stats.graphs, stats.objects), orphans);
            if stream {
                assert_eq!(r.install_stream(&wire[..], TIME, || Ok(499)), Ok(summary));
            } else {
                r.install_with_clock(&dir, || Ok(499)).unwrap();
            }
            let b = r.begin(499).unwrap();
            assert_eq!(b.snapshot.id(), "B");
            assert_eq!(b.source, Source::Trial);
            assert!(matches!(
                r.observe(b.attempt, true, true, 499),
                Ok(Progress::Ready)
            ));
            drop(r);
            assert_eq!(app.open().high_water(), 1);
            println!(
                "expiry={pending} stream={stream} at=500 high=0 orphans={orphans:?} retry=B high=1"
            );
        }
    }
}

#[test]
fn clock_error_and_elapsed_deadline_leave_the_same_candidate_retryable() {
    let app = App::new();
    let dir = app.release("B", "A", 1);
    let (wire, _) = bundle(&app, "A", &dir);
    let root = app.config().root;
    let mut r = app.open();
    let state = root.join("state.json");
    let before = fs::read(&state).unwrap();
    let pending = root.join(".pending");
    for timed in [false, true] {
        let timeout = Duration::from_secs(2);
        let mut seen = false;
        let mut clock = || {
            if pending.exists() {
                seen = true;
                if !timed {
                    return Err(Error::Io(io::ErrorKind::InvalidData));
                }
                std::thread::sleep(timeout);
            }
            Ok(10)
        };
        if timed {
            assert_eq!(
                r.install_stream(&wire[..], timeout, &mut clock),
                Err(Error::Io(io::ErrorKind::TimedOut))
            );
        } else {
            assert_eq!(
                r.install_with_clock(&dir, &mut clock),
                Err(Error::Io(io::ErrorKind::InvalidData))
            );
        }
        assert!(seen);
        assert!(!pending.exists());
        assert_eq!(r.high_water(), 0);
        assert_eq!(r.report(), None);
        assert_eq!(fs::read(&state).unwrap(), before);
    }
    r.install_stream(&wire[..], TIME, || Ok(10)).unwrap();
    assert_eq!(r.begin(10).unwrap().snapshot.id(), "B");
    println!("clock=InvalidData,TimedOut high=0 retry=B");
}

#[cfg(unix)]
#[test]
fn revalidates_ownership_and_record_after_reading_the_clock() {
    for target in ["update.lock", "state.json", ".pending"] {
        let app = App::new();
        let dir = app.release("B", "A", 1);
        let mut r = app.open();
        let root = app.config().root;
        let state = root.join("state.json");
        let pending = root.join(".pending");
        let path = root.join(target);
        let before = fs::read(&state).unwrap();
        let mut swapped = false;
        let result = r.install_with_clock(&dir, || {
            if pending.exists() && !swapped {
                fs::rename(&path, root.join("saved")).unwrap();
                fs::write(&path, b"external").unwrap();
                swapped = true;
            }
            Ok(10)
        });
        assert_eq!(result, Err(Error::State));
        assert!(swapped);
        assert_eq!(fs::read(&path).unwrap(), b"external");
        if target != "state.json" {
            assert_eq!(fs::read(&state).unwrap(), before);
        }
        // 잠금을 잃은 핸들은 새 소유자의 임시 파일을 지우지 않는다.
        assert_eq!(pending.exists(), target != "state.json");
        assert_eq!(r.high_water(), 0);
        assert_eq!(r.report(), None);
        println!("replaced={target} result=State high=0");
    }
}
