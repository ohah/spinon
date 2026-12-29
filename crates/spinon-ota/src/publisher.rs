//! 개발용 발행 저장소. 검증된 그래프와 객체를 먼저 저장하고 이력 하나를 교체한다.
mod collection;
#[cfg(test)]
mod tests;
pub use collection::reclaim;

use crate::release::{Release, Signed, digest};
use crate::storage::{self, Store};
use crate::{Config, Error, Result, transfer};
use serde::{Deserialize, Serialize};
use spinon_graph::{Loader, MAX_MANIFEST};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Channel {
    initial_id: String,
    initial_hash: String,
    releases: Vec<Signed>,
}

type Channels = BTreeMap<String, Channel>;

// 일반 맵은 같은 이름이 반복되면 앞의 이력을 잃는다. 이스케이프를 푼 키로 먼저 확인한다.
fn unique_channels<'de, D>(deserializer: D) -> std::result::Result<Channels, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{Error, MapAccess, Visitor};
    struct UniqueChannels;
    impl<'de> Visitor<'de> for UniqueChannels {
        type Value = Channels;

        fn expecting(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            fmt.write_str("대상별 이력이 하나인 객체")
        }

        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Channels, A::Error> {
            let mut channels = Channels::new();
            while let Some(key) = map.next_key::<String>()? {
                let std::collections::btree_map::Entry::Vacant(slot) = channels.entry(key) else {
                    return Err(A::Error::custom("중복된 발행 대상"));
                };
                slot.insert(map.next_value()?);
            }
            Ok(channels)
        }
    }
    deserializer.deserialize_map(UniqueChannels)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    #[serde(deserialize_with = "unique_channels")]
    channels: Channels,
    checksum: String,
}

fn encode(value: &impl Serialize) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| Error::State)
}

struct Catalog {
    store: Store,
    root: PathBuf,
    original: Option<Vec<u8>>,
    channels: Channels,
}

impl Catalog {
    fn open(config: &Config) -> Result<Self> {
        let root = config.root.join("publisher-v1");
        let store = Store::open_root(root.clone())?;
        let path = root.join("channels.json");
        let initialized = store.initialized()?;
        let (original, channels) = match storage::bytes(&path, MAX_MANIFEST) {
            Ok(bytes) if initialized => {
                let index: Index = serde_json::from_slice(&bytes).map_err(|_| Error::State)?;
                if index.checksum != digest(&encode(&index.channels)?) {
                    return Err(Error::State);
                }
                (Some(bytes), index.channels)
            }
            Err(Error::Io(std::io::ErrorKind::NotFound)) if !initialized => (None, Channels::new()),
            _ => return Err(Error::State),
        };
        Ok(Self {
            store,
            root,
            original,
            channels,
        })
    }

    fn save(mut self) -> Result<()> {
        let bytes = encode(&Index {
            checksum: digest(&encode(&self.channels)?),
            channels: self.channels,
        })?;
        if bytes.len() > MAX_MANIFEST {
            return Err(Error::State);
        }
        // 마커가 남은 저장소에서 이력 유실을 첫 발행으로 해석하지 않는다.
        let index = self.root.join("channels.json");
        let current = || match (storage::bytes(&index, MAX_MANIFEST), &self.original) {
            (Ok(current), Some(old)) if &current == old => Ok(()),
            (Err(Error::Io(std::io::ErrorKind::NotFound)), None) => Ok(()),
            _ => Err(Error::State),
        };
        if self.original.is_none() {
            if self.store.initialized()? {
                return Err(Error::State);
            }
            current()?;
            self.store.initialize()?;
        }
        self.store.replace_if(&index, &bytes, |store| {
            if !store.initialized()? {
                return Err(Error::State);
            }
            current()
        })
    }
}

