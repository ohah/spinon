use super::*;
use spinon_ota::publisher::{publish, pull};

fn publisher(app: &App, base: &str) -> Config {
    let mut config = app.config();
    config.root = app.dir.join("registry");
    config.builtin = app.dir.join(base);
    config
}

#[test]
fn concurrent_updates_cannot_overwrite_the_winner() {
    let app = App::new();
    let config = publisher(&app, "A");
    let b = app.release("B", "A", 1);
    let c = app.release("C", "A", 3);
    let gate = std::sync::Barrier::new(2);
    let submit = |p: &Path| {
        gate.wait();
        publish(&config, p, 10)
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
