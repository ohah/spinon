//! 로컬 그래프를 검사하고 전체 검증이 끝난 바이트만 실행 계층에 넘긴다.
mod changes;
mod local;
mod model;
mod review;
mod validate;

pub use changes::{Changes, Continuity, Scope};
pub use local::open_local;
pub use review::Review;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{self, Read};

pub const GRAPH_SCHEMA_VERSION: u64 = 1;
pub const MAX_MANIFEST: usize = 4 * 1024 * 1024;
pub const MAX_OBJECT: u64 = 64 * 1024 * 1024;
pub const MAX_TOTAL: u64 = 256 * 1024 * 1024;
const MAX_SNAPSHOTS: usize = 4096;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Format,
    Version,
    Incompatible,
    Identifier,
    Duplicate,
    Reference,
    Module,
    Unreachable,
    Limit,
    ReusedSnapshot,
    Read(io::ErrorKind),
    Integrity,
}

#[derive(Clone)]
pub struct Host {
    pub application_id: String,
    pub platform: String,
    pub architecture: String,
    pub runtime_id: String,
}

pub struct Loader {
    host: Host,
    known: HashMap<String, [u8; 32]>,
    active: Option<Snapshot>,
}

pub struct Snapshot {
    manifest: model::Manifest,
    fingerprint: [u8; 32],
    features: HashMap<String, usize>,
    chunks: HashMap<String, usize>,
    resources: HashMap<String, usize>,
    bytes: HashMap<String, Vec<u8>>,
}

impl Loader {
    pub fn new(host: Host) -> Self {
        Self {
            host,
            known: HashMap::new(),
            active: None,
        }
    }

    pub fn active(&self) -> Option<&Snapshot> {
        self.active.as_ref()
    }

    /// 매니페스트만 확인한다. 준비 결과를 버리면 활성 그래프와 ID 이력이 바뀌지 않는다.
    pub fn prepare(&mut self, body: &[u8]) -> Result<Prepared<'_>, Error> {
        if body.len() > MAX_MANIFEST {
            return Err(Error::Limit);
        }
        let manifest = model::parse(body).map_err(|_| Error::Format)?;
        let fingerprint = Sha256::digest(body).into();
        let candidate = Snapshot::validate(manifest, &self.host, fingerprint)?;
        let id = &candidate.manifest.snapshot_id;
        match self.known.get(id) {
            Some(previous) if *previous != fingerprint => return Err(Error::ReusedSnapshot),
            None if self.known.len() >= MAX_SNAPSHOTS => return Err(Error::Limit),
            _ => {}
        }
        Ok(Prepared {
            loader: self,
            candidate,
        })
    }

    /// 호스트가 제공한 저장소에 소문자 64자리 해시만 넘긴다. 실패하면 기존 스냅샷을 유지한다.
    pub fn load<R: Read>(
        &mut self,
        body: &[u8],
        open: impl FnMut(&str) -> io::Result<R>,
    ) -> Result<&Snapshot, Error> {
        self.prepare(body)?.load(open)
    }

    /// 매니페스트 차례로 해시와 원본 길이를 전달한다. 재사용한 객체도 다시 검사한다.
    pub fn load_bytes(
        &mut self,
        body: &[u8],
        read: impl FnMut(&str, u64) -> io::Result<Vec<u8>>,
    ) -> Result<&Snapshot, Error> {
        self.prepare(body)?.load_bytes(read)
    }
}

/// 아직 객체를 읽지 않은 후보이다. 시작 조건 확인에 필요한 ID와 진입점만 노출한다.
#[must_use]
pub struct Prepared<'a> {
    loader: &'a mut Loader,
    candidate: Snapshot,
}

impl<'a> Prepared<'a> {
    pub fn id(&self) -> &str {
        self.candidate.id()
    }

    pub fn entry(&self, feature: &str) -> Option<&str> {
        self.candidate.entry(feature)
    }

    /// 준비에 사용한 로더와 매니페스트로 객체를 읽고 검증한다.
    pub fn load<R: Read>(
        self,
        mut open: impl FnMut(&str) -> io::Result<R>,
    ) -> Result<&'a Snapshot, Error> {
        self.load_bytes(|hex, size| {
            let mut bytes = Vec::new();
            open(hex)?.take(size + 1).read_to_end(&mut bytes)?;
            Ok(bytes)
        })
    }

    /// 모든 객체의 원본 길이와 해시가 맞아야 활성 스냅샷과 이력을 함께 갱신한다.
    pub fn load_bytes(
        self,
        mut read: impl FnMut(&str, u64) -> io::Result<Vec<u8>>,
    ) -> Result<&'a Snapshot, Error> {
        let Self {
            loader,
            mut candidate,
        } = self;
        for content in &candidate.manifest.objects {
            let hex = &content.id["sha256:".len()..];
            let bytes = read(hex, content.size_bytes).map_err(|e| Error::Read(e.kind()))?;
            if bytes.len() as u64 != content.size_bytes || !matches_digest(&bytes, hex) {
                return Err(Error::Integrity);
            }
            candidate.bytes.insert(content.id.clone(), bytes);
        }
        loader.known.insert(
            candidate.manifest.snapshot_id.clone(),
            candidate.fingerprint,
        );
        Ok(loader.active.insert(candidate))
    }
}

impl Snapshot {
    fn check_pair(&self, base: &Self) -> Result<(), Error> {
        let old = &base.manifest;
        let new = &self.manifest;
        if old.application_id != new.application_id
            || old.target != new.target
            || old.runtime_id != new.runtime_id
        {
            return Err(Error::Incompatible);
        }
        if self.id() == base.id() && self.fingerprint != base.fingerprint {
            return Err(Error::ReusedSnapshot);
        }
        Ok(())
    }

