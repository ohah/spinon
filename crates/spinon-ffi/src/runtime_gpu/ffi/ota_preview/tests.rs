use super::{MAX_WIRE, Policy};
use serde_json::json;

fn target() -> String {
    json!({
        "applicationId":"dev.spinon.notes","platform":"android","architecture":"arm64-v8a",
        "runtimeId":"r1","feature":"main","keyId":"dev","channel":"stable",
        "dataVersion":"db-1","publicKey":vec![0;32],
    })
    .to_string()
}

#[test]
fn embedded_limit_defaults_only_when_key_is_absent() {
    let target = target();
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

#[test]
fn additional_storage_is_an_independent_exact_unsigned_limit() {
    let target = target();
    let parse =
        |s: &str| Policy::parse(s.as_bytes()).map(|p| (p.max_wire_bytes, p.max_staging_bytes));
    assert_eq!(parse(&target), Ok((MAX_WIRE, u64::MAX)));
    let with = |raw: &str| {
        format!(
            "{{\"maxWireBytes\":1,\"maxStagingBytes\":{raw},{}",
            &target[1..]
        )
    };
    for n in [0, 1, 655360, (1 << 53) + 1, u64::MAX] {
        assert_eq!(parse(&with(&n.to_string())), Ok((1, n)));
    }
    for invalid in [
        "-1",
        "-0",
        "01",
        "1e2",
        "1.0",
        "18446744073709551616",
        "true",
        "null",
        "\"0\"",
        "1,\"maxStagingBytes\":2",
    ] {
        assert!(parse(&with(invalid)).is_err());
    }
}
