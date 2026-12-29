use super::{MAX_WIRE, Policy};
use serde_json::json;

#[test]
fn embedded_limit_defaults_only_when_key_is_absent() {
    let target = json!({
        "applicationId":"dev.spinon.notes","platform":"android","architecture":"arm64-v8a",
        "runtimeId":"r1","feature":"main","keyId":"dev","channel":"stable",
        "dataVersion":"db-1","publicKey":vec![0;32],
    })
    .to_string();
    let parse = |s: &str| Policy::parse(s.as_bytes()).map(|v| v.max_wire_bytes);
    assert_eq!(parse(&target), Ok(MAX_WIRE));
    let with = |raw: &str| format!("{{\"maxWireBytes\":{raw},{}", &target[1..]);
    for n in [1, 131072, MAX_WIRE] {
        assert_eq!(parse(&with(&n.to_string())), Ok(n));
    }
    for invalid in [
        "0",
        "-1",
        "276824065",
        "1.5",
        "true",
        "null",
        "\"131072\"",
        "1,\"maxWireBytes\":2",
    ] {
        assert!(parse(&with(invalid)).is_err());
    }
}
