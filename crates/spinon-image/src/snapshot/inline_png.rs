use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use spinon_core::{
    DocumentGeneration, HostDocumentSnapshot, HostNodeHandle, IntrinsicSizeRevision, NodeId,
};

use super::{ImageResourceSnapshot, ImageSnapshotError, next_snapshot_budget, source_revision};
use crate::request::{MAX_SRC_CODE_UNITS, document_src};
use crate::{DecodedImage, PngDecoder};

/// 세션에서 한 번만 고정한다. 같은 객체의 여러 주소는 원본을 공유한다.
pub type GraphPngSources = HashMap<String, Arc<Vec<u8>>>;

/// 한 문서 세대에서 직전 계산에 쓰인 PNG만 보관한다.
/// 노드, 문서, 배치 결과와 요청 완료는 보관하지 않는다.
#[derive(Default)]
pub struct InlinePngCache {
    sources: Arc<OnceLock<GraphPngSources>>,
    generation: Option<DocumentGeneration>,
    images: HashMap<Vec<u16>, Arc<DecodedImage>>,
    backgrounds: BTreeMap<String, Arc<DecodedImage>>,
}

impl InlinePngCache {
    pub fn with_graph(sources: Arc<OnceLock<GraphPngSources>>) -> Self {
        Self {
            sources,
            ..Self::default()
        }
    }

    pub fn clear(&mut self) {
        self.images.clear();
        self.backgrounds.clear();
        self.generation = None;
    }

    /// 현재 문서의 각 요소를 다시 검사하고, 정확히 같은 주소의 픽셀만 공유한다.
    pub fn snapshot(
        &mut self,
        document: &HostDocumentSnapshot,
        revision: IntrinsicSizeRevision,
        elements: impl IntoIterator<Item = HostNodeHandle>,
    ) -> Result<ImageResourceSnapshot, ImageSnapshotError> {
        let sources = Arc::clone(&self.sources);
        self.load(document, revision, elements, |src, id| {
            if src.first() == Some(&u16::from(b's')) {
                let key =
                    String::from_utf16(src).map_err(|_| ImageSnapshotError::InvalidRequest(id))?;
                if key.starts_with("spinon:///images/") {
                    let bytes = sources
                        .get()
                        .and_then(|entries| entries.get(&key))
                        .ok_or(ImageSnapshotError::UnsupportedSource(id))?;
                    return PngDecoder
                        .decode(bytes)
                        .map_err(|_| ImageSnapshotError::InvalidPng(id));
                }
            }
            decode(src, id)
        })
    }

    /// 같은 문서의 img 계산 직후 배경을 읽습니다. 같은 주소는 픽셀을 공유하지만
    /// 요소와 배경 층마다 디코드된 바이트와 개수를 따로 셉니다.
    pub fn background_snapshot<'a>(
        &mut self,
        inline: Option<&ImageResourceSnapshot>,
        requests: impl IntoIterator<Item = (NodeId, &'a str)>,
    ) -> Result<BTreeMap<String, Arc<DecodedImage>>, ImageSnapshotError> {
        let mut previous = std::mem::take(&mut self.backgrounds);
        let mut current: BTreeMap<String, Arc<DecodedImage>> = BTreeMap::new();
        let (mut count, mut bytes) = inline.map_or((0, 0), |items| {
            (
                items.images().len(),
                items.images().values().map(|v| v.byte_len()).sum(),
            )
        });
        for (node, url) in requests {
            next_snapshot_budget(count, bytes, 0)?;
            let source = self
                .sources
                .get()
                .and_then(|sources| sources.get(url))
                .filter(|_| url.starts_with("spinon:///images/"))
                .ok_or(ImageSnapshotError::UnsupportedSource(node))?;
            let image = if let Some(found) = current.get(url) {
                Arc::clone(found)
            } else {
                let key: Vec<_> = url.encode_utf16().collect();
                let decoded = match self
                    .images
                    .get(&key)
                    .cloned()
                    .or_else(|| previous.remove(url))
                {
                    Some(cached) => cached,
                    None => Arc::new(
                        PngDecoder
                            .decode(source)
                            .map_err(|_| ImageSnapshotError::InvalidPng(node))?,
                    ),
                };
                current.insert(url.to_owned(), Arc::clone(&decoded));
                decoded
            };
            (count, bytes) = next_snapshot_budget(count, bytes, image.byte_len())?;
        }
        self.backgrounds = current.clone();
        Ok(current)
    }

