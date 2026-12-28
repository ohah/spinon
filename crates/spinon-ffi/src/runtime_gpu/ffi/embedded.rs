use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host, write_host_coded_result};
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use spinon_graph::{Host, Loader, Snapshot};
use spinon_runtime::TaskPriority;
use std::collections::HashMap;
use std::ffi::c_char;
use std::io;
use std::slice;

const MAX_PAYLOAD: usize = 8 * 1024 * 1024;
const MAX_TARGET: usize = 32 * 1024;

fn hex_digest(text: &str) -> String {
    use std::fmt::Write;
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(text.as_bytes()) {
        write!(hex, "{byte:02x}").expect("문자열에 16진수 두 자리를 쓸 수 있습니다");
    }
    hex
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Content {
    Source(String),
    Binary([String; 1]),
}

fn decode(target: &[u8], payload: &[u8], platform: &str) -> Result<Snapshot, &'static str> {
    let (application_id, runtime_id, digest): (String, String, String) =
        serde_json::from_slice(target).map_err(|_| "앱의 그래프 대상 오류")?;
    let architecture = match platform {
        "android" => "arm64-v8a",
        "ios" => "arm64",
        _ => return Err("모바일 ARM64 대상이 필요합니다"),
    };
    let mut loader = Loader::new(Host {
        application_id,
        runtime_id,
        platform: platform.to_owned(),
        architecture: architecture.to_owned(),
    });
    // 파일 경로를 받지 않는다. 텍스트는 UTF-8로, 한 항목 배열은 원본 바이너리로 되돌린다.
    let (manifest, objects): (String, Vec<(String, Content)>) =
        serde_json::from_slice(payload).map_err(|_| "내장 그래프 형식 오류")?;
    if objects.len() > 1024 || digest != hex_digest(&manifest) {
        return Err("내장 매니페스트 불일치 또는 객체 수 초과");
    }
    let mut store = HashMap::new();
    for (id, item) in objects {
        let bytes = match item {
            Content::Source(text) => text.into_bytes(),
            Content::Binary([text]) => STANDARD
                .decode(text)
                .map_err(|_| "내장 객체의 Base64 오류")?,
        };
        if store.insert(id, bytes).is_some() {
            return Err("내장 객체 중복");
        }
    }
    loader
        .load_bytes(manifest.as_bytes(), |hex, _| {
            store
                .remove(hex)
                .ok_or_else(|| io::ErrorKind::NotFound.into())
        })
        .map_err(|_| "내장 그래프의 대상, 연결 또는 무결성 오류")?;
    if !store.is_empty() {
        return Err("그래프 밖의 내장 객체");
    }
    let snapshot = loader.into_active().ok_or("내장 그래프 누락")?;
    if snapshot.entry("main").is_none() {
        return Err("main 기능이 없습니다");
    }
    Ok(snapshot)
}

#[unsafe(no_mangle)]
/// 검증된 내장 그래프로 문서 앱의 첫 장면을 생성합니다.
///
/// # Safety
/// 렌더 큐가 소유한 host를 사용합니다. target과 payload는 각각 해당 길이만큼
/// 읽을 수 있고 output은 capacity만큼 쓸 수 있어야 합니다. 모든 버퍼는 호출 동안 유효합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_eval_embedded(
    host: *mut SpinonRuntimeGpuHost,
    target: *const u8,
    target_length: usize,
    payload: *const u8,
    payload_length: usize,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    if !cfg!(target_arch = "aarch64")
        || target.is_null()
        || !(1..=MAX_TARGET).contains(&target_length)
        || payload.is_null()
        || !(1..=MAX_PAYLOAD).contains(&payload_length)
        || timeout == 0
        || output.is_null()
        || capacity == 0
    {
        return ERR_ARGUMENT;
    }
    let target = unsafe { slice::from_raw_parts(target, target_length) };
    let payload = unsafe { slice::from_raw_parts(payload, payload_length) };
    let result = decode(target, payload, std::env::consts::OS)
        .map_err(|message| (ERR_ARGUMENT, message.to_owned()))
        .and_then(|snapshot| {
            host.evaluate_and_publish(timeout, host.include_node_frame_report, || {
                host.session
                    .eval_graph(snapshot, "main", TaskPriority::UserVisible)
            })
        });
    write_host_coded_result(result, output, capacity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> (String, String, String) {
        let text = "export const label = '한글'".to_owned();
        let hex = hex_digest(&text);
        let id = format!("sha256:{hex}");
        let manifest = json!({
            "graphSchemaVersion":1, "applicationId":"example", "runtimeId":"dev", "snapshotId":"local:1",
            "target":{"platform":"ios","architecture":"arm64"},
            "features":[{"id":"main","entryChunkId":"app.js"}],
            "chunks":[{"id":"app.js","kind":"entry","moduleFormat":"esm","javascriptResourceId":"app.js","dependencies":[],"resourceIds":[]}],
            "resources":[{"id":"app.js","kind":"javascript","mediaType":"text/javascript","objectId":id}],
            "objects":[{"id":id,"sizeBytes":text.len()}]
        });
        (manifest.to_string(), hex, text)
    }

    #[test]
    fn embedded_boot_checks_target_manifest_and_all_objects_before_evaluation() {
        let (manifest, hex, text) = sample();
        let hash = hex_digest(&manifest);
        let target = |app: &str, runtime: &str| json!([app, runtime, hash]).to_string();
        let expected = target("example", "dev");
        let payload = json!([manifest, [[hex, text]]]).to_string();
        let load =
            |expected: &str, payload: &str, os| decode(expected.as_bytes(), payload.as_bytes(), os);
        let graph = load(&expected, &payload, "ios").unwrap();
        assert_eq!(graph.javascript("app.js"), Some(text.as_bytes()));
        assert!(load(&expected, &payload, "android").is_err());
        assert!(load(&target("other", "dev"), &payload, "ios").is_err());
        assert!(load(&target("example", "old"), &payload, "ios").is_err());
        for bad in [
            json!([manifest, []]),
            json!([manifest, [[hex, ["*"]]]]),
            json!([manifest, [[hex, ["YQ==", "Yg=="]]]]),
            json!([manifest, [[hex, [STANDARD.encode([0xff, 0x01])]]]]),
            json!([manifest, [[hex, text], [hex, text]]]),
            json!([manifest, [[hex, text], ["unknown", "extra"]]]),
            json!([manifest, [[hex, "export const label = '변경'"]]]),
            json!([manifest, [[hex, "short"]]]),
            json!([format!("{manifest} "), [[hex, text]]]),
        ] {
            assert!(load(&expected, &bad.to_string(), "ios").is_err());
        }
    }
}
