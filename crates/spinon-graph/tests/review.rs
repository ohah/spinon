#![cfg(not(any(target_os = "ios", target_os = "android")))]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Pair(PathBuf);

impl Pair {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("spinon-review-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, side: &str, graph: &Value, files: &Value) {
        let folder = self.0.join(side);
        fs::create_dir_all(folder.join("objects")).unwrap();
        fs::write(folder.join("manifest.json"), graph.to_string()).unwrap();
        for entry in graph["objects"].as_array().unwrap() {
            let id = entry["id"].as_str().unwrap();
            fs::write(
                folder
                    .join("objects")
                    .join(id.strip_prefix("sha256:").unwrap()),
                files[id].as_str().unwrap(),
            )
            .unwrap();
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_spinon-graph"))
            .current_dir(&self.0)
            .args(args)
            .args(["net.example.app", "android", "arm64-v8a", "runtime:fixture"])
            .output()
            .unwrap()
    }

    fn review(&self, from: &str, to: &str) -> Value {
        let output = self.run(&["--review", from, to]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["ok"], true);
        assert_eq!(result["policy"], "not-assessed");
        result
    }
}

impl Drop for Pair {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn apply(mut input: Value, changes: &Value) -> Value {
    for (path, value) in changes.as_object().unwrap() {
        *input.pointer_mut(path).unwrap() = value.clone();
    }
    input
}

fn sample() -> (Value, Value) {
    let input: Value = serde_json::from_str(include_str!("fixtures/graph.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("fixtures/changes.json")).unwrap();
    (apply(input["graph"].clone(), &fixture["setup"]), fixture)
}

fn expect_changes(pair: &Pair, old: &Value, new: &Value, expected: &[&str]) {
    for (from, to, before, after) in [("a", "b", old, new), ("b", "a", new, old)] {
        let result = pair.review(from, to);
        assert_eq!(result["base"]["snapshotId"], before["snapshotId"]);
        assert_eq!(result["candidate"]["snapshotId"], after["snapshotId"]);
        for (side, graph) in [("base", before), ("candidate", after)] {
            let digest = Sha256::digest(graph.to_string());
            let fingerprint = result[side]["manifestSha256"].as_str().unwrap();
            assert_eq!(fingerprint.len(), 64);
            for (i, byte) in digest.iter().enumerate() {
                assert_eq!(
                    u8::from_str_radix(&fingerprint[2 * i..2 * i + 2], 16),
                    Ok(*byte)
                );
            }
        }
        assert_eq!(result["graphSchemaVersion"], 1);
        assert_eq!(result["applicationId"], before["applicationId"]);
        assert_eq!(result["runtimeId"], before["runtimeId"]);
        for field in ["platform", "architecture"] {
            assert_eq!(result[field], before["target"][field]);
        }
        for group in ["features", "chunks", "resources"] {
            let mut changes = json!({});
            for &id in expected {
                let record = |graph: &Value| {
                    graph[group]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|item| item["id"] == id)
                        .cloned()
                        .unwrap_or_default()
                };
                let left = record(before);
                let right = record(after);
                if left != right {
                    changes[id] = json!({"before":left, "after":right});
                }
            }
            assert_eq!(result[group], changes, "{group} {expected:?}");
        }
    }
}

#[test]
fn review_deltas_match_both_directions() {
    let pair = Pair::new("matrix");
    let (base, fixture) = sample();
    pair.write("a", &base, &fixture["files"]);
    let same = pair.review("a", "a");
    assert_eq!(same["base"], same["candidate"]);
    for group in ["features", "chunks", "resources"] {
        assert_eq!(same[group], json!({}));
    }
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 20);
    for case in cases {
        let mut next = apply(base.clone(), &case["patch"]);
        next["snapshotId"] = json!("snapshot:next");
        pair.write("b", &next, &fixture["files"]);
        let label = case["label"].as_str().unwrap();
        let expected: &[&str] = match label {
            "동일" | "인벤토리 순서" => &[],
            "진단 MIME" => &["resource:feed-js"],
            "종류" | "지정자" | "대상" => &["chunk:account"],
            "의존 순서" => &["chunk:feed"],
            "자원 순서" => &["resource:feed-css"],
            "순환 추가" => &["chunk:shared"],
            "기능 삭제와 추가" => &["account", "profile"],
            "기능 추가" => &["copy"],
            "기존 객체 공유" => &["resource:cover"],
            id if id.starts_with("resource:") => &[id],
            _ => panic!("비교 기준 없음 {label}"),
        };
        expect_changes(&pair, &base, &next, expected);
    }
}

#[test]
fn review_catches_removed_script_and_reuse_without_new_objects() {
    let pair = Pair::new("roles");
    let (base, fixture) = sample();
    pair.write("a", &base, &fixture["files"]);
    let mut next = base.clone();
    next["snapshotId"] = json!("snapshot:next");
    next["resources"][6]["kind"] = json!("font");
    next["chunks"][2]["javascriptResourceId"] = json!("resource:shared-js");
    let removed = next["resources"].as_array_mut().unwrap().remove(2);
    next["objects"]
        .as_array_mut()
        .unwrap()
        .retain(|object| object["id"] != removed["objectId"]);
    pair.write("b", &next, &fixture["files"]);
    expect_changes(
        &pair,
        &base,
        &next,
        &[
            "resource:cover",
            "chunk:feed-detail",
            "resource:feed-detail-js",
        ],
    );
}

fn reject(out: Output, code: i32, error: &str) {
    assert_eq!(out.status.code(), Some(code));
    assert!(out.stdout.is_empty());
    let result: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(result["ok"], false);
    assert!(
        result["error"].as_str().unwrap().contains(error),
        "{result}"
    );
}

#[test]
fn review_requires_two_valid_graphs_for_the_requested_host() {
    let pair = Pair::new("errors");
    let (base, fixture) = sample();
    pair.write("a", &base, &fixture["files"]);
    let single = pair.run(&["a"]);
    assert!(single.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&single.stdout).unwrap()["snapshotId"],
        base["snapshotId"]
    );
    reject(pair.run(&["--review", "a"]), 2, "--review");
    for (path, value) in [
        ("/applicationId", "net.other.app"),
        ("/target/platform", "ios"),
        ("/target/architecture", "x86_64"),
        ("/runtimeId", "runtime:other"),
    ] {
        let mut other = base.clone();
        *other.pointer_mut(path).unwrap() = json!(value);
        pair.write("b", &other, &fixture["files"]);
        for args in [["--review", "a", "b"], ["--review", "b", "a"]] {
            reject(pair.run(&args), 1, "Incompatible");
        }
    }
    let mut other = base.clone();
    other["resources"][6]["kind"] = json!("font");
    pair.write("b", &other, &fixture["files"]);
    reject(pair.run(&["--review", "a", "b"]), 1, "ReusedSnapshot");
    let file = pair
        .0
        .join("b/objects")
        .join(&base["objects"][0]["id"].as_str().unwrap()[7..]);
    fs::write(&file, "broken").unwrap();
    reject(pair.run(&["--review", "a", "b"]), 1, "Integrity");
    fs::remove_file(file).unwrap();
    reject(pair.run(&["--review", "b", "a"]), 1, "Read");
    fs::write(pair.0.join("b/manifest.json"), "{}").unwrap();
    reject(pair.run(&["--review", "a", "b"]), 1, "Format");
}
