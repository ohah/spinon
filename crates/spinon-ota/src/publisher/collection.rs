//! 기기별 복구와 달리 발행 저장소에서는 모든 채널의 최초 기준과 중간 버전을 유지한다.
use super::{Index, digest, encode, target};
use crate::storage::{Live, Store, bytes, directory};
use crate::{Config, Error, ReclaimStats, Result};
use spinon_graph::MAX_MANIFEST;
use std::collections::BTreeMap;

/// 모든 발행 대상을 한 번씩 지정한다. 단독 잠금 아래 저장소의 서명과 원본을 재검사한다.
/// 기존 빌드 경로는 사용하지 않는다. apply가 거짓이면 파일을 변경하지 않는다.
pub fn reclaim(configs: &[Config], apply: bool) -> Result<ReclaimStats> {
    let parent = &configs.first().ok_or(Error::Format)?.root;
    let mut targets = BTreeMap::new();
    for config in configs {
        if &config.root != parent || targets.insert(target(config)?, config).is_some() {
            return Err(Error::Format);
        }
    }
    directory(parent)?;
    let root = parent.join("publisher-v1");
    let store = Store::existing(root.clone())?;
    let index = root.join("channels.json");
    let marker = root.join("initialized");
    let original = bytes(&index, MAX_MANIFEST)?;
    let catalog: Index = serde_json::from_slice(&original).map_err(|_| Error::State)?;
    // 작성기가 기록한 원문까지 대조해 중복 채널 키가 역직렬화 중 누락되는 것을 막는다.
    if bytes(&marker, 1)? != b"1"
        || catalog.checksum != digest(&encode(&catalog.channels)?)
        || encode(&catalog)? != original
        || !catalog.channels.keys().eq(targets.keys())
    {
        return Err(Error::State);
    }
    let mut live = Live::default();
    for (key, channel) in catalog.channels {
        let config = targets[&key];
        let releases = channel.verify(config)?;
        if releases.is_empty() {
            return Err(Error::State);
        }
        let first = store.stored_graph(config, &channel.initial_hash, &channel.initial_id)?;
        live.keep(channel.initial_hash, first);
        for release in releases {
            let snapshot =
                store.stored_graph(config, &release.graph_sha256, &release.snapshot_id)?;
            live.keep(release.graph_sha256, snapshot);
        }
    }
    live.reclaim(&root, apply, || {
        store.require_owner()?;
        if bytes(&index, MAX_MANIFEST)? != original || bytes(&marker, 1)? != b"1" {
            return Err(Error::State);
        }
        Ok(())
    })
}
