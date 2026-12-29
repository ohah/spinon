use super::*;
use spinon_ota::publisher::{publish, publish_with_limit, pull};
use spinon_ota::transfer::{MAX_WIRE, pack};

fn publisher(app: &App, base: &str) -> Config {
    let mut config = app.config();
    config.root = app.dir.join("registry");
    config.builtin = app.dir.join(base);
    config
}

#[test]
fn concurrent_updates_cannot_overwrite_the_winner() {
    race(false);
    race(true);
}

fn race(bounded: bool) {
    let app = App::new();
    let config = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let c = app.release("C", "A", 3);
    let gate = std::sync::Barrier::new(2);
    let submit = |p: &Path| {
        gate.wait();
        if bounded {
            publish_with_limit(&config, p, 10, MAX_WIRE)
        } else {
            publish(&config, p, 10)
        }
    };
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| submit(&b));
        let second = scope.spawn(|| submit(&c));
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    let winner = results.iter().flatten().next().unwrap();
    assert!(
        results
            .iter()
            .any(|r| matches!(r, Err(Error::Busy | Error::Stale)))
    );
    let loser = if winner.snapshot_id == "B" { &c } else { &b };
    assert_eq!(publish(&config, loser, 10), Err(Error::Stale));
    assert_eq!(
        pull(&config, &app.dir.join("winner"), 10)
            .unwrap()
            .map(|p| p.snapshot_id),
        Some(winner.snapshot_id.clone())
    );
}

