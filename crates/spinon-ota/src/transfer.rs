//! 기준 그래프에서 바뀐 객체만 원본 순서로 받는다. 서명과 복구 상태는 기존 설치 경로를 공유한다.
use crate::release::{Release, Signed, digest};
use crate::{Config, Error, Recovery, Result};
use flate2::bufread::GzDecoder;
use serde::Serialize;
use spinon_graph::{Loader, MAX_MANIFEST, Snapshot};
use std::io::{self, BufReader, Read};
use std::time::{Duration, Instant};

#[cfg(feature = "local-publisher")]
mod package;
#[cfg(feature = "local-publisher")]
pub(crate) use package::encode_verified;
#[cfg(feature = "local-publisher")]
pub use package::{Measurement, Sizes, measure, pack, pack_with_limit, unpack};

const MAGIC: &[u8; 4] = b"SPU1";
pub const MAX_WIRE: u64 = 264 * 1024 * 1024;
const MAX_RATIO: u64 = 128;
const MAX_RELEASE: usize = 32768;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub snapshot_id: String,
    pub wire_bytes: u64,
    pub fetched_objects: usize,
    pub reused_objects: usize,
    pub gzip_objects: usize,
    pub fetched_bytes: u64,
}

impl Summary {
    fn new(release: &Release) -> Self {
        Self {
            snapshot_id: release.snapshot_id.clone(),
            wire_bytes: 0,
            fetched_objects: 0,
            reused_objects: 0,
            gzip_objects: 0,
            fetched_bytes: 0,
        }
    }
}

struct Input<R> {
    reader: R,
    seen: u64,
    limit: u64,
    deadline: Instant,
}

fn time_left(deadline: Instant) -> io::Result<()> {
    if Instant::now() >= deadline {
        return Err(io::ErrorKind::TimedOut.into());
    }
    Ok(())
}

impl<R: Read> Read for Input<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        time_left(self.deadline)?;
        // 정확히 한도에 도달해도 EOF와 뒤에 더 붙은 본문을 구분해야 한다.
        let allowed = buf.len().min((self.limit + 1 - self.seen) as usize);
        let n = self.reader.read(&mut buf[..allowed])?;
        if n > allowed {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.seen += n as u64;
        if self.seen > self.limit {
            return Err(io::ErrorKind::InvalidData.into());
        }
        time_left(self.deadline)?;
        Ok(n)
    }
}

fn length(reader: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from(u32::from_be_bytes(bytes)))
}