    fn load(
        &mut self,
        document: &HostDocumentSnapshot,
        revision: IntrinsicSizeRevision,
        elements: impl IntoIterator<Item = HostNodeHandle>,
        mut decode_png: impl FnMut(&[u16], NodeId) -> Result<DecodedImage, ImageSnapshotError>,
    ) -> Result<ImageResourceSnapshot, ImageSnapshotError> {
        // 실패하면 이전 원본과 이번 계산의 중간 결과를 모두 놓는다.
        let mut previous = std::mem::take(&mut self.images);
        if self.generation.take() != Some(document.generation()) {
            previous.clear();
            self.backgrounds.clear();
        }
        let mut unique: HashMap<&[u16], Arc<DecodedImage>> = HashMap::new();
        // 보관할 키는 문서 순회 순서대로 고른다. 해시맵의 순회 순서에 의존하지 않는다.
        let mut remaining = MAX_SRC_CODE_UNITS;
        let mut retained = HashMap::new();
        let mut images = BTreeMap::new();
        let mut total = 0;
        for element in elements {
            let id = element.id();
            if images.contains_key(&id) {
                return Err(ImageSnapshotError::DuplicateNode(id));
            }
            next_snapshot_budget(images.len(), total, 0)?;
            let src = document_src(document, element)
                .map_err(|_| ImageSnapshotError::InvalidRequest(id))?
                .code_units();
            let image = match unique.entry(src) {
                std::collections::hash_map::Entry::Occupied(slot) => Arc::clone(slot.get()),
                std::collections::hash_map::Entry::Vacant(slot) => {
                    let (key, image) = match previous.remove_entry(src) {
                        Some((key, found)) => (Some(key), found),
                        None => (None, Arc::new(decode_png(src, id)?)),
                    };
                    if src.len() <= remaining {
                        remaining -= src.len();
                        retained.insert(key.unwrap_or_else(|| src.to_vec()), Arc::clone(&image));
                    }
                    slot.insert(Arc::clone(&image));
                    image
                }
            };
            // 같은 픽셀이라도 각 요소가 차지할 논리 크기를 따로 센다.
            (_, total) = next_snapshot_budget(images.len(), total, image.byte_len())?;
            images.insert(id, image);
        }
        // 다음 계산을 위해 복사하는 키의 합을 한 요청의 src 길이로 제한한다.
        // 이번 입력은 문서에서 빌린 키를 쓰므로 보관 한도 때문에 디코드를 반복하지 않는다.
        self.images = retained;
        self.generation = Some(document.generation());
        Ok(ImageResourceSnapshot {
            source: source_revision(document),
            revision,
            images,
            failures: BTreeMap::new(),
        })
    }
}

fn decode(src: &[u16], id: NodeId) -> Result<DecodedImage, ImageSnapshotError> {
    let source = String::from_utf16(src).map_err(|_| ImageSnapshotError::InvalidRequest(id))?;
    let url = data_url::DataUrl::process(&source)
        .map_err(|_| ImageSnapshotError::UnsupportedSource(id))?;
    if !url.mime_type().matches("image", "png") {
        return Err(ImageSnapshotError::UnsupportedSource(id));
    }
    let (bytes, _) = url
        .decode_to_vec()
        .map_err(|_| ImageSnapshotError::InvalidPng(id))?;
    PngDecoder
        .decode(&bytes)
        .map_err(|_| ImageSnapshotError::InvalidPng(id))
}

#[cfg(test)]
mod tests;
