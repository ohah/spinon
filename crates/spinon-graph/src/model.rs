use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize};
use std::{fmt, marker::PhantomData};

// Serde의 구조체는 필드 순서대로 나열한 배열도 받을 수 있다. 모든 깊이에서 객체만 허용한다.
fn object<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    struct Object<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("JSON 객체")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }
    d.deserialize_map(Object(PhantomData))
}

#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Record<T>(#[serde(deserialize_with = "object")] T);

fn records<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<Record<T>>::deserialize(d)?
        .into_iter()
        .map(|r| r.0)
        .collect())
}

pub fn parse(input: &[u8]) -> serde_json::Result<Manifest> {
    serde_json::from_slice::<Record<Manifest>>(input).map(|r| r.0)
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Manifest {
    pub graph_schema_version: u64,
    pub application_id: String,
    #[serde(deserialize_with = "object")]
    pub target: Target,
    pub runtime_id: String,
    pub snapshot_id: String,
    #[serde(deserialize_with = "records")]
    pub features: Vec<Feature>,
    #[serde(deserialize_with = "records")]
    pub chunks: Vec<Chunk>,
    #[serde(deserialize_with = "records")]
    pub resources: Vec<Resource>,
    #[serde(deserialize_with = "records")]
    pub objects: Vec<Content>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub platform: String,
    pub architecture: String,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Feature {
    pub id: String,
    pub entry_chunk_id: String,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Chunk {
    pub id: String,
    pub kind: String,
    pub module_format: String,
    pub javascript_resource_id: String,
    #[serde(deserialize_with = "records")]
    pub dependencies: Vec<Dependency>,
    pub resource_ids: Vec<String>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Dependency {
    pub kind: String,
    pub specifier: String,
    pub chunk_id: String,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Resource {
    pub id: String,
    pub kind: String,
    pub object_id: String,
    pub media_type: String,
    #[serde(
        default,
        deserialize_with = "records",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub references: Vec<Reference>,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Reference {
    pub kind: String,
    pub resource_id: String,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Content {
    pub id: String,
    pub size_bytes: u64,
}
