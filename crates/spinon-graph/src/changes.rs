use super::Snapshot;
use std::collections::{BTreeSet, HashMap, HashSet};

/// 발행 도구가 두 빌드의 채널 및 논리 ID 대응을 검증한 경우에만 기능 단위로 좁힌다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Continuity {
    Unknown,
    SameChannelAndLogicalIds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    App,
    Features,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Changes {
    pub affected_scope: Scope,
    pub affected_feature_ids: BTreeSet<String>,
    pub new_object_ids: BTreeSet<String>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Node<'a> {
    Feature(&'a str),
    Chunk(&'a str),
    Resource(&'a str),
}

impl Snapshot {
    /// 입력은 검증을 마친 스냅샷이다. 객체 차이는 전송 후보이며 서버의 보유 여부와 무관하다.
    pub fn changes_since(&self, base: Option<&Self>, continuity: Continuity) -> Changes {
        let Some(old) = base.filter(|old| {
            continuity == Continuity::SameChannelAndLogicalIds
                && old.manifest.application_id == self.manifest.application_id
                && old.manifest.target == self.manifest.target
                && old.manifest.runtime_id == self.manifest.runtime_id
                && (old.id() != self.id() || old.fingerprint == self.fingerprint)
        }) else {
            return Changes {
                affected_scope: Scope::App,
                affected_feature_ids: BTreeSet::new(),
                new_object_ids: self.bytes.keys().cloned().collect(),
            };
        };

        // 삭제된 경로와 새로 생긴 경로를 각 그래프에서 따로 추적한다.
        let mut affected = BTreeSet::new();
        self.trace_changes(old, &mut affected);
        old.trace_changes(self, &mut affected);
        Changes {
            affected_scope: Scope::Features,
            affected_feature_ids: affected,
            new_object_ids: self
                .bytes
                .keys()
                .filter(|id| !old.bytes.contains_key(*id))
                .cloned()
                .collect(),
        }
    }

    fn trace_changes(&self, other: &Self, affected: &mut BTreeSet<String>) {
        use Node::*;
        let mut parents: HashMap<Node, Vec<Node>> = HashMap::new();
        let mut changed = Vec::new();
        for feature in &self.manifest.features {
            let key = Feature(&feature.id);
            parents
                .entry(Chunk(&feature.entry_chunk_id))
                .or_default()
                .push(key);
            if other
                .features
                .get(&feature.id)
                .map(|&i| &other.manifest.features[i])
                != Some(feature)
            {
                changed.push(key);
            }
        }
        for chunk in &self.manifest.chunks {
            let key = Chunk(&chunk.id);
            if other
                .chunks
                .get(&chunk.id)
                .map(|&i| &other.manifest.chunks[i])
                != Some(chunk)
            {
                changed.push(key);
            }
            for edge in &chunk.dependencies {
                parents.entry(Chunk(&edge.chunk_id)).or_default().push(key);
            }
            for id in std::iter::once(&chunk.javascript_resource_id).chain(&chunk.resource_ids) {
                parents.entry(Resource(id)).or_default().push(key);
            }
        }
        for resource in &self.manifest.resources {
            let key = Resource(&resource.id);
            let same = other.resources.get(&resource.id).is_some_and(|&i| {
                let old = &other.manifest.resources[i];
                // mediaType은 진단용이다. 참조의 종류와 순서는 실행 의미에 포함한다.
                old.kind == resource.kind
                    && old.object_id == resource.object_id
                    && old.references == resource.references
            });
            if !same {
                changed.push(key);
            }
            for edge in &resource.references {
                parents
                    .entry(Resource(&edge.resource_id))
                    .or_default()
                    .push(key);
            }
        }
        let mut visited = HashSet::new();
        while let Some(key) = changed.pop() {
            if !visited.insert(key) {
                continue;
            }
            if let Feature(id) = key {
                affected.insert(id.to_owned());
            }
            if let Some(incoming) = parents.get(&key) {
                changed.extend(incoming);
            }
        }
    }
}
