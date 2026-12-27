use serde_json::{Value, json};
use spinon_graph::{Continuity, Host, Loader, Scope};
use std::collections::BTreeSet;

const PROVEN: Continuity = Continuity::SameChannelAndLogicalIds;

fn modify(mut graph: Value, patch: &Value) -> Value {
    for (path, new) in patch.as_object().unwrap() {
        *graph.pointer_mut(path).unwrap() = new.clone();
    }
    graph
}

fn fixture() -> (Value, Value) {
    let input: Value = serde_json::from_str(include_str!("fixtures/graph.json")).unwrap();
    let cases: Value = serde_json::from_str(include_str!("fixtures/changes.json")).unwrap();
    let mut base = modify(input["graph"].clone(), &cases["setup"]);
    if cfg!(target_os = "ios") {
        base["target"] = json!({"platform": "ios", "architecture": "arm64"});
    }
    (base, cases)
}

fn load(graph: &Value, files: &Value) -> Loader {
    let mut loader = Loader::new(Host {
        application_id: graph["applicationId"].as_str().unwrap().into(),
        runtime_id: graph["runtimeId"].as_str().unwrap().into(),
        platform: graph["target"]["platform"].as_str().unwrap().into(),
        architecture: graph["target"]["architecture"].as_str().unwrap().into(),
    });
    loader
        .load(graph.to_string().as_bytes(), |key| {
            Ok(files[format!("sha256:{key}")].as_str().unwrap().as_bytes())
        })
        .unwrap();
    loader
}

#[test]
fn reverse_propagation_matches_twenty_forward_closures() {
    let (base, fixture) = fixture();
    let old = load(&base, &fixture["files"]);
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 20);
    for case in cases {
        let mut graph = modify(base.clone(), &case["patch"]);
        graph["snapshotId"] = json!("snapshot:next");
        let next = load(&graph, &fixture["files"]);
        let changes = next.active().unwrap().changes_since(old.active(), PROVEN);
        let label = &case["label"];
        assert_eq!(changes.affected_scope, Scope::Features, "{label}");
        assert_eq!(
            json!(changes.affected_feature_ids),
            case["affected"],
            "{label}"
        );
        assert_eq!(json!(changes.new_object_ids), case["added"], "{label}");
        let reversed = old.active().unwrap().changes_since(next.active(), PROVEN);
        assert_eq!(
            json!(reversed.affected_feature_ids),
            case["affected"],
            "{label}"
        );
        let new_ids: BTreeSet<_> = graph["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|obj| obj["id"].as_str().unwrap())
            .collect();
        let removed: BTreeSet<_> = base["objects"]
            .as_array()
            .unwrap()
            .iter()
            .map(|obj| obj["id"].as_str().unwrap().to_owned())
            .filter(|id| !new_ids.contains(id.as_str()))
            .collect();
        assert_eq!(reversed.new_object_ids, removed, "{label}");
    }
}

#[test]
fn unproven_history_never_narrows_a_release() {
    let (base, fixture) = fixture();
    let old = load(&base, &fixture["files"]);
    let current = old.active().unwrap();
    let first = current.changes_since(None, PROVEN);
    assert_eq!(first.affected_scope, Scope::App);
    assert!(first.affected_feature_ids.is_empty());
    assert_eq!(first.new_object_ids.len(), 8);
    assert_eq!(
        current.changes_since(Some(current), Continuity::Unknown),
        first
    );
    for path in [
        "/applicationId",
        "/runtimeId",
        "/target/platform",
        "/target/architecture",
        "/features/0/id",
    ] {
        let mut other = base.clone();
        if path != "/features/0/id" {
            other["snapshotId"] = json!("snapshot:other");
        }
        *other.pointer_mut(path).unwrap() = json!("other");
        let incompatible = load(&other, &fixture["files"]);
        assert_eq!(
            current.changes_since(incompatible.active(), PROVEN),
            first,
            "{path}"
        );
    }
}
