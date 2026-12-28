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

fn run() -> Result<Value> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let [command, store, target, base, path] = args.as_slice() else {
        return Err(Error::Format);
    };
    if !std::fs::symlink_metadata(target)?.is_file() {
        return Err(Error::Format);
    }
    let mut bytes = Vec::new();
    File::open(target)?.take(65537).read_to_end(&mut bytes)?;
    if bytes.len() > 65536 || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
        return Err(Error::Format);
    }
    let target: Target = serde_json::from_slice(&bytes).map_err(|_| Error::Format)?;
    let config = Config {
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
    };
    let now = clock()?;
    match command.to_str() {
        Some("pack-local") => {
            let mut file = File::create_new(path)?;
            let result =
                transfer::pack(&config, Path::new(store), &mut file, now).and_then(|report| {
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
        Some("publish-local") => Ok(json!(publisher::publish(&config, Path::new(path), now)?)),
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
