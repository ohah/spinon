//! 로컬 발행용 인코더와 디렉터리 추출기. 개인 키는 사용하지 않는다.
use super::{MAGIC, MAX_RATIO, MAX_WIRE, Summary, deadline, receive, time_left};
use crate::release::{Release, Signed};
use crate::{Config, Error, Result, publisher, storage};
use flate2::{Compression, write::GzEncoder};
use serde::Serialize;
use spinon_graph::Snapshot;
use std::collections::HashSet;
use std::io::{Read, Write, sink};
use std::path::Path;
use std::time::Duration;

/// 저장 전 검사에서만 제공한다. 전송 형식과 설치기의 요약에는 추가하지 않는다.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Measurement {
    #[serde(flatten)]
    pub summary: Summary,
    pub sizes: Sizes,
}

/// 길이는 바이트 단위다. 목표 크기는 재사용하는 객체도 포함한 원본 합이다.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sizes {
    pub metadata_bytes: u64,
    pub payload_bytes: u64,
    pub reused_bytes: u64,
    pub target_bytes: u64,
    pub gzip_savings_bytes: u64,
}

/// 같은 인코더를 끝까지 실행하되 파일은 만들지 않는다.
pub fn measure(config: &Config, candidate: &Path, now: u64) -> Result<Measurement> {
    encode(config, candidate, sink(), now, MAX_WIRE)
}

fn field(writer: &mut impl Write, data: &[u8]) -> Result<()> {
    let len = u32::try_from(data.len()).map_err(|_| Error::Format)?;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(data)?;
    Ok(())
}

/// 이미 서명한 기준과 후보를 다시 검증하고 누락된 객체만 순서대로 쓴다.
pub fn pack(config: &Config, candidate: &Path, writer: impl Write, now: u64) -> Result<Summary> {
    pack_with_limit(config, candidate, writer, now, MAX_WIRE)
}

/// 헤더와 각 객체를 쓰기 전에 실제 인코딩한 길이가 남은 예산에 맞는지 확인한다.
/// 실패하면 호출자가 이미 쓴 부분을 폐기해야 한다.
pub fn pack_with_limit(
    config: &Config,
    candidate: &Path,
    writer: impl Write,
    now: u64,
    max_wire_bytes: u64,
) -> Result<Summary> {
    Ok(encode(config, candidate, writer, now, max_wire_bytes)?.summary)
}

fn encode(
    config: &Config,
    candidate: &Path,
    writer: impl Write,
    now: u64,
    max_wire_bytes: u64,
) -> Result<Measurement> {
    if !(1..=MAX_WIRE).contains(&max_wire_bytes) {
        return Err(Error::Size);
    }
    let signed = storage::signed(candidate)?;
    let release = signed.verify(config)?;
    if now >= release.rollback_expires_at {
        return Err(Error::Expired);
    }
    let (_, base) = storage::load(&config.builtin, &config.host, Some(&release.base_sha256))?;
    let (manifest, graph) = storage::load(candidate, &config.host, Some(&release.graph_sha256))?;
    if graph.id() != release.snapshot_id
        || base.id() == graph.id()
        || base.entry(&config.feature).is_none()
        || graph.entry(&config.feature).is_none()
    {
        return Err(Error::Incompatible);
    }
    encode_verified(
        &signed,
        &release,
        &base,
        &manifest,
        &graph,
        writer,
        max_wire_bytes,
    )
}

/// 묶음 생성과 발행은 검증한 바이트를 그대로 사용한다. 파일을 다시 읽지 않는다.
pub(crate) fn encode_verified(
    signed: &Signed,
    release: &Release,
    base: &Snapshot,
    manifest: &[u8],
    graph: &Snapshot,
    mut writer: impl Write,
    max_wire_bytes: u64,
) -> Result<Measurement> {
    let cached: HashSet<_> = base.objects().map(|(id, _)| id).collect();
    let mut summary = Summary::new(release);
    summary.wire_bytes =
        (MAGIC.len() + 4 + signed.body.len() + signed.signature.len() + 4 + manifest.len()) as u64;
    if summary.wire_bytes > max_wire_bytes {
        return Err(Error::Size);
    }
    writer.write_all(MAGIC)?;
    field(&mut writer, signed.body.as_bytes())?;
    writer.write_all(&signed.signature)?;
    field(&mut writer, manifest)?;
    let mut reused_bytes = 0;
    let mut payload_bytes = 0;
    for (id, data) in graph.objects() {
        if cached.contains(id) {
            summary.reused_objects += 1;
            reused_bytes += data.len() as u64;
            continue;
        }
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(data)?;
        let compressed = encoder.finish()?;
        let gzip = compressed.len() < data.len()
            && data.len() as u64 <= compressed.len() as u64 * MAX_RATIO;
        let payload = if gzip { compressed.as_slice() } else { data };
        summary.wire_bytes += 5 + payload.len() as u64;
        if summary.wire_bytes > max_wire_bytes {
            return Err(Error::Size);
        }
        writer.write_all(&[u8::from(gzip)])?;
        field(&mut writer, payload)?;
        payload_bytes += payload.len() as u64;
        summary.gzip_objects += usize::from(gzip);
        summary.fetched_objects += 1;
        summary.fetched_bytes += data.len() as u64;
    }
    writer.flush()?;
    // 원본보다 짧을 때만 gzip을 선택한다. 객체별 표식과 길이는 전송량에만 포함한다.
    let sizes = Sizes {
        metadata_bytes: summary.wire_bytes - payload_bytes,
        payload_bytes,
        reused_bytes,
        target_bytes: reused_bytes + summary.fetched_bytes,
        gzip_savings_bytes: summary.fetched_bytes - payload_bytes,
    };
    Ok(Measurement { summary, sizes })
}

/// 검증된 목표 스냅샷을 새 디렉터리로 추출한다. 설치와 활성화는 하지 않는다.
pub fn unpack(
    config: &Config,
    reader: impl Read,
    out: &Path,
    timeout: Duration,
    mut now: impl FnMut() -> Result<u64>,
) -> Result<Summary> {
    let end = deadline(timeout)?;
    let received = receive(config, reader, end, MAX_WIRE, |release| {
        if now()? >= release.rollback_expires_at {
            return Err(Error::Expired);
        }
        Ok(storage::load(&config.builtin, &config.host, Some(&release.base_sha256))?.1)
    })?;
    if now()? >= received.release.rollback_expires_at {
        return Err(Error::Expired);
    }
    time_left(end)?;
    publisher::write_graph(
        out,
        &received.snapshot,
        &received.manifest,
        &received.signed,
    )?;
    Ok(received.summary)
}
