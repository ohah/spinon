use super::*;
use spinon_ota::transfer::{MAX_WIRE, Summary, measure, pack, pack_with_limit, unpack};
use std::io::{self, Read};

const TIME: Duration = Duration::from_secs(10);

fn bundle(app: &App, base: &str, dir: &Path) -> (Vec<u8>, Summary) {
    let mut config = app.config();
    config.builtin = app.dir.join(base);
    let mut bytes = Vec::new();
    let summary = pack(&config, dir, &mut bytes, 10).unwrap();
    assert_eq!(summary.wire_bytes, bytes.len() as u64);
    (bytes, summary)
}

fn attach(app: &App, dir: &Path, data: &[u8]) {
    let mut graph: Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let name = format!("asset-{}", graph["objects"].as_array().unwrap().len());
    let hex = hash(data);
    let object = format!("sha256:{hex}");
    fs::write(dir.join("objects").join(&hex), data).unwrap();
    graph["objects"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":object,"sizeBytes":data.len()}));
    graph["resources"].as_array_mut().unwrap().push(json!({
        "id":name,"objectId":object,"kind":"stylesheet","mediaType":"text/css"
    }));
    graph["chunks"][0]["resourceIds"]
        .as_array_mut()
        .unwrap()
        .push(json!(name));
    let raw = serde_json::to_vec(&graph).unwrap();
    fs::write(dir.join("manifest.json"), &raw).unwrap();
    if dir.join("release.json").exists() {
        let mut release: Value =
            serde_json::from_slice(&fs::read(dir.join("release.json")).unwrap()).unwrap();
        release["graphSha256"] = json!(hash(&raw));
        app.sign(dir, release.to_string().as_bytes());
    }
}

struct Split<'a>(&'a [u8], usize);
impl Read for Split<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(self.1);
        self.0.read(&mut buf[..n])
    }
}

fn offset(dir: &Path) -> usize {
    4 + 4
        + fs::metadata(dir.join("release.json")).unwrap().len() as usize
        + 64
        + 4
        + fs::metadata(dir.join("manifest.json")).unwrap().len() as usize
}

#[test]
fn budget_counts_the_signed_header_and_encoded_bytes_before_writing() {
    let app = App::new();
    let dir = app.release("B", "A", 1);
    let css = (0..500)
        .map(|i| format!(".p{i} {{ color: red }}\n"))
        .collect::<String>();
    attach(&app, &dir, css.as_bytes());
    let (original, report) = bundle(&app, "A", &dir);
    assert!(report.gzip_objects > 0);
    assert!(report.wire_bytes < report.fetched_bytes);
    let header = offset(&dir) as u64;
    let mut out = Vec::new();
    for limit in [
        0,
        1,
        header - 1,
        header,
        report.wire_bytes - 1,
        MAX_WIRE + 1,
    ] {
        out.clear();
        assert_eq!(
            pack_with_limit(&app.config(), &dir, &mut out, 10, limit),
            Err(Error::Size)
        );
        assert!(out.len() as u64 <= limit);
        assert!(original.starts_with(&out));
        if limit < header || limit > MAX_WIRE {
            assert!(out.is_empty());
        }
        if limit == header {
            assert_eq!(out.len() as u64, header);
        }
    }
    for limit in [report.wire_bytes, report.wire_bytes + 1, MAX_WIRE] {
        out.clear();
        assert_eq!(
            pack_with_limit(&app.config(), &dir, &mut out, 10, limit).unwrap(),
            report
        );
        assert_eq!(out, original);
    }
}

#[test]
fn unchanged_objects_still_require_a_signed_manifest() {
    let app = App::new();
    let dir = app.release("B", "A", 1);
    let base = app.config().builtin;
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(base.join("manifest.json")).unwrap()).unwrap();
    manifest["snapshotId"] = json!("B");
    let raw = serde_json::to_vec(&manifest).unwrap();
    let object = Path::new("objects").join(hash(b"globalThis.boot='A'"));
    fs::copy(base.join(&object), dir.join(&object)).unwrap();
    fs::write(dir.join("manifest.json"), &raw).unwrap();
    let mut release: Value =
        serde_json::from_slice(&fs::read(dir.join("release.json")).unwrap()).unwrap();
    release["graphSha256"] = json!(hash(&raw));
    app.sign(&dir, release.to_string().as_bytes());
    let (data, report) = bundle(&app, "A", &dir);
    let preview = measure(&app.config(), &dir, 10).unwrap();
    assert_eq!(preview.summary, report);
    assert_eq!(data.len(), offset(&dir));
    assert_eq!(preview.sizes.metadata_bytes, report.wire_bytes);
    assert_eq!(preview.sizes.payload_bytes, 0);
    assert_eq!(preview.sizes.gzip_savings_bytes, 0);
    assert_eq!(preview.sizes.target_bytes, preview.sizes.reused_bytes);
    assert_eq!(
        preview.sizes.target_bytes,
        b"globalThis.boot='A'".len() as u64
    );
}

