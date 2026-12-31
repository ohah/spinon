use serde_json::{Value, json};
use spinon_graph::{Error, Host, Loader, MAX_MANIFEST, MAX_OBJECT};
use std::collections::HashMap;
use std::io::{self, Cursor, ErrorKind};

type Files = HashMap<String, Vec<u8>>;

fn fixture() -> (Loader, Value, Files) {
    let mut sample: Value = serde_json::from_str(include_str!("fixtures/graph.json")).unwrap();
    let mut graph = sample["graph"].take();
    let (platform, architecture) = if cfg!(target_os = "ios") {
        ("ios", "arm64")
    } else {
        ("android", "arm64-v8a")
    };
    graph["target"] = json!({ "platform": platform, "architecture": architecture });
    let host = Host {
        application_id: "net.example.app".into(),
        platform: platform.into(),
        architecture: architecture.into(),
        runtime_id: "runtime:fixture".into(),
    };
    let mut files = HashMap::new();
    for resource in graph["resources"].as_array().unwrap() {
        let id = resource["objectId"]
            .as_str()
            .unwrap()
            .strip_prefix("sha256:")
            .unwrap();
        let bytes = sample["content"][resource["id"].as_str().unwrap()]
            .as_str()
            .unwrap()
            .as_bytes();
        files.insert(id.into(), bytes.to_vec());
    }
    (Loader::new(host), graph, files)
}

fn reject(body: &[u8]) -> Error {
    let (mut loader, _, _) = fixture();
    let result = loader.load(body, |_| -> io::Result<&[u8]> {
        panic!("검증 전 객체 읽기")
    });
    let error = result.err().expect("유효하지 않은 입력을 거절해야 합니다");
    assert!(loader.active().is_none());
    error
}

#[test]
fn shared_cycle_exact_edges_and_resources() {
    let (mut loader, graph, files) = fixture();
    let mut reads = 0;
    let snapshot = loader
        .load(graph.to_string().as_bytes(), |key| {
            reads += 1;
            Ok(files[key].as_slice())
        })
        .unwrap();
    assert_eq!(reads, files.len());
    assert_eq!(snapshot.id(), "snapshot:one");
    assert_eq!(snapshot.entry("feed"), Some("chunk:feed"));
    assert_eq!(snapshot.entry("account"), Some("chunk:account"));
    assert_eq!(snapshot.entry("other"), None);
    for kind in ["static", "dynamic"] {
        assert_eq!(
            snapshot.resolve("chunk:feed", "./shared.js", kind),
            Some("chunk:shared")
        );
    }
    assert_eq!(
        snapshot.resolve("chunk:account", "./shared.js", "dynamic"),
        None
    );
    assert_eq!(
        snapshot.resolve("chunk:account", "./shared.js", "static"),
        Some("chunk:shared")
    );
    assert_eq!(
        snapshot.resolve("chunk:shared", "./feed.js", "static"),
        Some("chunk:feed")
    );
    assert_eq!(
        snapshot.resolve("chunk:feed", "./x/../shared.js", "static"),
        None
    );
    assert_eq!(
        snapshot.resolve("chunk:other", "./shared.js", "static"),
        None
    );
    let detail = snapshot
        .resolve("chunk:feed", "./feed-detail.js", "dynamic")
        .unwrap();
    assert_eq!(
        snapshot.javascript(detail).unwrap(),
        "export const detail = '상세';".as_bytes()
    );
    assert_eq!(snapshot.resource("resource:cover").unwrap(), b"image-bytes");
    assert_eq!(
        snapshot.resource("resource:font-body").unwrap(),
        b"font-bytes"
    );
    assert_eq!(
        snapshot.resource("resource:feed-tokens").unwrap(),
        b":root {color: teal}"
    );
    assert!(snapshot.javascript("chunk:missing").is_none());
    assert!(snapshot.resource("resource:missing").is_none());
}

