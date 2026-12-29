use crate::model::{Chunk, Feature, Resource};
use crate::{Error, Snapshot};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Input<'a> {
    snapshot_id: &'a str,
    manifest_sha256: String,
}

impl<'a> From<&'a Snapshot> for Input<'a> {
    fn from(graph: &'a Snapshot) -> Self {
        Self {
            snapshot_id: graph.id(),
            manifest_sha256: graph
                .fingerprint
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Delta<'a, T> {
    before: Option<&'a T>,
    after: Option<&'a T>,
}

type Deltas<'a, T> = BTreeMap<&'a str, Delta<'a, T>>;

#[derive(Serialize)]
pub struct Review<'a> {
    base: Input<'a>,
    candidate: Input<'a>,
    features: Deltas<'a, Feature>,
    chunks: Deltas<'a, Chunk>,
    resources: Deltas<'a, Resource>,
}

fn compare<'a, T: Eq>(
    old: &'a [T],
    new: &'a [T],
    previous: &'a HashMap<String, usize>,
    current: &'a HashMap<String, usize>,
) -> Deltas<'a, T> {
    let mut result = BTreeMap::new();
    for (id, &i) in previous {
        let before = Some(&old[i]);
        let after = current.get(id).map(|&j| &new[j]);
        if before != after {
            result.insert(id.as_str(), Delta { before, after });
        }
    }
    for (id, &j) in current {
        if !previous.contains_key(id) {
            result.insert(
                id.as_str(),
                Delta {
                    before: None,
                    after: Some(&new[j]),
                },
            );
        }
    }
    result
}

impl Snapshot {
    /// 두 고정 입력의 선언을 ID로 대조한다. 채널 연속성이나 배포 자격은 판정하지 않는다.
    pub fn review_since<'a>(&'a self, base: &'a Self) -> Result<Review<'a>, Error> {
        let old = &base.manifest;
        let new = &self.manifest;
        self.check_pair(base)?;
        Ok(Review {
            base: base.into(),
            candidate: self.into(),
            features: compare(&old.features, &new.features, &base.features, &self.features),
            chunks: compare(&old.chunks, &new.chunks, &base.chunks, &self.chunks),
            resources: compare(
                &old.resources,
                &new.resources,
                &base.resources,
                &self.resources,
            ),
        })
    }
}
