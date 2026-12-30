use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use style::{
    context::QuirksMode,
    device::{Device, servo::FontMetricsProvider},
    font_metrics::FontMetrics,
    media_queries::MediaType,
    properties::{ComputedValues, style_structs::Font},
    queries::values::PrefersColorScheme,
    servo::media_features::PointerCapabilities,
    thread_state::{self, ThreadState},
    values::computed::{CSSPixelLength, Length, font::QueryFontMetricsFlags},
};

use super::{CssColorScheme, CssPrimaryPointer, CssViewport};

static STYLO_PREFERENCE_LOCK: RwLock<()> = RwLock::new(());

pub(crate) enum StyloPreferenceGuard {
    Standard {
        _guard: RwLockReadGuard<'static, ()>,
    },
    OrthogonalWritingMode {
        _guard: OrthogonalWritingModePreferenceGuard,
    },
    Unimplemented {
        _guard: UnimplementedPreferenceGuard,
    },
}

/// Stylo가 Servo 빌드에서 막아 둔 속성을 읽게 합니다. 지원하지 않는 속성은 읽은 뒤에 거부해야 합니다.
/// `outline-offset`은 Stylo가 기기의 픽셀에 맞추지 않은 값으로 읽습니다.
pub(crate) struct UnimplementedPreferenceGuard {
    previous_nth_child_of: bool,
    _guard: RwLockWriteGuard<'static, ()>,
}

impl UnimplementedPreferenceGuard {
    fn enter(root_html: bool) -> Self {
        let guard = STYLO_PREFERENCE_LOCK
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        stylo_static_prefs::set_pref!("layout.unimplemented", true);
        stylo_static_prefs::set_pref!("layout.container-queries.enabled", root_html);
        stylo_static_prefs::set_pref!("layout.css.outline-offset.snapping", 0);
        // 기본 HTML 문서에서만 조건에 맞는 형제의 순번을 스타일시트로 읽는다.
        let previous_nth_child_of = stylo_static_prefs::pref!("layout.css.nth-child-of.enabled");
        stylo_static_prefs::set_pref!("layout.css.nth-child-of.enabled", root_html);
        Self {
            _guard: guard,
            previous_nth_child_of,
        }
    }
}

impl Drop for UnimplementedPreferenceGuard {
    fn drop(&mut self) {
        stylo_static_prefs::set_pref!(
            "layout.css.nth-child-of.enabled",
            self.previous_nth_child_of
        );
        stylo_static_prefs::set_pref!("layout.container-queries.enabled", false);
        stylo_static_prefs::set_pref!("layout.unimplemented", false);
        stylo_static_prefs::set_pref!("layout.css.outline-offset.snapping", 1);
    }
}

pub(crate) struct OrthogonalWritingModePreferenceGuard {
    _guard: RwLockWriteGuard<'static, ()>,
    previous_enabled: bool,
}

impl OrthogonalWritingModePreferenceGuard {
    fn enter() -> Self {
        let guard = STYLO_PREFERENCE_LOCK
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let previous_enabled = stylo_static_prefs::pref!("layout.writing-mode.enabled");
        stylo_static_prefs::set_pref!("layout.writing-mode.enabled", true);
        Self {
            _guard: guard,
            previous_enabled,
        }
    }
}

impl Drop for OrthogonalWritingModePreferenceGuard {
    fn drop(&mut self) {
        stylo_static_prefs::set_pref!("layout.writing-mode.enabled", self.previous_enabled);
    }
}

pub(super) fn acquire_stylo_preferences(
    profile: super::ComputedStyleProfile,
) -> StyloPreferenceGuard {
    match profile {
        super::ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
        | super::ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
            StyloPreferenceGuard::Unimplemented {
                _guard: UnimplementedPreferenceGuard::enter(
                    profile == super::ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
                ),
            }
        }
        super::ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => {
            StyloPreferenceGuard::OrthogonalWritingMode {
                _guard: OrthogonalWritingModePreferenceGuard::enter(),
            }
        }
        _ => acquire_standard_stylo_preferences(),
    }
}