#[test]
fn exact_integer_version_and_strict_records() {
    let (_, graph, _) = fixture();
    let body = graph.to_string();
    for v in ["null", "true", "1.0", "1e0", "-1", "\"1\"", "[]", "{}"] {
        let value = body.replace(
            "\"graphSchemaVersion\":1",
            &format!("\"graphSchemaVersion\":{v}"),
        );
        assert_eq!(reject(value.as_bytes()), Error::Format);
    }
    for v in [0, 2, u64::MAX] {
        let mut value = graph.clone();
        value["graphSchemaVersion"] = v.into();
        assert_eq!(reject(value.to_string().as_bytes()), Error::Version);
    }
    for malformed in [
        body.replace("\"graphSchemaVersion\":1,", ""),
        body.replace(
            "\"graphSchemaVersion\":1",
            "\"graphSchemaVersion\":1,\"graphSchemaVersion\":1",
        ),
        body.replace(
            "\"kind\":\"asset-url\"",
            "\"kind\":\"asset-url\",\"kind\":\"asset-url\"",
        ),
        body.replace("\"kind\":\"entry\"", "\"kind\":\"entry\",\"extra\":1"),
        body.replace("\"kind\":\"entry\"", "\"kind\":{\"entry\":null}"),
        format!("{body} {{}}"),
    ] {
        assert_eq!(reject(malformed.as_bytes()), Error::Format);
    }
    for path in [
        "/target",
        "/features/0",
        "/chunks/0",
        "/chunks/0/dependencies/0",
        "/resources/3/references/0",
        "/objects/0",
    ] {
        let mut value = graph.clone();
        let dest = value.pointer_mut(path).unwrap();
        *dest = Value::Array(dest.as_object().unwrap().values().cloned().collect());
        assert_eq!(reject(value.to_string().as_bytes()), Error::Format);
    }
    assert_eq!(reject(&vec![0; MAX_MANIFEST + 1]), Error::Limit);
}

#[test]
fn host_and_invalid_graph_before_read() {
    let (_, graph, _) = fixture();
    for path in [
        "/applicationId",
        "/runtimeId",
        "/target/platform",
        "/target/architecture",
    ] {
        let mut value = graph.clone();
        *value.pointer_mut(path).unwrap() = json!("other");
        assert_eq!(reject(value.to_string().as_bytes()), Error::Incompatible);
    }
    for field in ["features", "chunks", "resources", "objects"] {
        let mut value = graph.clone();
        let items = value[field].as_array_mut().unwrap();
        items.push(items[0].clone());
        assert_eq!(reject(value.to_string().as_bytes()), Error::Duplicate);
    }
    for (path, replacement, expected) in [
        ("/features", json!([]), Error::Reference),
        (
            "/features/0/entryChunkId",
            json!("chunk:shared"),
            Error::Reference,
        ),
        ("/features/0/id", json!(" "), Error::Identifier),
        (
            "/chunks/0/dependencies/2/chunkId",
            json!("chunk:feed"),
            Error::Module,
        ),
        (
            "/chunks/0/dependencies/1/chunkId",
            json!("missing"),
            Error::Reference,
        ),
        ("/chunks/0/dependencies/1/kind", json!("url"), Error::Module),
        ("/chunks/0/moduleFormat", json!("commonjs"), Error::Module),
        (
            "/chunks/0/javascriptResourceId",
            json!("resource:cover"),
            Error::Reference,
        ),
        (
            "/chunks/0/resourceIds/0",
            json!("missing"),
            Error::Reference,
        ),
        (
            "/chunks/0/resourceIds/0",
            json!("resource:feed-js"),
            Error::Reference,
        ),
        (
            "/resources/3/references/0/resourceId",
            json!("resource:cover"),
            Error::Reference,
        ),
        (
            "/resources/3/references/1/resourceId",
            json!("missing"),
            Error::Reference,
        ),
        (
            "/resources/3/references/1/resourceId",
            json!("resource:feed-css"),
            Error::Reference,
        ),
        ("/resources/3/objectId", json!("missing"), Error::Reference),
        ("/objects/0/id", json!("sha256:../file"), Error::Identifier),
        (
            "/objects/0/id",
            json!(format!("sha256:{}", "A".repeat(64))),
            Error::Identifier,
        ),
        ("/objects/0/sizeBytes", json!(MAX_OBJECT + 1), Error::Limit),
        ("/objects/0/sizeBytes", json!(-1), Error::Format),
        ("/objects/0/sizeBytes", json!(1.1), Error::Format),
        ("/objects/0/sizeBytes", json!("1"), Error::Format),
    ] {
        let mut value = graph.clone();
        *value.pointer_mut(path).unwrap() = replacement;
        assert_eq!(reject(value.to_string().as_bytes()), expected, "{path}");
    }
    for specifier in [
        "",
        "./",
        "react",
        "https://host/x",
        "/file",
        "file:///x",
        "./a\\b",
        "./a b",
    ] {
        let mut value = graph.clone();
        value["chunks"][0]["dependencies"][0]["specifier"] = json!(specifier);
        assert_eq!(reject(value.to_string().as_bytes()), Error::Module);
    }
    let mut oversized = graph;
    for object in oversized["objects"].as_array_mut().unwrap() {
        object["sizeBytes"] = MAX_OBJECT.into();
    }
    assert_eq!(reject(oversized.to_string().as_bytes()), Error::Limit);
}

