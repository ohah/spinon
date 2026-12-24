use std::collections::BTreeMap;

use spinon_core::{IntrinsicSizeRevision, NodeId};

use crate::{LayoutError, LayoutSourceRevision};

/// HTML replaced leaf에 완료된 리소스가 제공한 자연 크기 metadata입니다.
/// 자연 너비·높이·비율은 각각 없을 수 있습니다. 세 값이 모두 `None`인 entry는
/// 성공적으로 조사했지만 자연 sizing 정보가 없는 리소스입니다. `Some(0), Some(0)`은
/// 요청 완료 전의 크기 없는 pending image를 나타내며, snapshot entry 자체가 없는 상태와 다릅니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutIntrinsicSize {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub aspect_ratio: Option<f32>,
}

impl LayoutIntrinsicSize {
    pub const fn new(width: f32, height: f32) -> Self {
        Self {
            width: Some(width),
            height: Some(height),
            aspect_ratio: None,
        }
    }

    pub const fn from_natural_parts(
        width: Option<f32>,
        height: Option<f32>,
        aspect_ratio: Option<f32>,
    ) -> Self {
        Self {
            width,
            height,
            aspect_ratio,
        }
    }

    pub const fn no_natural_dimensions() -> Self {
        Self::from_natural_parts(None, None, None)
    }

    pub fn natural_aspect_ratio(self) -> Option<f32> {
        match (self.width, self.height) {
            (Some(width), Some(height)) if width > 0.0 && height > 0.0 => Some(width / height),
            _ => self.aspect_ratio,
        }
    }
}

/// 기본 HTML에서는 상위 계층이 이미지 요소와 측정 출처를 검사한 뒤에만
/// 해석된 크기 제한을 적용한다. 다른 측정 API의 허용 범위는 유지한다.
#[derive(Clone, Copy)]
pub(super) enum IntrinsicInputs<'a> {
    Standard(Option<&'a LayoutIntrinsicSizeSnapshot>),
    RootHtml(Option<&'a LayoutIntrinsicSizeSnapshot>),
}

impl<'a> IntrinsicInputs<'a> {
    pub(super) fn snapshot(self) -> Option<&'a LayoutIntrinsicSizeSnapshot> {
        match self {
            Self::Standard(snapshot) | Self::RootHtml(snapshot) => snapshot,
        }
    }

    /// 절대 위치 상자를 Taffy가 직접 놓는 화면인지 확인합니다.
    pub(super) fn is_root_html(self) -> bool {
        matches!(self, Self::RootHtml(_))
    }

    pub(super) fn contains(self, node: &NodeId) -> bool {
        self.snapshot().is_some_and(|s| s.sizes.contains_key(node))
    }

    pub(super) fn decoded_image(self, node: NodeId) -> bool {
        let Self::RootHtml(Some(snapshot)) = self else {
            return false;
        };
        snapshot.sizes.get(&node).is_some_and(|size| {
            [size.width, size.height]
                .into_iter()
                .all(|axis| axis.is_some_and(|v| v.is_finite() && v > 0.))
        })
    }
}

/// 같은 layout source의 replaced-resource natural metadata와 revision을 묶은 immutable 입력입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutIntrinsicSizeSnapshot {
    source: LayoutSourceRevision,
    revision: IntrinsicSizeRevision,
    sizes: BTreeMap<NodeId, LayoutIntrinsicSize>,
}

impl LayoutIntrinsicSizeSnapshot {
    pub fn new(
        source: LayoutSourceRevision,
        revision: IntrinsicSizeRevision,
        entries: impl IntoIterator<Item = (NodeId, LayoutIntrinsicSize)>,
    ) -> Result<Self, LayoutError> {
        let mut sizes = BTreeMap::new();
        for (node, size) in entries {
            if sizes.insert(node, size).is_some() {
                return Err(LayoutError::DuplicateIntrinsicSizeNode(node));
            }
        }
        Ok(Self {
            source,
            revision,
            sizes,
        })
    }

    pub const fn source(&self) -> LayoutSourceRevision {
        self.source
    }

    pub const fn revision(&self) -> IntrinsicSizeRevision {
        self.revision
    }

    pub fn sizes(&self) -> &BTreeMap<NodeId, LayoutIntrinsicSize> {
        &self.sizes
    }
}
