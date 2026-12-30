use crate::{Config, Error, Result};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub(crate) fn digest(data: &[u8]) -> String {
    hex_digest(&Sha256::digest(data))
}

pub(crate) fn hex_digest(bytes: &[u8]) -> String {
    bytes.iter().map(|v| format!("{v:02x}")).collect()
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Signed {
    pub body: String,
    pub signature: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Release {
    release_schema_version: u32,
    key_id: String,
    channel: String,
    data_version: String,
    pub snapshot_id: String,
    pub graph_sha256: String,
    pub base_sha256: String,
    pub sequence: u64,
    pub rollback_sequence: u64,
    pub rollback_expires_at: u64,
}

impl Signed {
    // 하나의 서명이 새 그래프와 그 그래프에서만 쓸 수 있는 복구 승인을 함께 묶는다.
    pub fn verify(&self, config: &Config) -> Result<Release> {
        let mut message = b"spinon-ota-release-v1\0".to_vec();
        message.extend_from_slice(self.body.as_bytes());
        UnparsedPublicKey::new(&ED25519, config.public_key)
            .verify(&message, &self.signature)
            .map_err(|_| Error::Signature)?;
        if !self.body.trim_start().starts_with('{') {
            return Err(Error::Format);
        }
        let release: Release = serde_json::from_str(&self.body).map_err(|_| Error::Format)?;
        if release.release_schema_version != 1
            || release.channel != config.channel
            || release.key_id != config.key_id
            || release.data_version != config.data_version
        {
            return Err(Error::Incompatible);
        }
        let hex = |s: &str| {
            s.len() == 64
                && s.bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        };
        if !hex(&release.graph_sha256)
            || !hex(&release.base_sha256)
            || release.graph_sha256 == release.base_sha256
            || release.sequence == 0
            || release.sequence.checked_add(1) != Some(release.rollback_sequence)
            || release.rollback_expires_at == 0
        {
            return Err(Error::Format);
        }
        Ok(release)
    }
}