fn store_files(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    for item in fs::read_dir(dir).unwrap() {
        let path = item.unwrap().path();
        if path.is_dir() {
            files.extend(store_files(&path));
        } else {
            files.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    files
}

#[test]
fn failed_wire_budget_preserves_new_and_existing_channels() {
    let app = App::new();
    let first = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let c = app.release("C", "B", 3);
    for invalid in [0, MAX_WIRE + 1, u64::MAX] {
        assert_eq!(
            publish_with_limit(&first, &b, 10, invalid),
            Err(Error::Size)
        );
    }
    assert_eq!(publish_with_limit(&first, &b, 500, 1), Err(Error::Expired));
    assert!(!first.root.exists());
    for (base, candidate, expected, sequence) in [("A", &b, "B", 1), ("B", &c, "C", 3)] {
        let config = publisher(&app, base);
        let mut bytes = Vec::new();
        let summary = pack(&config, candidate, &mut bytes, 10).unwrap();
        let size = bytes.len() as u64;
        assert_eq!(size, summary.wire_bytes);
        let snapshot = || config.root.exists().then(|| store_files(&config.root));
        let before = snapshot();
        for too_small in [1, size - 1] {
            assert_eq!(
                publish_with_limit(&config, candidate, 10, too_small),
                Err(Error::Size)
            );
            assert_eq!(snapshot(), before);
        }
        let published = publish_with_limit(&config, candidate, 10, size).unwrap();
        assert_eq!(published.sequence, sequence);
        assert_eq!(published.snapshot_id, expected);
        let saved = snapshot();
        assert_eq!(
            publish_with_limit(&config, candidate, 10, size),
            Err(Error::Stale)
        );
        assert_eq!(snapshot(), saved);
        let out = app.dir.join(format!("pulled-{expected}"));
        let pulled = pull(&config, &out, 10).unwrap().unwrap();
        assert_eq!(pulled.snapshot_id, expected);
        let mut received = Vec::new();
        pack(&config, &out, &mut received, 10).unwrap();
        assert_eq!(received, bytes);
    }
}

#[test]
fn limited_publication_validates_contents_before_encoding() {
    let app = App::new();
    let config = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let object = fs::read_dir(b.join("objects"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let original = fs::read(&object).unwrap();
    fs::write(&object, b"bad").unwrap();
    assert_eq!(
        publish_with_limit(&config, &b, 10, 1),
        Err(Error::Graph(spinon_graph::Error::Integrity))
    );
    fs::write(&object, original).unwrap();
    let sig = b.join("release.sig");
    let mut bytes = fs::read(&sig).unwrap();
    bytes[0] ^= 1;
    fs::write(sig, bytes).unwrap();
    assert_eq!(
        publish_with_limit(&config, &b, 10, 1),
        Err(Error::Signature)
    );
    assert!(!config.root.exists());
}

#[test]
fn sequential_packages_install_without_the_original_builds() {
    let app = App::new();
    let a = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let first = publish(&a, &b, 10).unwrap();
    assert_eq!((first.written_objects, first.reused_objects), (1, 0));
    let next = publisher(&app, "B");
    assert_eq!(
        publish(&next, &app.release("reserved", "B", 2), 10),
        Err(Error::Replay)
    );
    let c = app.release("C", "B", 3);
    publish(&next, &c, 10).unwrap();
    fs::remove_dir_all(&b).unwrap();
    fs::remove_dir_all(&c).unwrap();
    let mut recovery = app.open();
    let mut config = a;
    for name in ["B", "C"] {
        let out = app.dir.join(format!("download-{name}"));
        assert_eq!(
            pull(&config, &out, 20)
                .unwrap()
                .map(|p| p.snapshot_id)
                .as_deref(),
            Some(name)
        );
        assert_eq!(
            pull(&config, &out, 20),
            Err(Error::Io(std::io::ErrorKind::AlreadyExists))
        );
        recovery.install(&out, 20).unwrap();
        let boot = recovery.begin(21).unwrap();
        assert_eq!(boot.snapshot.id(), name);
        assert!(matches!(
            recovery.observe(boot.attempt, true, true, 22),
            Ok(Progress::Ready)
        ));
        config.builtin = out;
    }
    let out = app.dir.join("latest");
    assert_eq!(pull(&config, &out, 22), Ok(None));
    assert!(!out.exists());
}

#[test]
fn channel_heads_are_independent_and_identical_objects_are_reused() {
    let app = App::new();
    let stable = publisher(&app, "A");
    let mut beta = publisher(&app, "A");
    beta.channel = "beta".into();
    let b = app.release("B", "A", 1);
    publish(&stable, &b, 10).unwrap();
    assert_eq!(publish(&beta, &b, 10), Err(Error::Incompatible));
    assert_eq!(pull(&beta, &app.dir.join("unknown"), 20), Err(Error::Stale));
    let file = b.join("release.json");
    let mut body: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    body["channel"] = json!("beta");
    app.sign(&b, &serde_json::to_vec(&body).unwrap());
    let saved = publish(&beta, &b, 20).unwrap();
    assert_eq!((saved.written_objects, saved.reused_objects), (0, 1));
    let copy = app.dir.join("copy");
    pull(&stable, &copy, 20).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&fs::read(copy.join("release.json")).unwrap()).unwrap()["channel"],
        "stable"
    );
}

#[test]
fn rejection_preserves_the_head_and_corruption_is_not_a_new_channel() {
    let app = App::new();
    let config = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    assert_eq!(publish(&config, &b, 500), Err(Error::Expired));
    let mut wrong = publisher(&app, "A");
    wrong.host.runtime_id = "other".into();
    assert_eq!(
        publish(&wrong, &b, 20),
        Err(Error::Graph(spinon_graph::Error::Incompatible))
    );
    let mut wrong = publisher(&app, "A");
    wrong.public_key[0] ^= 1;
    assert_eq!(publish(&wrong, &b, 20), Err(Error::Signature));
    let manifest = b.join("manifest.json");
    let bytes = fs::read(&manifest).unwrap();
    fs::write(&manifest, b"{}").unwrap();
    assert_eq!(publish(&config, &b, 20), Err(Error::Integrity));
    fs::write(&manifest, bytes).unwrap();
    publish(&config, &b, 20).unwrap();
    let next = publisher(&app, "B");
    let c = app.release("C", "B", 3);
    let corrupt = fs::read_dir(c.join("objects"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(corrupt, b"broken").unwrap();
    assert_eq!(
        publish(&next, &c, 20),
        Err(Error::Graph(spinon_graph::Error::Integrity))
    );
    assert_eq!(pull(&next, &app.dir.join("no-new"), 30), Ok(None));
    let out = app.dir.join("out");
    assert_eq!(pull(&config, &out, 500), Err(Error::Expired));
    let path = config.root.join("publisher-v1");
    let object = fs::read_dir(b.join("objects"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name();
    fs::write(path.join("objects").join(object), b"broken").unwrap();
    assert_eq!(
        pull(&config, &out, 30),
        Err(Error::Graph(spinon_graph::Error::Integrity))
    );
    assert!(!out.exists());
    let index = path.join("channels.json");
    fs::write(&index, b"{}").unwrap();
    assert_eq!(publish(&config, &b, 30), Err(Error::State));
    fs::remove_file(index).unwrap();
    assert_eq!(publish(&config, &b, 30), Err(Error::State));
}

#[test]
fn pull_reads_only_missing_objects_and_revalidates_the_base() {
    let app = App::new();
    let config = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(config.builtin.join("manifest.json")).unwrap()).unwrap();
    manifest["snapshotId"] = json!("B");
    let body = serde_json::to_vec(&manifest).unwrap();
    let hex = &manifest["objects"][0]["id"].as_str().unwrap()[7..];
    let source = config.builtin.join("objects").join(hex);
    fs::copy(&source, b.join("objects").join(hex)).unwrap();
    fs::write(b.join("manifest.json"), &body).unwrap();
    let mut header: Value =
        serde_json::from_slice(&fs::read(b.join("release.json")).unwrap()).unwrap();
    header["graphSha256"] = json!(hash(&body));
    app.sign(&b, &serde_json::to_vec(&header).unwrap());
    publish(&config, &b, 10).unwrap();
    fs::remove_file(config.root.join("publisher-v1/objects").join(hex)).unwrap();
    let pulled = pull(&config, &app.dir.join("out"), 10).unwrap().unwrap();
    assert_eq!((pulled.fetched_objects, pulled.reused_objects), (0, 1));
    fs::write(source, b"bad").unwrap();
    assert_eq!(
        pull(&config, &app.dir.join("bad"), 10),
        Err(Error::Graph(spinon_graph::Error::Integrity))
    );
}

fn orphan(store: &Path, section: &str, data: &[u8]) -> PathBuf {
    let path = store.join(section).join(hash(data));
    fs::write(&path, data).unwrap();
    path
}

#[test]
fn cleanup_keeps_each_channel_base_intermediate_and_shared_objects() {
    use spinon_ota::publisher::reclaim;
    let app = App::new();
    let stable = publisher(&app, "A");
    let registry = stable.root.join("publisher-v1");
    let b = app.release("B", "A", 1);
    let c = app.release("C", "B", 3);
    publish(&stable, &b, 10).unwrap();
    publish(&publisher(&app, "B"), &c, 10).unwrap();
    let mut beta = publisher(&app, "A");
    beta.channel = "beta".into();
    let d = app.release("D", "A", 1);
    let mut body: Value =
        serde_json::from_slice(&fs::read(d.join("release.json")).unwrap()).unwrap();
    body["channel"] = json!("beta");
    app.sign(&d, &serde_json::to_vec(&body).unwrap());
    publish(&beta, &d, 10).unwrap();
    for dir in [b, c, d] {
        fs::remove_dir_all(dir).unwrap();
    }
    let old_graph = orphan(&registry, "graphs", b"unused-manifest");
    let old_obj = orphan(&registry, "objects", b"unused-object");
    let path = registry.join("channels.json");
    let index = fs::read(&path).unwrap();
    assert_eq!(
        reclaim(std::slice::from_ref(&stable), true),
        Err(Error::State)
    );
    assert_eq!(
        reclaim(&[publisher(&app, "A"), publisher(&app, "A")], true),
        Err(Error::Format)
    );
    let mut configs = [beta, stable];
    configs[0].public_key[0] ^= 1;
    assert_eq!(reclaim(&configs, true), Err(Error::Signature));
    configs[0].public_key[0] ^= 1;
    for id in ["A", "B", "C", "D"] {
        let obj = registry
            .join("objects")
            .join(hash(format!("globalThis.boot='{id}'").as_bytes()));
        let saved = fs::read(&obj).unwrap();
        fs::write(&obj, b"bad").unwrap();
        assert!(reclaim(&configs, true).is_err());
        fs::write(&obj, saved).unwrap();
    }
    let preview = reclaim(&configs, false).unwrap();
    assert_eq!(
        (preview.objects, preview.graphs, preview.logical_bytes),
        (1, 1, 28)
    );
    assert!(old_obj.exists() && old_graph.exists());
    assert_eq!(reclaim(&configs, true).unwrap(), preview);
    assert_eq!(reclaim(&configs, true).unwrap(), Default::default());
    assert!(!old_obj.exists() && !old_graph.exists());
    assert_eq!(index, fs::read(&path).unwrap());
    for (cfg, id) in [(&configs[0], "D"), (&configs[1], "B")] {
        let out = app.dir.join(format!("after-{id}"));
        assert_eq!(pull(cfg, &out, 20).unwrap().unwrap().snapshot_id, id);
    }
    let mid = publisher(&app, "after-B");
    assert_eq!(
        pull(&mid, &app.dir.join("after-C"), 20)
            .unwrap()
            .unwrap()
            .snapshot_id,
        "C"
    );
}

#[test]
fn duplicate_channel_cannot_be_read_or_republished() {
    use spinon_ota::publisher::reclaim;
    use std::collections::BTreeMap;
    for escaped in [false, true] {
        let app = App::new();
        let a = publisher(&app, "A");
        let b = publisher(&app, "B");
        publish(&a, &app.release("B", "A", 1), 10).unwrap();
        let c = app.release("C", "B", 3);
        let store = a.root.join("publisher-v1");
        let orphan = orphan(&store, "objects", b"unreferenced");
        let index = store.join("channels.json");
        let original = fs::read_to_string(&index).unwrap();
        let value: Value = serde_json::from_str(&original).unwrap();
        let (key, entry) = value["channels"]
            .as_object()
            .unwrap()
            .iter()
            .next()
            .unwrap();
        let mut extra = entry.clone();
        let name = if escaped {
            extra["releases"] = json!([]);
            format!("\\u{:04x}{}", key.as_bytes()[0], &key[1..])
        } else {
            key.clone()
        };
        let input = original.replacen(
            "\"channels\":{",
            &format!("\"channels\":{{\"{name}\":{extra},"),
            1,
        );
        assert_ne!(input, original);
        assert_eq!(serde_json::from_str::<Value>(&input).unwrap(), value);
        fs::write(&index, &input).unwrap();
        let inventory = || {
            let mut files = BTreeMap::new();
            for dir in ["graphs", "objects"] {
                for item in fs::read_dir(store.join(dir)).unwrap() {
                    let path = item.unwrap().path();
                    files.insert(path.clone(), fs::read(path).unwrap());
                }
            }
            files
        };
        let before = inventory();
        let out = app.dir.join("received");
        let fetched = pull(&a, &out, 10);
        let sent = publish(&b, &c, 10);
        let bounded = publish_with_limit(&b, &c, 10, MAX_WIRE);
        assert_eq!(
            (fetched, sent, bounded),
            (Err(Error::State), Err(Error::State), Err(Error::State))
        );
        for apply in [false, true] {
            assert_eq!(reclaim(std::slice::from_ref(&a), apply), Err(Error::State));
        }
        assert!(!out.exists() && orphan.exists() && !store.join(".pending").exists());
        assert_eq!(fs::read_to_string(&index).unwrap(), input);
        assert_eq!(before, inventory());

        // 읽기에서 허용하는 공백도 삭제 직전에는 작성기가 쓴 원문과 구별한다.
        fs::write(&index, format!("{original}\n")).unwrap();
        assert_eq!(pull(&a, &out, 10).unwrap().unwrap().snapshot_id, "B");
        assert_eq!(reclaim(std::slice::from_ref(&a), true), Err(Error::State));
        assert!(orphan.exists());
        fs::write(&index, original).unwrap();
        assert_eq!(publish(&b, &c, 10).unwrap().sequence, 3);
        assert_eq!(
            pull(&b, &app.dir.join("retry"), 10)
                .unwrap()
                .unwrap()
                .snapshot_id,
            "C"
        );
    }
}

#[test]
fn cleanup_never_initializes_a_store_or_writes_with_untrusted_history() {
    use spinon_ota::publisher::reclaim;
    let app = App::new();
    let cfg = publisher(&app, "A");
    let registry = cfg.root.join("publisher-v1");
    let configs = std::slice::from_ref(&cfg);
    assert!(reclaim(configs, false).is_err());
    assert!(!cfg.root.exists());
    publish(&cfg, &app.release("B", "A", 1), 10).unwrap();
    let old = orphan(&registry, "objects", b"orphan");
    let lock = fs::File::open(registry.join("update.lock")).unwrap();
    lock.try_lock().unwrap();
    assert_eq!(reclaim(configs, true), Err(Error::Busy));
    drop(lock);
    let path = registry.join("channels.json");
    let original = fs::read(&path).unwrap();
    let decoded: Value = serde_json::from_slice(&original).unwrap();
    let key = decoded["channels"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let duplicate = std::str::from_utf8(&original).unwrap().replacen(
        "\"channels\":{",
        &format!("\"channels\":{{\"{key}\":{},", decoded["channels"][key]),
        1,
    );
    assert_eq!(serde_json::from_str::<Value>(&duplicate).unwrap(), decoded);
    fs::write(&path, duplicate).unwrap();
    assert_eq!(reclaim(configs, true), Err(Error::State));
    fs::write(&path, b"broken").unwrap();
    assert_eq!(reclaim(configs, true), Err(Error::State));
    fs::write(&path, original).unwrap();
    fs::remove_file(registry.join("initialized")).unwrap();
    assert!(reclaim(configs, true).is_err());
    assert!(old.exists());
}
