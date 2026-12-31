//! 앱에서 시작할 수 없는 매니페스트에는 새 객체를 요청하지 않는다.
use super::*;
use spinon_ota::publisher::publish;
use std::io::Cursor;

struct Input {
    dir: PathBuf,
    valid: Vec<u8>,
    invalid: Vec<u8>,
    signed_end: usize,
    header: usize,
}

fn input(app: &App, change: &str) -> Input {
    let dir = app.release("B", "A", 1);
    let (valid, _) = bundle(app, "A", &dir);
    let payload = &valid[offset(&dir)..];
    assert!(!payload.is_empty());
    let read = |name| fs::read(dir.join(name)).unwrap();
    let mut manifest: Value = serde_json::from_slice(&read("manifest.json")).unwrap();
    let mut release: Value = serde_json::from_slice(&read("release.json")).unwrap();
    match change {
        "id" => manifest["snapshotId"] = json!("C"),
        "feature" => manifest["features"][0]["id"] = json!("another"),
        "host" => manifest["runtimeId"] = json!("r2"),
        "entry" => manifest["features"][0]["entryChunkId"] = json!("missing"),
        "hash" => manifest["features"][0]["id"] = json!("other"),
        "signature" => release["channel"] = json!("other"),
        _ => unreachable!(),
    }
    let body = serde_json::to_vec(&manifest).unwrap();
    if change != "hash" {
        release["graphSha256"] = json!(hash(&body));
    }
    fs::write(dir.join("manifest.json"), &body).unwrap();
    app.sign(&dir, release.to_string().as_bytes());
    let mut sig = read("release.sig");
    if change == "signature" {
        sig[0] ^= 1;
    }
    let message = read("release.json");
    let signed_end = 4 + 4 + message.len() + 64;
    let header = signed_end + 4 + body.len();
    let mut invalid = b"SPU1".to_vec();
    invalid.extend((message.len() as u32).to_be_bytes());
    invalid.extend(message);
    invalid.extend(sig);
    invalid.extend((body.len() as u32).to_be_bytes());
    invalid.extend(body);
    assert_eq!(invalid.len(), header);
    invalid.extend(payload);
    Input {
        dir,
        valid,
        invalid,
        signed_end,
        header,
    }
}

// 절단과 끝 확인 요청도 구별하려고 바이트 수와 요청 횟수를 함께 센다.
struct Probe<'a> {
    bytes: Cursor<&'a [u8]>,
    header: usize,
    after: usize,
    split: usize,
}
impl Read for Probe<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.bytes.position() >= self.header as u64 {
            self.after += 1;
        }
        let n = buf.len().min(self.split);
        self.bytes.read(&mut buf[..n])
    }
}

#[test]
fn incompatible_targets_never_request_payload_and_keep_the_sequence() {
    let mut mismatches = Vec::new();
    for change in ["id", "feature"] {
        let app = App::new();
        let input = input(&app, change);
        let mut recovery = app.open();
        let root = app.config().root;
        let state_file = root.join("state.json");
        let state = state_file
            .try_exists()
            .unwrap()
            .then(|| fs::read(&state_file).unwrap());
        let out = app.dir.join("out");
        for mode in ["install", "unpack"] {
            for (shape, split) in [("full", usize::MAX), ("byte", 1), ("cut", 7), ("marker", 5)] {
                let mut wire = input.invalid.clone();
                if shape == "cut" {
                    wire.truncate(input.header);
                } else if shape == "marker" {
                    wire[input.header] = 255;
                }
                let mut probe = Probe {
                    bytes: Cursor::new(&wire),
                    header: input.header,
                    after: 0,
                    split,
                };
                let result = if mode == "install" {
                    recovery.install_stream(&mut probe, TIME, || Ok(10))
                } else {
                    unpack(&app.config(), &mut probe, &out, TIME, || Ok(10))
                };
                let used = probe.bytes.position() as usize;
                println!(
                    "검사 {change} {mode} {shape} 헤더={} 읽음={used} 이후요청={} 결과={result:?}",
                    input.header, probe.after
                );
                if result != Err(Error::Incompatible) || used != input.header || probe.after != 0 {
                    mismatches.push((change, mode, shape));
                }
                assert!(!out.exists());
                assert_eq!(recovery.high_water(), 0);
                assert!(recovery.report().is_none());
            }
        }
        if let Some(original) = state {
            assert_eq!(fs::read(&state_file).unwrap(), original);
        } else {
            assert!(!state_file.try_exists().unwrap());
        }
        for name in ["objects", "graphs"] {
            assert_eq!(fs::read_dir(root.join(name)).unwrap().count(), 0);
        }
        // 전송 한도가 헤더에서 끝나도 초과 바이트 확인으로 앞선 오류를 덮지 않는다.
        recovery.set_wire_limit(input.header as u64).unwrap();
        let limited = recovery.install_stream(&input.invalid[..], TIME, || Ok(10));
        if limited != Err(Error::Incompatible) {
            mismatches.push((change, "install", "limit"));
        }
        drop(recovery);
        let mut reopened = app.open();
        let report = reopened
            .install_stream(&input.valid[..], TIME, || Ok(10))
            .unwrap();
        assert_eq!(report.snapshot_id, "B");
        assert_eq!(reopened.high_water(), 1);
        drop(reopened);
        let trial = app.open().begin(11).unwrap();
        assert_eq!((trial.snapshot.id(), trial.source), ("B", Source::Trial));
    }
    assert_eq!(mismatches, []);
}

