//! 시험 실행 프로세스를 강제 종료하고 다른 프로세스에서 디스크 상태만으로 복구한다.
use super::*;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::time::Instant;

const CHILD: &str = "SPINON_OTA_RESTART_TEST_CASE";

fn pending(phase: &str) -> Option<&'static str> {
    match phase {
        "object-sync" => Some("local/objects/.pending"),
        "graph-sync" => Some("local/graphs/.pending"),
        "state-sync" => Some("local/.pending"),
        _ => None,
    }
}

// 이 프로세스는 임시 디렉터리를 소유하지 않는다. 부모가 종료 상태를 확인한 뒤 정리한다.
fn trial(phase: &str) {
    let public_key = fs::read("test.pub").unwrap().try_into().unwrap();
    let mut recovery = Recovery::open(App::config_at(Path::new("."), public_key)).unwrap();
    for id in ["B", "C"] {
        let input = fs::File::open(format!("{id}.spu")).unwrap();
        recovery
            .install_stream(input, TIME, || {
                if id == "C" && pending(phase).is_some_and(|path| Path::new(path).exists()) {
                    signal_and_wait(0);
                }
                Ok(10)
            })
            .unwrap();
        if id == "B" {
            let b = recovery.begin(10).unwrap();
            assert_eq!(b.snapshot.id(), "B");
            assert!(matches!(
                recovery.observe(b.attempt, true, true, 10),
                Ok(Progress::Ready)
            ));
        }
    }
    assert_eq!(recovery.high_water(), 3);
    let mut attempt = 0;
    if phase != "installed" {
        let boot = recovery.begin(10).unwrap();
        assert_eq!(boot.source, Source::Trial);
        assert_eq!(boot.snapshot.id(), "C");
        attempt = boot.attempt;
        let mut signal = |frame, core| recovery.observe(attempt, frame, core, 10).unwrap();
        match phase {
            "none" => (),
            "frame" => assert!(matches!(signal(true, false), Progress::Pending)),
            "core" => assert!(matches!(signal(false, true), Progress::Pending)),
            "both" => assert!(matches!(signal(true, true), Progress::Ready)),
            "frame-core" | "core-frame" => {
                let frame = phase == "frame-core";
                assert!(matches!(signal(frame, !frame), Progress::Pending));
                assert!(matches!(signal(!frame, frame), Progress::Ready));
            }
            _ => panic!("알 수 없는 종료 위치 {phase}"),
        }
    }
    signal_and_wait(attempt);
}

fn signal_and_wait(attempt: u64) -> ! {
    // 목표 지점에 도착한 사실만 알린다. 저장소나 실행 핸들을 정상 해제하지 않는다.
    fs::write("entered.tmp", attempt.to_string()).unwrap();
    fs::rename("entered.tmp", "entered").unwrap();
    std::thread::sleep(Duration::from_secs(30));
    panic!("부모 프로세스가 제한 시간 안에 종료하지 않았다");
}