#[test]
fn mixed_delta_reuses_the_verified_base_and_rolls_back_after_reopen() {
    let app = App::new();
    let common = b".shared { color: red; }";
    attach(&app, &app.dir.join("A"), common);
    let b = app.release("B", "A", 1);
    attach(&app, &b, common);
    attach(&app, &b, b"");
    let css = (0..500)
        .map(|i| format!(".a{i} {{ font-size:{i}px }}\n"))
        .collect::<String>();
    attach(&app, &b, css.as_bytes());
    let (bytes, summary) = bundle(&app, "A", &b);
    assert_eq!(
        (
            summary.reused_objects,
            summary.fetched_objects,
            summary.gzip_objects
        ),
        (1, 3, 1)
    );
    let preview = measure(&app.config(), &b, 10).unwrap();
    assert_eq!(preview.summary, summary);
    let sizes = preview.sizes;
    assert_eq!(sizes.reused_bytes, common.len() as u64);
    assert_eq!(
        sizes.target_bytes,
        sizes.reused_bytes + summary.fetched_bytes
    );
    assert_eq!(sizes.metadata_bytes, (offset(&b) + 3 * 5) as u64);
    assert_eq!(
        sizes.payload_bytes,
        bytes.len() as u64 - sizes.metadata_bytes
    );
    assert_eq!(
        sizes.gzip_savings_bytes,
        summary.fetched_bytes - sizes.payload_bytes
    );
    assert!(sizes.gzip_savings_bytes > 0);
    assert!(!bytes.windows(common.len()).any(|s| s == common));
    assert_eq!(bytes, bundle(&app, "A", &b).0);
    let out = app.dir.join("out");
    assert_eq!(
        unpack(&app.config(), Split(&bytes, 3), &out, TIME, || Ok(10)).unwrap(),
        summary
    );
    for file in ["manifest.json", "release.json", "release.sig"] {
        assert_eq!(
            fs::read(out.join(file)).unwrap(),
            fs::read(b.join(file)).unwrap()
        );
    }
    for file in fs::read_dir(b.join("objects")).unwrap() {
        let file = file.unwrap();
        assert_eq!(
            fs::read(out.join("objects").join(file.file_name())).unwrap(),
            fs::read(file.path()).unwrap()
        );
    }
    assert!(unpack(&app.config(), &bytes[..], &out, TIME, || Ok(10)).is_err());
    let mut r = app.open();
    assert_eq!(
        r.install_stream(Split(&bytes, 1), TIME, || Ok(10)).unwrap(),
        summary
    );
    assert_eq!(r.install_stream(&[][..], TIME, || Ok(10)), Err(Error::Busy));
    let boot = r.begin(11).unwrap();
    assert_eq!(boot.snapshot.resource("asset-3"), Some(css.as_bytes()));
    assert_eq!(boot.snapshot.resource("asset-1"), Some(common.as_slice()));
    assert_eq!(
        boot.snapshot.javascript("a"),
        Some(b"globalThis.boot='B'".as_slice())
    );
    r.observe(boot.attempt, true, true, 11).unwrap();
    assert_eq!(
        r.install_stream(&bytes[..], TIME, || Ok(11)),
        Err(Error::Replay)
    );
    let c = app.release("C", "B", 3);
    attach(&app, &c, common);
    let (delta, expected) = bundle(&app, "B", &c);
    assert_eq!(expected.reused_objects, 1);
    r.install_stream(&delta[..], TIME, || Ok(13)).unwrap();
    assert_eq!(r.begin(14).unwrap().source, Source::Trial);
    drop(r);
    let mut r = app.open();
    let boot = r.begin(15).unwrap();
    assert_eq!(boot.source, Source::Restored);
    assert_eq!(boot.snapshot.id(), "B");
    assert_eq!(r.high_water(), 4);
    assert_eq!(r.report().unwrap().reason, Failure::Interrupted);
}