#[test]
fn incompatible_directory_precedes_missing_objects_and_cannot_publish() {
    for change in ["id", "feature"] {
        let app = App::new();
        let input = input(&app, change);
        fs::rename(input.dir.join("objects"), input.dir.join("held")).unwrap();
        let mut config = app.config();
        let mut recovery = app.open();
        assert_eq!(recovery.install(&input.dir, 10), Err(Error::Incompatible));
        assert_eq!(recovery.high_water(), 0);
        assert!(matches!(
            measure(&config, &input.dir, 10),
            Err(Error::Incompatible)
        ));
        let mut bytes = Vec::new();
        assert_eq!(
            pack(&config, &input.dir, &mut bytes, 10),
            Err(Error::Incompatible)
        );
        assert!(bytes.is_empty());
        config.root = app.dir.join("publish");
        assert!(matches!(
            publish(&config, &input.dir, 10),
            Err(Error::Incompatible)
        ));
        assert!(!config.root.exists());
    }
}

#[test]
fn signature_integrity_host_and_references_keep_their_own_errors() {
    for (change, expected) in [
        ("signature", Error::Signature),
        ("hash", Error::Integrity),
        ("host", Error::Graph(spinon_graph::Error::Incompatible)),
        ("entry", Error::Graph(spinon_graph::Error::Reference)),
    ] {
        let app = App::new();
        let input = input(&app, change);
        let mut packet = Cursor::new(&input.invalid);
        assert_eq!(
            app.open().install_stream(&mut packet, TIME, || Ok(10)),
            Err(expected)
        );
        let end = if change == "signature" {
            input.signed_end
        } else {
            input.header
        };
        assert_eq!(packet.position(), end as u64);
    }
}

#[test]
fn pull_and_reclaim_check_the_feature_before_opening_stored_objects() {
    use spinon_ota::publisher::{pull, reclaim};
    let app = App::new();
    let mut config = app.config();
    config.root = app.dir.join("publisher");
    // 채널에는 두 앱의 공통 기준 A와 main만 지원하는 후보 B가 있다.
    let path = config.builtin.join("manifest.json");
    let mut graph: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    graph["features"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"other","entryChunkId":"a"}));
    fs::write(&path, graph.to_string()).unwrap();
    let dir = app.release("B", "A", 1);
    publish(&config, &dir, 10).unwrap();
    let manifest: Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let hex = manifest["objects"][0]["id"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    let object = config.root.join("publisher-v1/objects").join(hex);
    let held = app.dir.join("held");
    fs::rename(&object, &held).unwrap();
    config.feature = "other".into();
    let out = app.dir.join("pull");
    assert!(matches!(pull(&config, &out, 11), Err(Error::Incompatible)));
    assert!(!out.exists());
    assert!(matches!(
        reclaim(std::slice::from_ref(&config), true),
        Err(Error::Incompatible)
    ));
    fs::rename(held, object).unwrap();
    config.feature = "main".into();
    assert!(pull(&config, &out, 11).unwrap().is_some());
    reclaim(&[config], true).unwrap();
}

#[test]
fn absent_builtin_feature_precedes_missing_files_and_embedded_bytes() {
    let app = App::new();
    let mut config = app.config();
    config.feature = "other".into();
    let body = fs::read(config.builtin.join("manifest.json")).unwrap();
    fs::rename(config.builtin.join("objects"), app.dir.join("held")).unwrap();
    assert!(matches!(
        Recovery::open(Config {
            feature: config.feature.clone(),
            ..app.config()
        }),
        Err(Error::Incompatible)
    ));
    assert!(matches!(
        Recovery::open_embedded(config, body, Default::default()),
        Err(Error::Incompatible)
    ));
}