// CSSOM으로 시트를 다시 쓸 때 현재 화면에서 쓰지 않는 그룹도 잃지 않아야 한다.
// 렌더링 쪽 프로필과 같은 잠금을 잡고 읽기·삽입이 끝나면 이전 설정을 복원한다.
struct CssomPreferences {
    container: bool,
    scope: bool,
    starting: bool,
    filtered: bool,
    _guard: RwLockWriteGuard<'static, ()>,
}

pub(crate) fn acquire_cssom_preferences() -> impl Drop {
    let guard = STYLO_PREFERENCE_LOCK
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let saved = CssomPreferences {
        container: stylo_static_prefs::pref!("layout.container-queries.enabled"),
        scope: stylo_static_prefs::pref!("layout.css.at-scope.enabled"),
        starting: stylo_static_prefs::pref!("layout.css.starting-style-at-rules.enabled"),
        filtered: stylo_static_prefs::pref!("layout.css.nth-child-of.enabled"),
        _guard: guard,
    };
    stylo_static_prefs::set_pref!("layout.container-queries.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.at-scope.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.starting-style-at-rules.enabled", true);
    stylo_static_prefs::set_pref!("layout.css.nth-child-of.enabled", true);
    saved
}

impl Drop for CssomPreferences {
    fn drop(&mut self) {
        stylo_static_prefs::set_pref!("layout.container-queries.enabled", self.container);
        stylo_static_prefs::set_pref!("layout.css.at-scope.enabled", self.scope);
        stylo_static_prefs::set_pref!("layout.css.starting-style-at-rules.enabled", self.starting);
        stylo_static_prefs::set_pref!("layout.css.nth-child-of.enabled", self.filtered);
    }
}

pub(crate) fn acquire_standard_stylo_preferences() -> StyloPreferenceGuard {
    StyloPreferenceGuard::Standard {
        _guard: STYLO_PREFERENCE_LOCK
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    }
}

pub(crate) fn enable_unimplemented_preferences() -> UnimplementedPreferenceGuard {
    UnimplementedPreferenceGuard::enter(false)
}

pub(crate) fn enable_root_html_preferences() -> UnimplementedPreferenceGuard {
    UnimplementedPreferenceGuard::enter(true)
}

pub(super) fn enable_orthogonal_writing_mode_preferences() -> OrthogonalWritingModePreferenceGuard {
    OrthogonalWritingModePreferenceGuard::enter()
}

/// Stylo preference는 프로세스 전역이므로 파서·cascade 진입마다 사용값을 다시 고정합니다.
pub(crate) fn initialize_stylo_preferences() {
    stylo_static_prefs::set_pref!("layout.grid.enabled", true);
    // 원문의 `background-clip:text`를 이 값으로 바꿔 읽는다.
    stylo_static_prefs::set_pref!("layout.css.background-clip.border-area.enabled", true);
}

pub(crate) fn media_applies(list: &style::media_queries::MediaList, viewport: CssViewport) -> bool {
    let _layout = LayoutThreadState::enter();
    let mode = QuirksMode::NoQuirks;
    let device = make_device(mode, viewport);
    list.evaluate(
        &device,
        mode,
        &mut style::stylesheets::CustomMediaEvaluator::none(),
    )
}