#[test]
fn invalid_frames_never_change_the_activation_record() {
    let app = App::new();
    let b = app.release("B", "A", 1);
    attach(
        &app,
        &b,
        &(0..400)
            .map(|i| format!(".x{i} {{color:green}}"))
            .collect::<String>()
            .into_bytes(),
    );
    let (bytes, summary) = bundle(&app, "A", &b);
    assert_eq!(summary.gzip_objects, 1);
    let mut r = app.open();
    let state = app.config().root.join("state.json");
    let old = fs::read(&state).unwrap();
    let frame = offset(&b);
    let compressed = frame + 5 + b"globalThis.boot='B'".len();
    assert_eq!(bytes[compressed], 1);
    let mut bad = Vec::new();
    for i in [
        0,
        1,
        4,
        7,
        8,
        frame - 1,
        frame + 1,
        compressed + 4,
        compressed + 5,
        bytes.len() - 8,
        bytes.len() - 1,
    ] {
        bad.push(bytes[..i].to_vec());
    }
    for i in [
        0,
        4,
        10,
        frame - 7,
        frame,
        frame + 1,
        frame + 5,
        compressed,
        compressed + 6,
        bytes.len() - 8,
        bytes.len() - 1,
    ] {
        let mut broken = bytes.clone();
        broken[i] ^= 0x80;
        bad.push(broken);
    }
    bad.push([bytes.as_slice(), &[0]].concat());
    for extra in [vec![0; 10], bytes[compressed + 5..].to_vec()] {
        let mut longer = bytes.clone();
        longer.extend(extra);
        let n = (longer.len() - compressed - 5) as u32;
        longer[compressed + 1..compressed + 5].copy_from_slice(&n.to_be_bytes());
        bad.push(longer);
    }
    let mut ratio = bytes.clone();
    ratio[compressed + 1..compressed + 5].copy_from_slice(&1u32.to_be_bytes());
    bad.push(ratio);
    for (i, invalid) in bad.iter().enumerate() {
        assert!(
            r.install_stream(invalid.as_slice(), TIME, || Ok(10))
                .is_err(),
            "{i}"
        );
        assert_eq!(r.high_water(), 0);
        assert_eq!(fs::read(&state).unwrap(), old);
        assert_eq!(
            fs::read_dir(app.config().root.join("objects"))
                .unwrap()
                .count(),
            0
        );
    }
    r.install_stream(&bytes[..], TIME, || Ok(10)).unwrap();
}

#[test]
fn expiration_during_commit_and_slow_reads_are_atomic() {
    let app = App::new();
    let (bytes, _) = bundle(&app, "A", &app.release("B", "A", 1));
    let mut r = app.open();
    let mut times = [10, 11, 500].into_iter();
    assert_eq!(
        r.install_stream(&bytes[..], TIME, || Ok(times.next().unwrap())),
        Err(Error::Expired)
    );
    assert_eq!(r.high_water(), 0);
    assert_eq!(
        r.install_stream(&bytes[..], Duration::ZERO, || Ok(10)),
        Err(Error::Format)
    );
    assert_eq!(
        r.install_stream(&bytes[..], Duration::from_secs(301), || Ok(10)),
        Err(Error::Format)
    );
    struct Slow;
    impl Read for Slow {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            std::thread::sleep(Duration::from_millis(10));
            Ok(0)
        }
    }
    assert_eq!(
        r.install_stream(Slow, Duration::from_millis(2), || Ok(10)),
        Err(Error::Io(io::ErrorKind::TimedOut))
    );
    drop(r);
    assert_eq!(app.open().begin(11).unwrap().source, Source::Builtin);
}

#[test]
fn excessive_compression_uses_raw_and_corrupt_base_cannot_be_reused() {
    let app = App::new();
    let shared = b"old";
    attach(&app, &app.dir.join("A"), shared);
    let b = app.release("B", "A", 1);
    attach(&app, &b, shared);
    attach(&app, &b, &vec![0; 128 * 1024]);
    let (bytes, report) = bundle(&app, "A", &b);
    assert_eq!(report.gzip_objects, 0);
    let sizes = measure(&app.config(), &b, 10).unwrap().sizes;
    assert_eq!(sizes.payload_bytes, report.fetched_bytes);
    assert_eq!(sizes.gzip_savings_bytes, 0);
    let mut r = app.open();
    fs::write(app.dir.join("A/objects").join(hash(shared)), b"bad").unwrap();
    assert!(r.install_stream(&bytes[..], TIME, || Ok(15)).is_err());
    assert_eq!(r.high_water(), 0);
}