#[test]
fn unreachable_and_shared_objects() {
    let (mut loader, graph, files) = fixture();
    for field in ["chunks", "resources", "objects"] {
        let mut value = graph.clone();
        let mut item = value[field][0].clone();
        item["id"] = json!(format!("sha256:{}", "0".repeat(64)));
        value[field].as_array_mut().unwrap().push(item);
        assert_eq!(reject(value.to_string().as_bytes()), Error::Unreachable);
    }
    let mut value = graph;
    value["resources"][6]["objectId"] = value["resources"][5]["objectId"].clone();
    value["objects"].as_array_mut().unwrap().remove(6);
    let mut count = 0;
    let next = loader
        .load(value.to_string().as_bytes(), |key| {
            count += 1;
            Ok(files[key].as_slice())
        })
        .unwrap();
    assert_eq!(count, files.len() - 1);
    assert_eq!(
        next.resource("resource:cover"),
        next.resource("resource:font-body")
    );
}

#[test]
fn prepared_manifest_neither_activates_nor_reserves_an_id_until_objects_pass() {
    let (mut loader, mut graph, files) = fixture();
    loader
        .load(graph.to_string().as_bytes(), |id| Ok(files[id].as_slice()))
        .unwrap();
    graph["snapshotId"] = json!("snapshot:two");
    let mut abandoned = graph.clone();
    abandoned["features"][0]["id"] = json!("unused");
    {
        let candidate = loader.prepare(abandoned.to_string().as_bytes()).unwrap();
        assert_eq!(candidate.id(), "snapshot:two");
        assert!(candidate.entry("unused").is_some());
        assert!(candidate.entry("absent").is_none());
    }
    assert_eq!(loader.active().unwrap().id(), "snapshot:one");
    let same_id = graph.to_string();
    let candidate = loader.prepare(same_id.as_bytes()).unwrap();
    assert_eq!(candidate.entry("feed"), Some("chunk:feed"));
    assert!(matches!(
        candidate.load_bytes(|_, _| Ok(vec![0])),
        Err(Error::Integrity)
    ));
    assert_eq!(loader.active().unwrap().id(), "snapshot:one");
    // 위에서 실패한 객체 검사도 ID를 차지하지 않는다.
    let replacement = abandoned.to_string();
    let mut body = replacement.into_bytes();
    let candidate = loader.prepare(&body).unwrap();
    body.fill(0);
    let snapshot = candidate.load(|key| Ok(files[key].as_slice())).unwrap();
    assert_eq!(snapshot.id(), "snapshot:two");
    assert!(snapshot.entry("unused").is_some());
    assert!(matches!(
        loader.prepare(same_id.as_bytes()),
        Err(Error::ReusedSnapshot)
    ));
}

#[test]
fn failed_replacement_keeps_verified_content() {
    let (mut loader, mut graph, files) = fixture();
    let original = graph.to_string();
    loader
        .load(original.as_bytes(), |id| Ok(files[id].as_slice()))
        .unwrap();
    let last = graph["objects"][7]["id"].as_str().unwrap()[7..].to_owned();
    for candidate in ["snapshot:one", "snapshot:two"] {
        graph["snapshotId"] = json!(candidate);
        for (fault, error) in [
            ("short", Error::Integrity),
            ("long", Error::Integrity),
            ("corrupt", Error::Integrity),
            ("missing", Error::Read(ErrorKind::NotFound)),
        ] {
            let result = loader.load(graph.to_string().as_bytes(), |id| {
                let mut bytes = files[id].clone();
                if id == last {
                    match fault {
                        "short" => {
                            bytes.pop();
                        }
                        "long" => bytes.extend_from_slice(b"more"),
                        "corrupt" => bytes[0] ^= 1,
                        "missing" => return Err(ErrorKind::NotFound.into()),
                        _ => unreachable!(),
                    }
                }
                Ok(Cursor::new(bytes))
            });
            assert_eq!(result.err(), Some(error));
            let active = loader.active().unwrap();
            assert_eq!(active.id(), "snapshot:one");
            assert_eq!(active.javascript("chunk:account").unwrap(), files[&last]);
        }
    }
    loader
        .load(graph.to_string().as_bytes(), |id| Ok(files[id].as_slice()))
        .unwrap();
    graph["snapshotId"] = json!("snapshot:one");
    graph["features"][0]["id"] = json!("renamed");
    let reuse = loader.load(graph.to_string().as_bytes(), |_| -> io::Result<&[u8]> {
        panic!()
    });
    assert_eq!(reuse.err(), Some(Error::ReusedSnapshot));
    assert_eq!(loader.active().unwrap().id(), "snapshot:two");
}