fn target(config: &Config) -> Result<String> {
    let host = &config.host;
    let fields = [
        &host.application_id,
        &host.platform,
        &host.architecture,
        &host.runtime_id,
        &config.channel,
    ];
    if fields
        .iter()
        .copied()
        .chain([&config.feature, &config.data_version, &config.key_id])
        .any(|s| s.is_empty() || s.len() > 4096 || s.trim() != s || s.chars().any(char::is_control))
    {
        return Err(Error::Format);
    }
    Ok(digest(&encode(&fields)?))
}

impl Channel {
    // 각 릴리스가 직전 원본 그래프의 해시를 인증한다. 복구용으로 예약한 순번도 건너뛴다.
    fn verify(&self, config: &Config) -> Result<Vec<Release>> {
        let mut seen = HashSet::from([self.initial_id.clone()]);
        let mut head = self.initial_hash.clone();
        let mut high_water = 0;
        let mut releases = Vec::new();
        for signed in &self.releases {
            let release = signed.verify(config)?;
            if release.base_sha256 != head
                || release.sequence <= high_water
                || !seen.insert(release.snapshot_id.clone())
            {
                return Err(Error::State);
            }
            high_water = release.rollback_sequence;
            head.clone_from(&release.graph_sha256);
            releases.push(release);
        }
        Ok(releases)
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Published {
    pub base_snapshot_id: String,
    pub snapshot_id: String,
    pub sequence: u64,
    pub written_objects: usize,
    pub reused_objects: usize,
    pub affected_scope: &'static str,
}

/// config.builtin은 호출자가 작업을 시작한 기준 그래프다. 첫 발행에도 명시해야 한다.
pub fn publish(config: &Config, directory: &Path, now: u64) -> Result<Published> {
    publish_inner(config, directory, now, None)
}

/// 앱에 지정할 전송량 한도를 한 번의 발행에 적용한다. 채널에는 한도를 저장하지 않는다.
pub fn publish_with_limit(
    config: &Config,
    directory: &Path,
    now: u64,
    max_wire_bytes: u64,
) -> Result<Published> {
    if !(1..=transfer::MAX_WIRE).contains(&max_wire_bytes) {
        return Err(Error::Size);
    }
    publish_inner(config, directory, now, Some(max_wire_bytes))
}

fn publish_inner(
    config: &Config,
    directory: &Path,
    now: u64,
    max_wire_bytes: Option<u64>,
) -> Result<Published> {
    let key = target(config)?;
    let signed = storage::signed(directory)?;
    let next = signed.verify(config)?;
    if next.rollback_expires_at <= now {
        return Err(Error::Expired);
    }
    let (base_body, base) = storage::load(&config.builtin, &config.host, Some(&next.base_sha256))?;
    let (body, graph) = storage::load(directory, &config.host, Some(&next.graph_sha256))?;
    if base.entry(&config.feature).is_none()
        || graph.entry(&config.feature).is_none()
        || graph.id() != next.snapshot_id
    {
        return Err(Error::Incompatible);
    }
    // 쓰기와 잠금 전에 묶음 크기를 확인한다. 그 사이에 바뀐 채널은 잠금 안에서 다시 판정한다.
    if let Some(limit) = max_wire_bytes {
        transfer::encode_verified(&signed, &next, &base, &body, &graph, std::io::sink(), limit)?;
    }
    let mut catalog = Catalog::open(config)?;
    let channel = catalog.channels.entry(key).or_insert_with(|| Channel {
        initial_id: base.id().to_owned(),
        initial_hash: next.base_sha256.clone(),
        releases: Vec::new(),
    });
    let releases = channel.verify(config)?;
    let head = releases.last();
    if head.map_or(&channel.initial_hash, |r| &r.graph_sha256) != &next.base_sha256 {
        return Err(Error::Stale);
    }
    if next.sequence <= head.map_or(0, |r| r.rollback_sequence)
        || graph.id() == channel.initial_id
        || releases.iter().any(|r| r.snapshot_id == graph.id())
    {
        return Err(Error::Replay);
    }
    if head.is_none() {
        catalog.store.persist(&base, &base_body)?;
    } else {
        catalog
            .store
            .snapshot(config, channel.releases.last().ok_or(Error::State)?)?;
    }
    let written = catalog.store.persist(&graph, &body)?;
    catalog.store.snapshot(config, &signed)?;
    channel.releases.push(signed);
    catalog.save()?;
    Ok(Published {
        base_snapshot_id: base.id().to_owned(),
        snapshot_id: next.snapshot_id,
        sequence: next.sequence,
        written_objects: written,
        reused_objects: graph.object_count() - written,
        affected_scope: "app",
    })
}

fn output(path: &Path, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pulled {
    pub snapshot_id: String,
    pub fetched_objects: usize,
    pub reused_objects: usize,
}

/// 설치 중인 그래프에 바로 이어지는 서명본만 꺼낸다. 최신 상태면 디렉터리를 만들지 않는다.
pub fn pull(config: &Config, out: &Path, now: u64) -> Result<Option<Pulled>> {
    let key = target(config)?;
    let (base_body, base) = storage::load(&config.builtin, &config.host, None)?;
    if base.entry(&config.feature).is_none() {
        return Err(Error::Incompatible);
    }
    let hash = digest(&base_body);
    let catalog = Catalog::open(config)?;
    let channel = catalog.channels.get(&key).ok_or(Error::Stale)?;
    let releases = channel.verify(config)?;
    let Some(index) = releases.iter().position(|r| r.base_sha256 == hash) else {
        return if releases.last().is_some_and(|r| r.graph_sha256 == hash) {
            Ok(None)
        } else {
            Err(Error::Stale)
        };
    };
    let release = &releases[index];
    if release.rollback_expires_at <= now {
        return Err(Error::Expired);
    }
    let signed = &channel.releases[index];
    let manifest = storage::bytes(
        &catalog.root.join("graphs").join(&release.graph_sha256),
        MAX_MANIFEST,
    )?;
    if digest(&manifest) != release.graph_sha256 {
        return Err(Error::Integrity);
    }
    // 기준 그래프를 검사하면서 읽은 바이트만 빌린다. 원본 파일 경로를 다시 열지 않는다.
    let cached: BTreeMap<_, _> = base.objects().map(|(id, data)| (&id[7..], data)).collect();
    let mut reused = 0;
    let mut loader = Loader::new(config.host.clone());
    let graph = loader
        .load(&manifest, |hex| -> std::io::Result<Box<dyn Read + '_>> {
            if let Some(data) = cached.get(hex) {
                reused += 1;
                return Ok(Box::new(*data));
            }
            let path = catalog.root.join("objects").join(hex);
            if !fs::symlink_metadata(&path)?.is_file() {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            Ok(Box::new(File::open(path)?))
        })
        .map_err(Error::Graph)?;
    if graph.id() != release.snapshot_id || graph.entry(&config.feature).is_none() {
        return Err(Error::Incompatible);
    }
    write_graph(out, graph, &manifest, signed)?;
    Ok(Some(Pulled {
        snapshot_id: release.snapshot_id.clone(),
        fetched_objects: graph.object_count() - reused,
        reused_objects: reused,
    }))
}

pub(crate) fn write_graph(
    out: &Path,
    graph: &spinon_graph::Snapshot,
    manifest: &[u8],
    signed: &Signed,
) -> Result<()> {
    fs::create_dir(out)?;
    let objects = out.join("objects");
    fs::create_dir(&objects)?;
    for (id, data) in graph.objects() {
        output(&objects.join(&id[7..]), data)?;
    }
    File::open(&objects)?.sync_all()?;
    output(&out.join("manifest.json"), manifest)?;
    output(&out.join("release.sig"), &signed.signature)?;
    // 설치기가 먼저 읽는 파일을 마지막에 기록한다.
    output(&out.join("release.json"), signed.body.as_bytes())?;
    File::open(out)?.sync_all()?;
    Ok(())
}
