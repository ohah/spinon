use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use spinon_graph::Host;
use spinon_ota::{Config, Error, Failure, Progress, Recovery, Source};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn graph(dir: &Path, id: &str) -> String {
    fs::create_dir_all(dir.join("objects")).unwrap();
    let data = format!("globalThis.boot='{id}'");
    let hex = hash(data.as_bytes());
    let object = format!("sha256:{hex}");
    fs::write(dir.join("objects").join(hex), &data).unwrap();
    let raw=serde_json::to_vec(&json!({
        "graphSchemaVersion":1,"snapshotId":id,"applicationId":"app",
        "target":{"platform":"ios","architecture":"arm64"},"runtimeId":"r1",
        "features":[{"id":"main","entryChunkId":"a"}],
        "chunks":[{"id":"a","kind":"entry","moduleFormat":"esm","javascriptResourceId":"app",
            "resourceIds":[],"dependencies":[]}],
        "resources":[{"id":"app","objectId":object,"kind":"javascript","mediaType":"text/javascript"}],
        "objects":[{"id":object,"sizeBytes":data.len()}]
    })).unwrap();
    fs::write(dir.join("manifest.json"), &raw).unwrap();
    hash(&raw)
}

struct App {
    dir: PathBuf,
    key: Ed25519KeyPair,
}
impl Drop for App {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).unwrap();
    }
}
impl App {
    fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(1);
        let dir = std::env::temp_dir().join(format!(
            "ota-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        graph(&dir.join("A"), "A");
        Self {
            dir,
            key: Ed25519KeyPair::from_seed_unchecked(&[17; 32]).unwrap(),
        }
    }
    fn config(&self) -> Config {
        Self::config_at(
            &self.dir,
            self.key.public_key().as_ref().try_into().unwrap(),
        )
    }
    fn config_at(dir: &Path, public_key: [u8; 32]) -> Config {
        Config {
            root: dir.join("local"),
            builtin: dir.join("A"),
            host: Host {
                application_id: "app".into(),
                platform: "ios".into(),
                architecture: "arm64".into(),
                runtime_id: "r1".into(),
            },
            feature: "main".into(),
            channel: "stable".into(),
            data_version: "db1".into(),
            key_id: "key1".into(),
            public_key,
            timeout: Duration::from_secs(10),
        }
    }
    fn open(&self) -> Recovery {
        Recovery::open(self.config()).unwrap()
    }
    fn sign(&self, dir: &Path, bytes: &[u8]) {
        let msg = [b"spinon-ota-release-v1\0".as_slice(), bytes].concat();
        fs::write(dir.join("release.json"), bytes).unwrap();
        fs::write(dir.join("release.sig"), self.key.sign(&msg)).unwrap();
    }
    fn release(&self, id: &str, base: &str, n: u64) -> PathBuf {
        let dir = self.dir.join(id);
        let base = hash(&fs::read(self.dir.join(base).join("manifest.json")).unwrap());
        let body = json!({"releaseSchemaVersion":1,"keyId":"key1","channel":"stable","dataVersion":"db1",
            "snapshotId":id,"graphSha256":graph(&dir,id),"baseSha256":base,"sequence":n,
            "rollbackSequence":n+1,"rollbackExpiresAt":500});
        self.sign(&dir, body.to_string().as_bytes());
        dir
    }
    fn stage(&self) -> Recovery {
        let mut r = self.open();
        r.install(&self.release("B", "A", 1), 10).unwrap();
        let b = r.begin(10).unwrap();
        assert_eq!(b.source, Source::Trial);
        assert_eq!(b.snapshot.id(), "B");
        assert!(matches!(
            r.observe(b.attempt, true, false, 10),
            Ok(Progress::Pending)
        ));
        assert!(matches!(
            r.observe(b.attempt, false, true, 10),
            Ok(Progress::Ready)
        ));
        r.install(&self.release("C", "B", 3), 10).unwrap();
        r
    }
}

#[test]
fn offline_retry_uses_signed_sequence_once_and_survives_reopen() {
    let app = App::new();
    let mut r = app.stage();
    let c = r.begin(10).unwrap();
    assert_eq!(c.snapshot.id(), "C");
    assert!(matches!(
        r.observe(c.attempt, false, true, 10),
        Ok(Progress::Pending)
    ));
    drop(r);
    fs::remove_dir_all(app.dir.join("B")).unwrap();
    let mut r = app.open();
    let b = r.begin(20).unwrap();
    assert_eq!(
        (b.source, b.snapshot.id(), r.high_water()),
        (Source::Restored, "B", 4)
    );
    assert_eq!(b.snapshot.javascript("a").unwrap(), b"globalThis.boot='B'");
    assert!(matches!(
        r.observe(c.attempt, true, true, 20),
        Err(Error::Stale)
    ));
    assert!(matches!(
        r.observe(b.attempt, true, true, 20),
        Ok(Progress::Ready)
    ));
    assert_eq!(r.install(&app.dir.join("C"), 20), Err(Error::Replay));
    assert_eq!(r.report().unwrap().reason, Failure::Interrupted);
    assert_eq!(r.acknowledge(b.attempt), Err(Error::Stale));
    drop(r);
    let mut r = app.open();
    assert_eq!(r.report().unwrap().attempt, c.attempt);
    r.acknowledge(c.attempt).unwrap();
    assert!(r.report().is_none());
    let b = r.begin(30).unwrap();
    let a = r.fail(b.attempt, Failure::Javascript, 30).unwrap();
    assert_eq!(a.source, Source::Builtin);
    assert_eq!(r.high_water(), 4);
    assert!(matches!(
        r.fail(a.attempt, Failure::Javascript, 30),
        Err(Error::BuiltinFailed)
    ));
}

#[test]
fn confirmed_candidate_and_invalid_old_callbacks() {
    let app = App::new();
    let mut r = app.stage();
    let c = r.begin(50).unwrap();
    assert!(matches!(r.begin(50), Err(Error::Busy)));
    assert!(matches!(
        r.observe(c.attempt, true, true, 50),
        Ok(Progress::Ready)
    ));
    assert!(matches!(
        r.fail(c.attempt, Failure::Timeout, 50),
        Err(Error::Stale)
    ));
    drop(r);
    let mut r = app.open();
    let boot = r.begin(60).unwrap();
    assert_eq!(boot.source, Source::Current);
    assert_eq!(boot.snapshot.id(), "C");
    assert!(r.report().is_none());
}

#[test]
fn expiry_skips_old_ota_and_bad_versions_stay_blocked() {
    let app = App::new();
    let mut r = app.stage();
    let c = r.begin(490).unwrap();
    let a = r.fail(c.attempt, Failure::Unhealthy, 500).unwrap();
    assert_eq!(a.source, Source::Builtin);
    assert_eq!(r.high_water(), 3);
    r.observe(a.attempt, true, true, 500).unwrap();
    assert_eq!(
        r.install(&app.release("C", "A", 6), 501),
        Err(Error::Replay)
    );
    assert_eq!(
        r.install(&app.release("D", "A", 7), 501),
        Err(Error::Expired)
    );
}

#[test]
fn corrupt_candidate_and_backup_follow_bounded_fallback_order() {
    let app = App::new();
    let mut r = app.stage();
    for id in ["B", "C"] {
        let hex = hash(format!("globalThis.boot='{id}'").as_bytes());
        fs::write(app.dir.join("local/objects").join(hex), "bad").unwrap();
    }
    assert_eq!(r.begin(20).unwrap().snapshot.id(), "A");
    for (id, fallback) in [("C", "B"), ("B", "A")] {
        let report = r.report().unwrap();
        assert_eq!(
            (
                report.snapshot_id.as_str(),
                report.fallback.as_str(),
                report.reason
            ),
            (id, fallback, Failure::InvalidFiles)
        );
        r.acknowledge(report.attempt).unwrap();
    }
    assert_eq!(r.high_water(), 4);
    assert!(r.report().is_none());
}

#[test]
fn late_gpu_signal_does_not_start_or_lose_the_fallback() {
    let app = App::new();
    drop(app.stage());
    let mut cfg = app.config();
    cfg.timeout = Duration::from_nanos(1);
    let mut r = Recovery::open(cfg).unwrap();
    let boot = r.begin(20).unwrap();
    std::thread::sleep(Duration::from_millis(2));
    assert!(!r.presented(boot.attempt, true, 20).unwrap());
    assert_eq!(r.presented(boot.attempt, true, 20), Err(Error::Stale));
    drop(r);
    let mut r = app.open();
    assert_eq!(r.report().unwrap().reason, Failure::Timeout);
    let b = r.begin(23).unwrap();
    assert_eq!(b.snapshot.id(), "B");
    assert!(!r.presented(b.attempt, false, 23).unwrap());
    assert!(r.presented(b.attempt, true, 23).unwrap());
    assert_eq!(r.high_water(), 4);
    drop(r);
    assert_eq!(app.open().begin(24).unwrap().snapshot.id(), "B");
}

#[test]
fn timeout_interruption_and_replay_cannot_advance_twice() {
    let app = App::new();
    drop(app.stage());
    let mut cfg = app.config();
    cfg.timeout = Duration::from_nanos(1);
    let mut r = Recovery::open(cfg).unwrap();
    let boot = r.begin(20).unwrap();
    std::thread::sleep(Duration::from_millis(2));
    let Progress::Restart(b) = r.observe(boot.attempt, true, true, 20).unwrap() else {
        panic!("늦은 신호 수락")
    };
    assert_eq!(b.snapshot.id(), "B");
    assert_eq!(r.report().unwrap().reason, Failure::Timeout);
    drop(r);
    let mut r = app.open();
    assert_eq!(r.begin(23).unwrap().snapshot.id(), "A");
    assert_eq!(r.high_water(), 4);
}

#[test]
fn forged_or_incompatible_approvals_cannot_replace_the_active_snapshot() {
    let app = App::new();
    let mut r = app.open();
    let dir = app.release("B", "A", 1);
    let original = fs::read_to_string(dir.join("release.json")).unwrap();
    fs::write(dir.join("release.json"), original.replace("500", "501")).unwrap();
    assert_eq!(r.install(&dir, 15), Err(Error::Signature));
    for (field, value) in [
        ("channel", json!("test")),
        ("dataVersion", json!("db2")),
        ("keyId", json!("other")),
        ("releaseSchemaVersion", json!("1")),
        ("sequence", json!(2)),
        ("graphSha256", json!("0".repeat(64))),
        ("baseSha256", json!("1".repeat(64))),
        ("snapshotId", json!("changed")),
        ("extra", json!(true)),
    ] {
        let mut obj: Value = serde_json::from_str(&original).unwrap();
        obj[field] = value;
        app.sign(&dir, obj.to_string().as_bytes());
        assert!(r.install(&dir, 15).is_err(), "{field}");
    }
    for s in [
        original.replacen('{', "{\"channel\":\"stable\",", 1),
        "[]".into(),
    ] {
        app.sign(&dir, s.as_bytes());
        assert_eq!(r.install(&dir, 15), Err(Error::Format));
    }
    app.sign(&dir, original.as_bytes());
    let hex = hash(b"globalThis.boot='B'");
    fs::write(dir.join("objects").join(hex), b"invalid").unwrap();
    assert!(matches!(r.install(&dir, 15), Err(Error::Graph(_))));
    assert_eq!(r.high_water(), 0);
    assert_eq!(r.begin(20).unwrap().snapshot.id(), "A");
}

#[test]
fn exclusive_owner_and_lost_state_do_not_reset_the_sequence() {
    let app = App::new();
    let r = app.stage();
    assert!(matches!(Recovery::open(app.config()), Err(Error::Busy)));
    drop(r);
    let mut cfg = app.config();
    cfg.channel = "other".into();
    assert!(matches!(Recovery::open(cfg), Err(Error::Incompatible)));
    fs::remove_file(app.dir.join("local/state.json")).unwrap();
    assert!(matches!(Recovery::open(app.config()), Err(Error::State)));
}

#[test]
fn torn_or_missing_records_allow_only_builtin_without_replacing_storage() {
    let app = App::new();
    drop(app.stage());
    let path = app.dir.join("local/state.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    record["state"]["highWater"] = json!(0);
    for data in [Some(record.to_string()), Some("{".into()), None] {
        if let Some(raw) = &data {
            fs::write(&path, raw).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
        let mut r = Recovery::open_or_builtin(app.config()).unwrap();
        assert!(r.builtin_only());
        assert_eq!(r.install(&app.dir.join("B"), 40), Err(Error::State));
        let a = r.begin(40).unwrap();
        assert_eq!(a.snapshot.id(), "A");
        assert!(matches!(
            r.observe(a.attempt, true, true, 42),
            Ok(Progress::Ready)
        ));
        assert_eq!(fs::read_to_string(&path).ok(), data);
    }
}

#[test]
fn interrupted_object_copy_does_not_advance_the_activation_pointer() {
    let app = App::new();
    let mut r = app.open();
    let b = app.release("B", "A", 1);
    let pending = app.dir.join("local/graphs/.pending");
    fs::create_dir(&pending).unwrap();
    assert!(matches!(r.install(&b, 10), Err(Error::Io(_))));
    assert_eq!(r.high_water(), 0);
    drop(r);
    let mut r = app.open();
    let a = r.begin(20).unwrap();
    assert_eq!(a.source, Source::Builtin);
    r.observe(a.attempt, true, true, 20).unwrap();
    fs::remove_dir(pending).unwrap();
    r.install(&b, 21).unwrap();
    assert_eq!(r.begin(21).unwrap().snapshot.id(), "B");
}

#[cfg(feature = "local-publisher")]
#[path = "recovery/publisher.rs"]
mod publisher;

#[cfg(feature = "local-publisher")]
#[path = "recovery/stream.rs"]
mod stream;

#[path = "recovery/commit.rs"]
mod commit;

#[path = "recovery/space.rs"]
mod space;
