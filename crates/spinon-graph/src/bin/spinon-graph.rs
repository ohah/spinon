//! 로컬 개발 산출물을 확인하는 읽기 전용 명령이다.
use serde_json::{Value, json};
use spinon_graph::{Error, GRAPH_SCHEMA_VERSION, Host, Loader, MAX_MANIFEST};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process::ExitCode;

fn regular(path: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    File::open(path)
}

fn inspect(dir: &Path, host: Host) -> Result<Value, Error> {
    let read = |e: io::Error| Error::Read(e.kind());
    let mut body = Vec::new();
    regular(&dir.join("manifest.json"))
        .map_err(read)?
        .take((MAX_MANIFEST + 1) as u64)
        .read_to_end(&mut body)
        .map_err(read)?;
    let store = dir.join("objects");
    if !fs::symlink_metadata(&store).map_err(read)?.is_dir() {
        return Err(Error::Read(io::ErrorKind::InvalidInput));
    }
    let mut loader = Loader::new(host);
    let graph = loader.load(&body, |hex| regular(&store.join(hex)))?;
    Ok(json!({
        "ok": true, "graphSchemaVersion": GRAPH_SCHEMA_VERSION, "snapshotId": graph.id(),
        "features": graph.entries().collect::<Vec<_>>(),
        "chunks": graph.chunk_ids().collect::<Vec<_>>(),
        "imports": graph.imports().collect::<Vec<_>>(),
        "objects": graph.object_count(),
    }))
}

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [directory, app, platform, architecture, runtime] = args.as_slice() else {
        eprintln!(
            "{}",
            json!({"ok":false, "error":"spinon-graph <디렉터리> <앱> <플랫폼> <ABI> <런타임>"})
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
    match inspect(Path::new(directory), host) {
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
