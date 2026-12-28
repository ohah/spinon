use std::sync::Arc;

use linebender_resource_handle::Blob;
use parley::{
    FontContext,
    fontique::{Collection, CollectionOptions, GenericFamily, SourceCache},
};

use crate::{FontRegistryRevision, TextLayoutError, snapshot::FontRegistryToken};

use super::TextLayoutEngine;

/// 일반 글꼴 이름마다 Android의 `fonts.xml`이 정한 글꼴을 쓴다.
///
/// Fontique는 `monospace`의 글꼴을 찾지 못한다. `sans-serif`에는 Roboto Flex를 고르는데,
/// 이 글꼴의 기울임 축에는 부호가 반대인 값을 넣어서 글자가 기울지 않는다.
fn use_android_generic_families(collection: &mut Collection) {
    for (generic, names) in [
        (GenericFamily::SansSerif, ["Roboto", "Noto Sans"]),
        (GenericFamily::SystemUi, ["Roboto", "Noto Sans"]),
        (GenericFamily::Monospace, ["Droid Sans Mono", "Cutive Mono"]),
    ] {
        let families: Vec<_> = names
            .into_iter()
            .filter_map(|name| collection.family_id(name))
            .collect();
        if !families.is_empty() {
            collection.set_generic_families(generic, families.into_iter());
        }
    }
}

impl TextLayoutEngine {
    /// 시스템 폰트 검색을 끈 font registry로 시작합니다.
    pub fn new_without_system_fonts() -> Self {
        Self::new_with_system_font_discovery(false)
    }

    /// Android·Apple runtime에서는 OS 글꼴을, 그 밖의 host에서는 고정 registry를 사용합니다.
    pub fn new_for_runtime() -> Self {
        #[cfg(any(target_os = "android", target_vendor = "apple"))]
        {
            Self::new_with_system_font_discovery(true)
        }
        #[cfg(not(any(target_os = "android", target_vendor = "apple")))]
        {
            Self::new_without_system_fonts()
        }
    }

    fn new_with_system_font_discovery(system_fonts: bool) -> Self {
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts,
        });
        if cfg!(target_os = "android") && system_fonts {
            use_android_generic_families(&mut collection);
        }
        Self {
            system_fonts,
            font_context: FontContext {
                collection,
                source_cache: SourceCache::default(),
            },
            layout_context: parley::LayoutContext::new(),
            font_registry_revision: FontRegistryRevision::default(),
            font_registry_token: FontRegistryToken::new(),
            device_scale_factor: 1.0,
        }
    }

    /// 명시적으로 제공한 글꼴 데이터만 registry에 등록합니다.
    pub fn register_font(
        &mut self,
        expected_family: &str,
        bytes: impl AsRef<[u8]>,
    ) -> Result<FontRegistryRevision, TextLayoutError> {
        let bytes = bytes.as_ref();
        let next_revision = FontRegistryRevision(
            self.font_registry_revision
                .0
                .checked_add(1)
                .ok_or(TextLayoutError::FontRevisionOverflow)?,
        );
        // 실패한 font 등록이 live registry에 남지 않도록 복제본에서 검증합니다.
        let font_data = Arc::new(bytes.to_vec());
        let mut candidate = self.font_context.collection.clone();
        let registered = candidate.register_fonts(Blob::new(font_data.clone()), None);
        let expected_family_id = candidate.family_id(expected_family);
        if !registered
            .iter()
            .any(|(family_id, _)| Some(*family_id) == expected_family_id)
        {
            return Err(TextLayoutError::InvalidFontData(expected_family.to_owned()));
        }
        self.font_context.collection = candidate;
        self.font_registry_token = FontRegistryToken::new();
        self.font_registry_revision = next_revision;
        Ok(next_revision)
    }

    pub const fn font_registry_revision(&self) -> FontRegistryRevision {
        self.font_registry_revision
    }
}