fn field(reader: &mut impl Read, limit: usize) -> Result<Vec<u8>> {
    let len = length(reader)? as usize;
    if len > limit {
        return Err(Error::Format);
    }
    let mut buf = vec![0; len];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

fn object(reader: &mut impl Read, size: u64, summary: &mut Summary) -> io::Result<Vec<u8>> {
    let mut encoding = [0];
    reader.read_exact(&mut encoding)?;
    let wire = length(reader)?;
    let mut bytes = Vec::new();
    match encoding[0] {
        0 if wire == size => {
            reader.take(wire).read_to_end(&mut bytes)?;
        }
        1 if wire < size && size <= wire * MAX_RATIO => {
            // 단일 gzip 멤버의 꼬리까지 검사한다. 미리 읽어 둔 바이트도 남으면 거부한다.
            let mut part = BufReader::new(reader.take(wire));
            GzDecoder::new(&mut part)
                .take(size + 1)
                .read_to_end(&mut bytes)?;
            if !part.buffer().is_empty() || part.get_ref().limit() != 0 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            summary.gzip_objects += 1;
        }
        _ => return Err(io::ErrorKind::InvalidData.into()),
    }
    summary.fetched_objects += 1;
    summary.fetched_bytes += size;
    Ok(bytes)
}

struct Received {
    signed: Signed,
    release: Release,
    manifest: Vec<u8>,
    snapshot: Snapshot,
    summary: Summary,
}

fn receive(
    config: &Config,
    reader: impl Read,
    deadline: Instant,
    limit: u64,
    base: impl FnOnce(&Release) -> Result<Snapshot>,
) -> Result<Received> {
    let mut input = Input {
        reader,
        seen: 0,
        deadline,
        limit,
    };
    let result = decode(config, &mut input, base);
    // 객체 로더도 읽기 오류를 변환한다. 실제로 초과 바이트를 받은 경우만 구별한다.
    if input.seen > limit {
        return Err(Error::Size);
    }
    result
}

fn decode(
    config: &Config,
    input: &mut Input<impl Read>,
    base: impl FnOnce(&Release) -> Result<Snapshot>,
) -> Result<Received> {
    let mut magic = [0; 4];
    input.read_exact(&mut magic)?;
    if magic != *MAGIC {
        return Err(Error::Format);
    }
    let mut signed = Signed {
        body: String::from_utf8(field(input, MAX_RELEASE)?).map_err(|_| Error::Format)?,
        signature: vec![0; 64],
    };
    input.read_exact(&mut signed.signature)?;
    let release = signed.verify(config)?;
    let manifest = field(input, MAX_MANIFEST)?;
    if digest(&manifest) != release.graph_sha256 {
        return Err(Error::Integrity);
    }
    let base = base(&release)?;
    if base.id() == release.snapshot_id || base.entry(&config.feature).is_none() {
        return Err(Error::Incompatible);
    }
    let mut cached = base.into_objects();
    let mut summary = Summary::new(&release);
    let mut loader = Loader::new(config.host.clone());
    let snapshot = loader
        .load_bytes(&manifest, |hex, size| {
            time_left(input.deadline)?;
            if let Some(data) = cached.remove(&format!("sha256:{hex}")) {
                summary.reused_objects += 1;
                return Ok(data);
            }
            object(input, size, &mut summary)
        })
        .map_err(Error::Graph)?;
    if snapshot.id() != release.snapshot_id || snapshot.entry(&config.feature).is_none() {
        return Err(Error::Incompatible);
    }
    if input.read(&mut [0])? != 0 {
        return Err(Error::Format);
    }
    summary.wire_bytes = input.seen;
    Ok(Received {
        signed,
        release,
        manifest,
        snapshot: loader.into_active().ok_or(Error::Integrity)?,
        summary,
    })
}

fn deadline(timeout: Duration) -> Result<Instant> {
    if timeout.is_zero() || timeout > Duration::from_secs(300) {
        return Err(Error::Format);
    }
    Instant::now().checked_add(timeout).ok_or(Error::Format)
}

impl Recovery {
    /// 이 핸들의 전송 설치 한도다. 잘못된 값은 직전 한도를 바꾸지 않는다.
    pub fn set_wire_limit(&mut self, bytes: u64) -> Result<()> {
        if !(1..=MAX_WIRE).contains(&bytes) {
            return Err(Error::Size);
        }
        self.wire_limit = bytes;
        Ok(())
    }

    /// 호출자가 읽기 자체에도 제한 시간을 설정해야 한다. 시계는 신뢰하는 현재 Unix 초를 반환한다.
    pub fn install_stream(
        &mut self,
        reader: impl Read,
        timeout: Duration,
        mut now: impl FnMut() -> Result<u64>,
    ) -> Result<Summary> {
        self.installable()?;
        let end = deadline(timeout)?;
        let received = receive(&self.config, reader, end, self.wire_limit, |release| {
            self.check_candidate(release, now()?)?;
            match &self.state.active {
                Some(active) => self.store.snapshot(&self.config, active),
                None => self.builtin(),
            }
        })?;
        self.activate(
            received.signed,
            &received.release,
            &received.manifest,
            received.snapshot,
            || {
                let current = now()?;
                time_left(end)?;
                Ok(current)
            },
        )?;
        Ok(received.summary)
    }
}