    pub fn id(&self) -> &str {
        &self.manifest.snapshot_id
    }

    pub fn entry(&self, feature: &str) -> Option<&str> {
        Some(&self.manifest.features[*self.features.get(feature)?].entry_chunk_id)
    }

    /// 경로 정규화나 확장자 추측 없이 최종 지정자와 종류를 대조한다.
    pub fn resolve(&self, from: &str, specifier: &str, kind: &str) -> Option<&str> {
        self.manifest.chunks[*self.chunks.get(from)?]
            .dependencies
            .iter()
            .find(|e| e.kind == kind && e.specifier == specifier)
            .map(|e| e.chunk_id.as_str())
    }

    pub fn javascript(&self, chunk: &str) -> Option<&[u8]> {
        self.resource(&self.manifest.chunks[*self.chunks.get(chunk)?].javascript_resource_id)
    }

    /// 청크가 직접 참조하는 JS 이외의 자원을 선언 순서로 조회한다.
    pub fn chunk_resources(&self, chunk: &str) -> Option<&[String]> {
        Some(&self.manifest.chunks[*self.chunks.get(chunk)?].resource_ids)
    }

    /// 자원에서 다른 자원으로 나가는 참조가 있는지 확인한다.
    pub fn has_references(&self, id: &str) -> Option<bool> {
        let resource = &self.manifest.resources[*self.resources.get(id)?];
        Some(!resource.references.is_empty())
    }

    /// 스타일 원본의 참조 순서와 중복을 유지한다.
    pub fn references(&self, id: &str) -> Option<impl Iterator<Item = (&str, &str)>> {
        let resource = &self.manifest.resources[*self.resources.get(id)?];
        Some(
            resource
                .references
                .iter()
                .map(|edge| (edge.kind.as_str(), edge.resource_id.as_str())),
        )
    }

    pub fn resource(&self, id: &str) -> Option<&[u8]> {
        let res = &self.manifest.resources[*self.resources.get(id)?];
        self.bytes.get(&res.object_id).map(Vec::as_slice)
    }
}

fn matches_digest(bytes: &[u8], hex: &str) -> bool {
    const HEX: &[u8] = b"0123456789abcdef";
    Sha256::digest(bytes)
        .iter()
        .flat_map(|v| [HEX[usize::from(v >> 4)], HEX[usize::from(v & 15)]])
        .eq(hex.bytes())
}

impl Snapshot {
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.manifest
            .features
            .iter()
            .map(|f| (f.id.as_str(), f.entry_chunk_id.as_str()))
    }

    pub fn chunk_ids(&self) -> impl Iterator<Item = &str> {
        self.manifest.chunks.iter().map(|c| c.id.as_str())
    }

    pub fn imports(&self) -> impl Iterator<Item = (&str, &str, &str, &str)> {
        self.manifest.chunks.iter().flat_map(|c| {
            c.dependencies.iter().map(|d| {
                (
                    c.id.as_str(),
                    d.kind.as_str(),
                    d.specifier.as_str(),
                    d.chunk_id.as_str(),
                )
            })
        })
    }

    /// 지연 스타일을 소유할 수 있는 청크다. 기능으로 등록한 청크도 main에서
    /// 동적으로만 열리면 첫 화면에 포함되지 않는다. 정적 요청은 항상 우선한다.
    pub fn deferred_style_owners(&self) -> HashSet<&str> {
        let mut reachable = HashSet::new();
        let main = self.entry("main");
        let mut pending: Vec<_> = main.into_iter().collect();
        while let Some(id) = pending.pop() {
            if reachable.insert(id)
                && let Some(&index) = self.chunks.get(id)
            {
                pending.extend(
                    self.manifest.chunks[index]
                        .dependencies
                        .iter()
                        .map(|edge| edge.chunk_id.as_str()),
                );
            }
        }
        let mut owners = HashSet::new();
        let mut eager: HashSet<_> = main.into_iter().collect();
        for (_, id) in self.entries() {
            if !reachable.contains(id) {
                eager.insert(id);
            }
        }
        for (_, kind, _, target) in self.imports() {
            if kind == "dynamic" {
                owners.insert(target);
            } else {
                eager.insert(target);
            }
        }
        owners.retain(|id| !eager.contains(id));
        owners
    }

    pub fn object_count(&self) -> usize {
        self.bytes.len()
    }
}

impl Loader {
    /// 검증이 끝난 바이트를 재조회 없이 실행 세션에 넘긴다.
    pub fn into_active(self) -> Option<Snapshot> {
        self.active
    }
}

impl Snapshot {
    /// 객체 ID와 검증 당시의 바이트를 함께 빌린다.
    pub fn objects(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.manifest
            .objects
            .iter()
            .map(|object| (object.id.as_str(), self.bytes[&object.id].as_slice()))
    }

    /// 자원 ID, 종류, MIME과 객체 ID를 같은 스냅샷에서 조회한다.
    pub fn resources(&self) -> impl Iterator<Item = (&str, &str, &str, &str)> {
        self.manifest.resources.iter().map(|resource| {
            (
                resource.id.as_str(),
                resource.kind.as_str(),
                resource.media_type.as_str(),
                resource.object_id.as_str(),
            )
        })
    }

    /// 기준 그래프의 검증된 객체를 다음 후보에 복사 없이 넘긴다.
    pub fn into_objects(self) -> HashMap<String, Vec<u8>> {
        self.bytes
    }
}
