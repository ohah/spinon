//! 저장소 개발용 명령이다. 개인 키를 받거나 네트워크 연결을 열지 않는다.
use serde::Deserialize;
use serde_json::{Value, json};
use spinon_graph::Host;
use spinon_ota::{Config, Error, Result, publisher, transfer};
use std::env;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Target {
    application_id: String,
    platform: String,
    architecture: String,
    runtime_id: String,
    channel: String,
    feature: String,
    data_version: String,
    key_id: String,
    public_key: [u8; 32],
}

fn clock() -> Result<u64> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|t| t.as_secs())
        .map_err(|_| Error::State)
}

fn read_file(target: &Path) -> Result<Vec<u8>> {
    if !std::fs::symlink_metadata(target)?.is_file() {
        return Err(Error::Format);
    }
    let mut bytes = Vec::new();
    File::open(target)?.take(65537).read_to_end(&mut bytes)?;
    if bytes.len() > 65536 {
        return Err(Error::Format);
    }
    Ok(bytes)
}

fn config(store: &Path, target: &Path, base: &Path) -> Result<Config> {
    let bytes = read_file(target)?;
    if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Error::Format);
    }
    let target: Target = serde_json::from_slice(&bytes).map_err(|_| Error::Format)?;
    Ok(Config {
        host: Host {
            application_id: target.application_id,
            platform: target.platform,
            architecture: target.architecture,
            runtime_id: target.runtime_id,
        },
        builtin: base.into(),
        root: store.into(),
        channel: target.channel,
        feature: target.feature,
        data_version: target.data_version,
        key_id: target.key_id,
        public_key: target.public_key,
        timeout: Duration::from_secs(10),
    })
}

fn collect(store: &Path, targets: &Path, apply: bool) -> Result<Value> {
    let names: Vec<String> =
        serde_json::from_slice(&read_file(targets)?).map_err(|_| Error::Format)?;
    if names.is_empty() || names.len() > 256 {
        return Err(Error::Format);
    }
    let dir = targets.parent().ok_or(Error::Format)?;
    let inputs = names
        .iter()
        .map(|name| config(store, &dir.join(name), Path::new("")))
        .collect::<Result<Vec<_>>>()?;
    let stats = publisher::reclaim(&inputs, apply)?;
    Ok(json!({
        "applied": apply, "targets": inputs.len(), "graphs": stats.graphs,
        "objects": stats.objects, "logicalBytes": stats.logical_bytes
    }))
}

fn run() -> Result<Value> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if let [command, store, targets, mode] = args.as_slice()
        && command == "gc-local"
    {
        let apply = match mode.to_str() {
            Some("preview") => false,
            Some("apply") => true,
            _ => return Err(Error::Format),
        };
        return collect(Path::new(store), Path::new(targets), apply);
    }
    if let [command, source, target, base] = args.as_slice()
        && command == "measure-local"
    {
        // 실제 묶음과 같은 검증·인코딩을 거치고 출력만 버린다.
        let source = Path::new(source);
        let config = config(source, Path::new(target), Path::new(base))?;
        return Ok(json!(transfer::measure(&config, source, clock()?)?));
    }
    let (args, limit) = match args.as_slice() {
        [command, _, _, _, _, raw] if command == "pack-local" || command == "publish-local" => {
            let value = raw.to_str().ok_or(Error::Format)?;
            if value.starts_with('0') || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(Error::Format);
            }
            let bytes = value
                .parse::<u64>()
                .ok()
                .filter(|n| (1..=transfer::MAX_WIRE).contains(n))
                .ok_or(Error::Format)?;
            (&args[..5], Some(bytes))
        }
        other => (other, None),
    };
    let [command, store, target, base, path] = args else {
        return Err(Error::Format);
    };
    let config = config(Path::new(store), Path::new(target), Path::new(base))?;
    let now = clock()?;
    match command.to_str() {
        Some("pack-local") => {
            let mut file = File::create_new(path)?;
            let result = transfer::pack_with_limit(
                &config,
                Path::new(store),
                &mut file,
                now,
                limit.unwrap_or(transfer::MAX_WIRE),
            )
            .and_then(|report| {
                file.sync_all()?;
                Ok(report)
            });
            if result.is_err() {
                drop(file);
                let _ = std::fs::remove_file(path);
            }
            Ok(json!(result?))
        }
        Some("unpack-stdin") => {
            let millis = store
                .to_str()
                .and_then(|s| s.parse::<u64>().ok())
                .ok_or(Error::Format)?;
            Ok(json!(transfer::unpack(
                &config,
                std::io::stdin().lock(),
                Path::new(path),
                Duration::from_millis(millis),
                clock,
            )?))
        }
        Some("publish-local") => {
            let candidate = Path::new(path);
            let published = match limit {
                Some(bytes) => publisher::publish_with_limit(&config, candidate, now, bytes)?,
                None => publisher::publish(&config, candidate, now)?,
            };
            Ok(json!(published))
        }
        Some("pull-local") => {
            let result = publisher::pull(&config, Path::new(path), now)?;
            Ok(match result {
                None => json!({"updated":false,"snapshotId":null}),
                Some(pulled) => json!({"updated":true,"snapshotId":pulled.snapshot_id,
                    "fetchedObjects":pulled.fetched_objects,"reusedObjects":pulled.reused_objects}),
            })
        }
        _ => Err(Error::Format),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            println!("{}", json!({"ok":true, "data":report}));
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("{}", json!({"ok":false,"error":format!("{error:?}")}));
            ExitCode::FAILURE
        }
    }
}