fn interrupt(app: &App, phase: &str) -> (u64, Option<Vec<u8>>) {
    fs::write(app.dir.join("test.pub"), app.key.public_key().as_ref()).unwrap();
    for (id, base, sequence) in [("B", "A", 1), ("C", "B", 3)] {
        let (bytes, _) = bundle(app, base, &app.release(id, base, sequence));
        fs::write(app.dir.join(format!("{id}.spu")), bytes).unwrap();
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "stream::restart::process_restart_matrix",
            "--nocapture",
        ])
        .current_dir(&app.dir)
        .env(CHILD, phase)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let marker = app.dir.join("entered");
    let start = Instant::now();
    while !marker.exists() && start.elapsed() < Duration::from_secs(20) {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("{phase} 도달 전 자식 종료 {status}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let reached = marker.exists();
    child.kill().unwrap();
    let status = child.wait().unwrap();
    assert!(reached, "{phase} 진입 시간 초과");
    assert_eq!(status.signal(), Some(9));
    let retry = pending(phase).map(|file| {
        let synced = fs::read(app.dir.join(file)).unwrap();
        match phase {
            "object-sync" => assert_eq!(synced, b"globalThis.boot='C'"),
            "graph-sync" => assert_eq!(synced, fs::read(app.dir.join("C/manifest.json")).unwrap()),
            "state-sync" => {
                let record: Value = serde_json::from_slice(&synced).unwrap();
                assert_eq!(record["state"]["highWater"], 3);
                assert_eq!(record["state"]["trial"], true);
            }
            _ => unreachable!(),
        }
        fs::read(app.dir.join("C.spu")).unwrap()
    });
    for id in ["B", "C"] {
        fs::remove_dir_all(app.dir.join(id)).unwrap();
        fs::remove_file(app.dir.join(format!("{id}.spu"))).unwrap();
    }
    (fs::read_to_string(marker).unwrap().parse().unwrap(), retry)
}

#[test]
fn process_restart_matrix() {
    if let Ok(phase) = std::env::var(CHILD) {
        trial(&phase);
        return;
    }
    for (phase, now, source, id, high) in [
        ("object-sync", 20, Source::Current, "B", 1),
        ("graph-sync", 20, Source::Current, "B", 1),
        ("state-sync", 20, Source::Current, "B", 1),
        ("installed", 20, Source::Trial, "C", 3),
        ("none", 20, Source::Restored, "B", 4),
        ("frame", 20, Source::Restored, "B", 4),
        ("core", 20, Source::Restored, "B", 4),
        ("both", 20, Source::Current, "C", 3),
        ("frame-core", 20, Source::Current, "C", 3),
        ("core-frame", 20, Source::Current, "C", 3),
        ("core", 499, Source::Restored, "B", 4),
        ("core", 500, Source::Builtin, "A", 3),
    ] {
        let app = App::new();
        let (old, retry) = interrupt(&app, phase);
        let mut r = app.open();
        let boot = r.begin(now).unwrap();
        assert_eq!(boot.source, source, "{phase}");
        assert_eq!(boot.snapshot.id(), id);
        assert_eq!(
            boot.snapshot.javascript("a").unwrap(),
            format!("globalThis.boot='{id}'").as_bytes()
        );
        assert_eq!(r.high_water(), high);
        if old != 0 {
            assert!(boot.attempt > old);
            assert!(matches!(r.observe(old, true, true, now), Err(Error::Stale)));
        }
        assert!(matches!(
            r.observe(boot.attempt, true, true, now),
            Ok(Progress::Ready)
        ));
        let expected = (old != 0 && id != "C").then(|| spinon_ota::Report {
            attempt: old,
            snapshot_id: "C".into(),
            reason: Failure::Interrupted,
            fallback: id.into(),
            high_water: high,
        });
        assert_eq!(r.report(), expected.as_ref());
        assert_eq!(r.acknowledge(boot.attempt), Err(Error::Stale));
        drop(r);
        let mut r = app.open();
        assert_eq!(r.report(), expected.as_ref());
        if expected.is_some() {
            r.acknowledge(old).unwrap();
        }
        drop(r);
        let mut r = app.open();
        assert_eq!(r.report(), None);
        assert_eq!(r.high_water(), high);
        if let Some(packet) = retry {
            assert_eq!(old, 0);
            r.install_stream(&packet[..], TIME, || Ok(now)).unwrap();
            assert!(!app.dir.join(pending(phase).unwrap()).exists());
            let c = r.begin(now).unwrap();
            assert_eq!(c.source, Source::Trial);
            assert_eq!(c.snapshot.id(), "C");
            assert!(matches!(
                r.observe(c.attempt, true, true, now),
                Ok(Progress::Ready)
            ));
            drop(r);
            let mut current = app.open();
            assert_eq!(current.high_water(), 3);
            assert_eq!(current.report(), None);
            let boot = current.begin(now).unwrap();
            assert_eq!(boot.source, Source::Current);
            assert_eq!(boot.snapshot.id(), "C");
            println!("retry={phase} snapshot=C high=3 source=Current");
        } else {
            assert_eq!(r.begin(now).unwrap().snapshot.id(), id);
        }
        println!(
            "phase={phase} now={now} signal=9 source={source:?} snapshot={id} high={high} interrupted={}",
            expected.is_some()
        );
    }
}
