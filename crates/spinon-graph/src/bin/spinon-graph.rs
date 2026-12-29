//! 로컬 개발 산출물을 확인하는 읽기 전용 명령이다.
use serde_json::{Value, json};
use spinon_graph::{Error, GRAPH_SCHEMA_VERSION, Host, open_local};
use std::path::Path;
use std::process::ExitCode;

fn inspect(dir: &Path, host: Host) -> Result<Value, Error> {
    let graph = open_local(dir, host)?;
    Ok(json!({
        "ok": true, "graphSchemaVersion": GRAPH_SCHEMA_VERSION, "snapshotId": graph.id(),
        "features": graph.entries().collect::<Vec<_>>(),
        "chunks": graph.chunk_ids().collect::<Vec<_>>(),
        "imports": graph.imports().collect::<Vec<_>>(),
        "objects": graph.object_count(),
    }))
}

fn review(from: &Path, to: &Path, host: Host) -> Result<Value, Error> {
    let base = open_local(from, host.clone())?;
    let candidate = open_local(to, host.clone())?;
    let changes = candidate.review_since(&base)?;
    let mut report = serde_json::to_value(changes).map_err(|_| Error::Format)?;
    report["ok"] = json!(true);
    report["policy"] = json!("not-assessed");
    report["graphSchemaVersion"] = json!(GRAPH_SCHEMA_VERSION);
    report["applicationId"] = json!(host.application_id);
    report["platform"] = json!(host.platform);
    report["architecture"] = json!(host.architecture);
    report["runtimeId"] = json!(host.runtime_id);
    Ok(report)
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let (base, args) = match args.as_slice() {
        [flag, from, rest @ ..] if flag == "--review" => (Some(Path::new(from)), rest),
        rest => (None, rest),
    };
    let [directory, app, platform, architecture, runtime] = args else {
        eprintln!(
            "{}",
            json!({"ok":false, "error":"spinon-graph [--review <기준>] <디렉터리> <앱> <플랫폼> <ABI> <런타임>"})
        );
        return ExitCode::from(2);
    };
    let text = |s: &std::ffi::OsStr| s.to_str().unwrap_or_default().to_owned();
    let host = Host {
        application_id: text(app),
        platform: text(platform),
        architecture: text(architecture),
        runtime_id: text(runtime),
    };
    let result = match base {
        Some(from) => review(from, Path::new(directory), host),
        None => inspect(Path::new(directory), host),
    };
    match result {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", json!({"ok":false, "error":format!("{error:?}")}));
            ExitCode::FAILURE
        }
    }
}
