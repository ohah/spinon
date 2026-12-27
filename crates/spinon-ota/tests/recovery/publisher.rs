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
