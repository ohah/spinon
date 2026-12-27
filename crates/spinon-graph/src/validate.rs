use super::{Error, GRAPH_SCHEMA_VERSION, Host, MAX_OBJECT, MAX_TOTAL, Snapshot};
use crate::model::Manifest;
use std::collections::{HashMap, HashSet};

fn identifier(id: &str) -> Result<(), Error> {
    if id.len() > 4096 {
        return Err(Error::Limit);
    }
    if id.trim().is_empty() || id.trim() != id || id.chars().any(char::is_control) {
        Err(Error::Identifier)
    } else {
        Ok(())
    }
}

fn index<'a>(ids: impl Iterator<Item = &'a str>) -> Result<HashMap<String, usize>, Error> {
    let mut result = HashMap::new();
    for (i, id) in ids.enumerate() {
        identifier(id)?;
        if result.insert(id.to_owned(), i).is_some() {
            return Err(Error::Duplicate);
        }
    }
    Ok(result)
}

fn local_specifier(s: &str) -> bool {
    let Some(path) = s.strip_prefix("./").or_else(|| s.strip_prefix("../")) else {
        return false;
    };
    !path.is_empty()
        && !path.starts_with('/')
        && !s.contains('\\')
        && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

impl Snapshot {
    pub(super) fn validate(
        manifest: Manifest,
        host: &Host,
        fingerprint: [u8; 32],
    ) -> Result<Self, Error> {
        if manifest.graph_schema_version != GRAPH_SCHEMA_VERSION {
            return Err(Error::Version);
        }
        for (actual, expected) in [
            (&manifest.application_id, &host.application_id),
            (&manifest.target.platform, &host.platform),
            (&manifest.target.architecture, &host.architecture),
            (&manifest.runtime_id, &host.runtime_id),
        ] {
            identifier(actual)?;
            if actual != expected {
                return Err(Error::Incompatible);
            }
        }
        identifier(&manifest.snapshot_id)?;
        if manifest.features.is_empty() {
            return Err(Error::Reference);
        }
        let features = index(manifest.features.iter().map(|v| v.id.as_str()))?;
        let chunks = index(manifest.chunks.iter().map(|v| v.id.as_str()))?;
        let resources = index(manifest.resources.iter().map(|v| v.id.as_str()))?;
        let objects = index(manifest.objects.iter().map(|v| v.id.as_str()))?;
        let mut total = 0;
        for object in &manifest.objects {
            let hex = object.id.strip_prefix("sha256:").ok_or(Error::Identifier)?;
            if hex.len() != 64
                || !hex
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                return Err(Error::Identifier);
            }
            if object.size_bytes > MAX_OBJECT || object.size_bytes > MAX_TOTAL - total {
                return Err(Error::Limit);
            }
            total += object.size_bytes;
        }

        let chunk = |id: &str| chunks.get(id).copied().ok_or(Error::Reference);
        let resource = |id: &str| resources.get(id).copied().ok_or(Error::Reference);
        let mut modules = Vec::new();
        let mut assets = Vec::new();
        for feature in &manifest.features {
            let i = chunk(&feature.entry_chunk_id)?;
            if manifest.chunks[i].kind != "entry" {
                return Err(Error::Reference);
            }
            modules.push(i);
        }
        let mut seen = HashSet::new();
        while let Some(i) = modules.pop() {
            if !seen.insert(i) {
                continue;
            }
            let source = &manifest.chunks[i];
            if source.module_format != "esm"
                || !matches!(
                    source.kind.as_str(),
                    "entry" | "shared" | "static" | "dynamic"
                )
            {
                return Err(Error::Module);
            }
            let js = resource(&source.javascript_resource_id)?;
            if manifest.resources[js].kind != "javascript" {
                return Err(Error::Reference);
            }
            assets.push(js);
            for id in &source.resource_ids {
                let dest = resource(id)?;
                if manifest.resources[dest].kind == "javascript" {
                    return Err(Error::Reference);
                }
                assets.push(dest);
            }
            let mut targets = HashMap::new();
            for edge in &source.dependencies {
                if !matches!(edge.kind.as_str(), "static" | "dynamic")
                    || !local_specifier(&edge.specifier)
                {
                    return Err(Error::Module);
                }
                let dest = chunk(&edge.chunk_id)?;
                if targets
                    .insert(&edge.specifier, dest)
                    .is_some_and(|old| old != dest)
                {
                    return Err(Error::Module);
                }
                modules.push(dest);
            }
        }
        if seen.len() != chunks.len() {
            return Err(Error::Unreachable);
        }
        seen.clear();
        let mut referenced = HashSet::new();
        while let Some(i) = assets.pop() {
            if !seen.insert(i) {
                continue;
            }
            let source = &manifest.resources[i];
            identifier(&source.media_type)?;
            if !matches!(
                source.kind.as_str(),
                "javascript" | "stylesheet" | "font" | "image"
            ) || !objects.contains_key(&source.object_id)
            {
                return Err(Error::Reference);
            }
            referenced.insert(&source.object_id);
            for edge in &source.references {
                let dest = resource(&edge.resource_id)?;
                if source.kind != "stylesheet"
                    || !matches!(
                        (edge.kind.as_str(), manifest.resources[dest].kind.as_str()),
                        ("stylesheet-import", "stylesheet") | ("asset-url", "font" | "image")
                    )
                {
                    return Err(Error::Reference);
                }
                assets.push(dest);
            }
        }
        if seen.len() != resources.len() || referenced.len() != objects.len() {
            return Err(Error::Unreachable);
        }
        Ok(Self {
            manifest,
            fingerprint,
            features,
            chunks,
            resources,
            bytes: HashMap::new(),
        })
    }
}