pub(super) fn make_device(quirks_mode: QuirksMode, viewport: CssViewport) -> Device {
    let font_metrics = FixedFontMetricsProvider;
    let viewport_size = euclid::Size2D::new(viewport.width_css_px, viewport.height_css_px);
    let device_size = euclid::Size2D::new(
        viewport.width_css_px * viewport.device_scale_factor,
        viewport.height_css_px * viewport.device_scale_factor,
    );
    let media_environment = viewport.media_environment;
    let color_scheme = match media_environment.color_scheme {
        CssColorScheme::Light => PrefersColorScheme::Light,
        CssColorScheme::Dark => PrefersColorScheme::Dark,
    };
    let primary_pointer = match media_environment.primary_pointer {
        CssPrimaryPointer::None => PointerCapabilities::empty(),
        CssPrimaryPointer::Coarse => PointerCapabilities::COARSE,
        CssPrimaryPointer::Fine => PointerCapabilities::FINE,
    } | if media_environment.primary_hover {
        PointerCapabilities::HOVER
    } else {
        PointerCapabilities::empty()
    };
    let all_pointers = {
        let capabilities = media_environment.all_pointers;
        (if capabilities.coarse {
            PointerCapabilities::COARSE
        } else {
            PointerCapabilities::empty()
        }) | (if capabilities.fine {
            PointerCapabilities::FINE
        } else {
            PointerCapabilities::empty()
        }) | (if capabilities.hover {
            PointerCapabilities::HOVER
        } else {
            PointerCapabilities::empty()
        })
    };
    Device::new(
        MediaType::screen(),
        quirks_mode,
        viewport_size,
        device_size,
        euclid::Scale::new(viewport.device_scale_factor),
        Box::new(font_metrics),
        ComputedValues::initial_values_with_font_override(
            media_environment
                .standard_font
                .as_ref()
                .map_or_else(Font::initial_values, crate::CssStandardFont::initial_font),
        ),
        color_scheme,
        primary_pointer,
        all_pointers,
    )
}

#[derive(Debug)]
struct FixedFontMetricsProvider;

impl FontMetricsProvider for FixedFontMetricsProvider {
    fn query_font_metrics(
        &self,
        _vertical: bool,
        _font: &Font,
        _base_size: CSSPixelLength,
        _flags: QueryFontMetricsFlags,
    ) -> FontMetrics {
        FontMetrics::default()
    }

    fn base_size_for_generic(
        &self,
        generic: style::values::computed::font::GenericFontFamily,
    ) -> Length {
        use style::values::computed::font::GenericFontFamily;

        // Chrome은 글꼴이 `monospace` 하나뿐이면 크기의 기본값을 13px로 잡는다.
        match generic {
            GenericFontFamily::Monospace => Length::new(13.0),
            _ => Length::new(16.0),
        }
    }
}

pub(super) struct LayoutThreadState {
    entered: bool,
}

impl LayoutThreadState {
    pub(super) fn enter() -> Self {
        let entered = !thread_state::get().contains(ThreadState::LAYOUT);
        if entered {
            thread_state::enter(ThreadState::LAYOUT);
        }
        Self { entered }
    }
}

impl Drop for LayoutThreadState {
    fn drop(&mut self) {
        if self.entered {
            thread_state::exit(ThreadState::LAYOUT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_positions_are_scoped_to_root_html() {
        let enabled = || stylo_static_prefs::pref!("layout.css.nth-child-of.enabled");
        for root_html in [false, true, false, true] {
            {
                let _preferences = UnimplementedPreferenceGuard::enter(root_html);
                assert_eq!(enabled(), root_html);
                assert!(!stylo_static_prefs::pref!(
                    "layout.css.has-selector.enabled"
                ));
            }
            let _preferences = acquire_standard_stylo_preferences();
            assert!(!enabled());
        }
    }

    #[test]
    fn orthogonal_writing_mode_guard_restores_its_pref_without_enabling_unimplemented() {
        {
            let _preferences = OrthogonalWritingModePreferenceGuard::enter();
            assert!(stylo_static_prefs::pref!("layout.writing-mode.enabled"));
            assert!(!stylo_static_prefs::pref!("layout.unimplemented"));
        }

        let _preferences = acquire_standard_stylo_preferences();
        assert!(!stylo_static_prefs::pref!("layout.writing-mode.enabled"));
        assert!(!stylo_static_prefs::pref!("layout.unimplemented"));
    }
}