#[test]
fn quota_and_newer_state_at_activation_leave_the_old_pointer_untouched() {
    let app = App::new();
    let b = app.release("B", "A", 1);
    let (bytes, _) = bundle(&app, "A", &b);
    let mut r = app.open();
    let state = app.config().root.join("state.json");
    let original = fs::read(&state).unwrap();
    r.set_staging_limit(0);
    assert_eq!(
        r.install_stream(&bytes[..], TIME, || Ok(10)),
        Err(Error::InsufficientSpace)
    );
    assert_eq!(r.reclaim(false).unwrap(), Default::default());
    assert_eq!(fs::read(&state).unwrap(), original);
    r.set_staging_limit(u64::MAX);
    let a = r.begin(11).unwrap();
    r.observe(a.attempt, true, true, 11).unwrap();
    let current = fs::read(&state).unwrap();
    let mut replaced = false;
    let graphs = app.config().root.join("graphs");
    assert_eq!(
        r.install_stream(&bytes[..], TIME, || {
            if !replaced
                && fs::read_dir(&graphs)
                    .unwrap()
                    .any(|f| f.unwrap().file_name() != ".pending")
            {
                replaced = true;
                fs::write(&state, &original).unwrap();
            }
            Ok(11)
        }),
        Err(Error::State)
    );
    assert!(replaced);
    assert_eq!(fs::read(&state).unwrap(), original);
    assert_eq!(r.high_water(), 0);
    assert_eq!(r.reclaim(true), Err(Error::State));
    fs::write(&state, current).unwrap();
    let stats = r.reclaim(true).unwrap();
    assert_eq!((stats.graphs, stats.objects), (1, 1));
    r.install_stream(&bytes[..], TIME, || Ok(12)).unwrap();
    assert_eq!(r.begin(12).unwrap().snapshot.id(), "B");
}

#[test]
fn packaged_graph_pins_base_across_stream_reclaim_and_interrupted_trial() {
    let app = App::new();
    let a = app.dir.join("A");
    let common = b".app{color:blue}";
    attach(&app, &a, common);
    let b = app.release("B", "A", 1);
    attach(&app, &b, common);
    let (wire, expected) = bundle(&app, "A", &b);
    let body = fs::read(a.join("manifest.json")).unwrap();
    let objects = fs::read_dir(a.join("objects"))
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
            )
        })
        .collect::<std::collections::HashMap<_, _>>();
    fs::remove_dir_all(&a).unwrap();
    let open = || Recovery::open_embedded(app.config(), body.clone(), objects.clone()).unwrap();
    let mut damaged = objects.clone();
    damaged.values_mut().next().unwrap().push(0);
    assert!(Recovery::open_embedded(app.config(), body.clone(), damaged).is_err());
    let mut extra = objects.clone();
    extra.insert(hash(b"unused"), b"unused".to_vec());
    assert!(Recovery::open_embedded(app.config(), body.clone(), extra).is_err());
    let mut wrong = app.config();
    wrong.host.runtime_id = "other".into();
    assert!(Recovery::open_embedded(wrong, body.clone(), objects.clone()).is_err());
    let mut r = open();
    assert_eq!(
        r.install_stream(&wire[..], TIME, || Ok(10)).unwrap(),
        expected
    );
    assert_eq!(expected.reused_objects, 1);
    r.reclaim(false).unwrap();
    assert_eq!(r.begin(11).unwrap().snapshot.id(), "B");
    drop(r);
    let mut r = open();
    let boot = r.begin(12).unwrap();
    assert_eq!(boot.source, Source::Builtin);
    assert_eq!(boot.snapshot.resource("asset-1"), Some(common.as_slice()));
    assert_eq!(r.report().unwrap().reason, Failure::Interrupted);
}

#[path = "stream/commit.rs"]
mod commit;
#[path = "stream/entry.rs"]
mod entry;
#[path = "stream/limit.rs"]
mod limit;
#[cfg(unix)]
#[path = "stream/restart.rs"]
mod restart;

#[test]
fn finished_file_matches_the_stream_and_a_refused_limit_leaves_no_output() {
    use spinon_ota::publisher::pack_file;
    let app = App::new();
    let dir = app.release("B", "A", 1);
    let (body, report) = bundle(&app, "A", &dir);
    let config = app.config();
    let path = app.dir.join("release.spu");
    let entries = || fs::read_dir(&app.dir).unwrap().count();
    let before = entries();
    assert_eq!(
        pack_file(&config, &dir, &path, 10, report.wire_bytes - 1),
        Err(Error::Size)
    );
    assert!(!path.try_exists().unwrap());
    assert_eq!(entries(), before);
    assert_eq!(
        pack_file(&config, &dir, &path, 10, report.wire_bytes).unwrap(),
        report
    );
    assert_eq!(fs::read(&path).unwrap(), body);
    assert!(matches!(
        pack_file(&config, &dir, &path, 10, MAX_WIRE),
        Err(Error::Io(io::ErrorKind::AlreadyExists))
    ));
    assert_eq!(fs::read(&path).unwrap(), body);
    assert_eq!(entries(), before + 1);
}
