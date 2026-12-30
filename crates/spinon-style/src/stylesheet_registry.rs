use std::{
    collections::HashSet,
    error::Error,
    fmt,
    sync::{Mutex, PoisonError},
};
mod css_profile;
mod cssom;
pub use cssom::{
    CssomContext, CssomGroup, CssomInsertError, CssomRow, CssomRule, cssom_media_matches,
    cssom_media_queries, cssom_rule_for_insert, cssom_rule_parts, cssom_rule_tree, cssom_rules,
    cssom_selector, cssom_selector_in, cssom_tree_for_insert,
};
mod font_defaults;
mod raw_style;
mod root_html_diagnostics;
pub(crate) use css_profile::{
    declaration_contains_css_system_color, is_border_image_initial,
    supports_runtime_visibility_collapse_value, supports_runtime_visibility_value,
    supports_runtime_visibility_variable_value,
};
pub(crate) use root_html_diagnostics::{ignored_author_diagnostic, ignored_inline_diagnostic};

use cssparser::SourceLocation;
use style::{
    context::QuirksMode,
    error_reporting::{ContextualParseError, ParseErrorReporter},
    media_queries::MediaList,
    properties::{PropertyDeclarationBlock, parse_style_attribute},
    servo_arc::Arc,
    shared_lock::{Locked, SharedRwLock},
    stylesheets::{
        AllowImportRules, CssRuleType, DocumentStyleSheet, Origin, Stylesheet, UrlExtraData,
    },
};
use url::Url;

use crate::stylo_dom::{acquire_standard_stylo_preferences, initialize_stylo_preferences};

/// Stylo에 전달하는 지원 CSS 출처입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssOrigin {
    /// 런타임에 내장하는 기본 요소 규칙입니다.
    UserAgent,
    /// 앱 빌드에서 전달하는 작성자 규칙입니다.
    Author,
}

impl CssOrigin {
    fn as_stylo_origin(self) -> Origin {
        match self {
            Self::UserAgent => Origin::UserAgent,
            Self::Author => Origin::Author,
        }
    }
}

/// 스타일 엔진이 모르는 속성의 진단이 끝나는 글입니다.
const UNKNOWN: &str = "', UnknownProperty";
/// 엔진은 모르지만 화면이 같은 속성의 진단이 끝나는 글입니다. 기본 HTML에서는 넘어갑니다.
pub(super) const UNUSED: &str = "', NoVisibleEffect";

/// Stylo parser가 반환한 CSS 진단입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CssParseDiagnostic {
    /// 원본 CSS에서 0부터 시작하는 줄 번호입니다.
    pub line: u32,
    /// 원본 CSS에서 1부터 시작하는 UTF-16 코드 단위 열 번호입니다.
    pub column: u32,
    /// Stylo가 제공한 오류 설명입니다.
    pub message: String,
}

#[derive(Default)]
struct ParseDiagnostics(Mutex<Vec<CssParseDiagnostic>>);

impl ParseErrorReporter for ParseDiagnostics {
    fn report_error(
        &self,
        _url: &UrlExtraData,
        location: SourceLocation,
        error: ContextualParseError,
    ) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(CssParseDiagnostic {
                line: location.line,
                column: location.column,
                message: error.to_string(),
            });
    }
}

impl ParseDiagnostics {
    fn take(&self) -> Vec<CssParseDiagnostic> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .drain(..)
            .collect()
    }
}

/// Stylo parser에 등록할 CSS stylesheet 입력입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StylesheetSource {
    /// 문서 안에서 고유한 안정 ID입니다.
    pub id: String,
    /// `url()` 상대 참조 해석에 사용할 절대 stylesheet URL입니다.
    pub base_url: String,
    /// CSS 출처입니다.
    pub origin: CssOrigin,
    /// 파싱할 UTF-8 CSS 원문입니다.
    pub css: String,
}

/// 파싱된 Stylo stylesheet와 원본 입력의 대응 정보입니다.
pub struct RegisteredStylesheet {
    id: String,
    base_url: String,
    origin: CssOrigin,
    source_order: usize,
    source: String,
    /// Stylo가 알려 준 자리를 `source`의 자리로 바꾸는 표
    places: crate::webkit_box_css::Places,
    sheet: DocumentStyleSheet,
    diagnostics: Vec<CssParseDiagnostic>,
}

impl RegisteredStylesheet {
    /// 문서별 stylesheet ID입니다.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// 상대 자원 URL 기준이 되는 stylesheet URL입니다.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// stylesheet의 CSS 출처입니다.
    pub const fn origin(&self) -> CssOrigin {
        self.origin
    }

    /// 모든 출처를 합친 등록 순서입니다.
    pub const fn source_order(&self) -> usize {
        self.source_order
    }

    /// 진단에 대응하는 UTF-8 원본 CSS입니다.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Stylo가 파싱한 stylesheet입니다.
    pub fn stylo_sheet(&self) -> &DocumentStyleSheet {
        &self.sheet
    }

    /// 파싱 중 발생한 오류를 반환합니다.
    pub fn diagnostics(&self) -> &[CssParseDiagnostic] {
        &self.diagnostics
    }
}

/// 기본 HTML의 조건 규칙에 답할 때 보는 것입니다.
pub(crate) struct RootHtmlConditions {
    pub(crate) media: crate::CssMediaEnvironment,
    pub(crate) drawn: crate::stylo_dom::DrawnDeclarations,
}

impl RootHtmlConditions {
    fn for_engine(&self, css: String, base_url: &Url) -> (String, Vec<CssParseDiagnostic>) {
        let (css, undecided) = crate::media_css::for_engine(css, self.media);
        let is_drawn = |declaration: &str| {
            let css = crate::webkit_box_css::for_engine(declaration.to_owned(), false).css;
            let block = parse_style_attribute(
                &css,
                &UrlExtraData::from(base_url.clone()),
                None,
                QuirksMode::NoQuirks,
                CssRuleType::Style,
            );
            self.drawn.contains(&block)
        };
        (crate::supports_css::for_engine(css, &is_drawn), undecided)
    }
}

/// 한 문서에 속한 불변 stylesheet 목록입니다.
///
/// 이 초기 계층은 Stylo stylesheet 파싱과 출처·등록 순서 보존을 소유합니다.
/// cascade 계산, stylesheet 교체·제거, CSSOM, `@import` 자원 해석은 포함하지 않습니다.
pub struct StylesheetRegistry {
    shared_lock: SharedRwLock,
    ids: HashSet<String>,
    stylesheets: Vec<RegisteredStylesheet>,
    /// 기본 HTML에서 미디어 기능과 `@supports`에 답할 때 보는 것
    root_html: Option<RootHtmlConditions>,
}

impl StylesheetRegistry {
    /// 빈 stylesheet 목록을 만듭니다.
    pub fn new() -> Self {
        Self::with_shared_lock(SharedRwLock::new())
    }

    pub(crate) fn with_shared_lock(shared_lock: SharedRwLock) -> Self {
        Self {
            shared_lock,
            ids: HashSet::new(),
            stylesheets: Vec::new(),
            root_html: None,
        }
    }

    /// 기본 HTML의 스타일시트를 읽습니다. 스타일 엔진이 모르는 미디어 기능과 조건에 Chrome처럼 답합니다.
    pub(crate) fn for_root_html(mut self, conditions: RootHtmlConditions) -> Self {
        self.root_html = Some(conditions);
        self
    }

    /// stylesheet를 Stylo에 파싱하고 등록 순서 끝에 추가합니다.
    ///
    /// 문법 오류는 CSS 오류 복구 규칙에 따라 Stylo가 처리하고 진단을 보존합니다.
    /// `@import`는 외부 로더 없이 파싱하지 않으며 Stylo 진단으로 기록됩니다.
    pub fn append(
        &mut self,
        source: StylesheetSource,
    ) -> Result<&RegisteredStylesheet, StylesheetRegistryError> {
        let _preferences = acquire_standard_stylo_preferences();
        self.append_with_stylo_preferences_held(source)
    }

    /// 이미 process-wide Stylo preference guard를 소유한 cascade 내부에서 호출합니다.
    pub(crate) fn append_with_stylo_preferences_held(
        &mut self,
        source: StylesheetSource,
    ) -> Result<&RegisteredStylesheet, StylesheetRegistryError> {
        initialize_stylo_preferences();
        if source.id.trim().is_empty() {
            return Err(StylesheetRegistryError::EmptyId);
        }
        if self.ids.contains(&source.id) {
            return Err(StylesheetRegistryError::DuplicateId(source.id));
        }
        let base_url = Url::parse(&source.base_url).map_err(|error| {
            StylesheetRegistryError::InvalidBaseUrl {
                reason: error.to_string(),
            }
        })?;
        let normalized_base_url = base_url.as_str().to_owned();

        let diagnostics = ParseDiagnostics::default();
        let parser_css = crate::c10_flex_baseline_css::invalidate_chrome_unsupported_last_baseline(
            &source.css,
            true,
        );
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let parser_css =
            crate::c11_4_word_break_css::normalize_css_word_break_break_word(&parser_css, true);
        #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
        let parser_css = crate::c11_4_hyphens_css::normalize_css_hyphens(&parser_css, true)
            .unwrap_or_else(|_| source.css.clone());
        let parser_css = crate::control_parts_css::for_engine(parser_css);
        let (parser_css, undecided) = match &self.root_html {
            Some(conditions) => conditions.for_engine(parser_css, &base_url),
            None => (parser_css, Vec::new()),
        };
        let engine_css = crate::webkit_box_css::for_engine(parser_css, true);
        let stylesheet = Stylesheet::from_str(
            &engine_css.css,
            UrlExtraData::from(base_url),
            source.origin.as_stylo_origin(),
            Arc::new(self.shared_lock.wrap(MediaList::empty())),
            self.shared_lock.clone(),
            None,
            Some(&diagnostics),
            QuirksMode::NoQuirks,
            AllowImportRules::No,
        );
        let registered = RegisteredStylesheet {
            id: source.id.clone(),
            base_url: normalized_base_url,
            origin: source.origin,
            source_order: self.stylesheets.len(),
            diagnostics: source_diagnostics(
                [diagnostics.take(), undecided].concat(),
                &engine_css.places,
                &source.css,
                true,
            ),
            source: source.css,
            places: engine_css.places,
            sheet: DocumentStyleSheet(Arc::new(stylesheet)),
        };

        self.ids.insert(registered.id.clone());
        self.stylesheets.push(registered);
        Ok(self
            .stylesheets
            .last()
            .expect("방금 추가한 stylesheet가 있어야 합니다"))
    }

    /// 모든 출처를 합친 등록 순서로 stylesheet를 읽습니다.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &RegisteredStylesheet> {
        self.stylesheets.iter()
    }

    /// 등록된 stylesheet 수를 반환합니다.
    pub fn len(&self) -> usize {
        self.stylesheets.len()
    }

    /// 등록된 stylesheet가 없는지 반환합니다.
    pub fn is_empty(&self) -> bool {
        self.stylesheets.is_empty()
    }

    pub(crate) fn first_unsupported_author_feature(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_author_feature(self, allowed_properties)
    }

    pub(crate) fn first_unsupported_author_feature_with_visibility_collapse(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_author_feature_with_visibility_collapse(
            self,
            allowed_properties,
        )
    }

    pub(crate) fn first_unsupported_runtime_block_image_value(&self) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_block_image_value(self)
    }

    pub(crate) fn first_unsupported_author_feature_with_layers(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_author_feature_with_layers(self, allowed_properties)
    }

    pub(crate) fn first_unsupported_author_feature_with_media(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_author_feature_with_media(self, allowed_properties)
    }

    pub(crate) fn first_unsupported_runtime_author_feature_with_media(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_author_feature_with_media(self, allowed_properties)
    }

    pub(crate) fn first_unsupported_runtime_root_html_text_paint_author_feature_with_media(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_root_html_text_paint_author_feature_with_media(
            self,
            allowed_properties,
        )
    }

    pub(crate) fn first_unsupported_runtime_root_html_system_color(
        &self,
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_root_html_system_color(self)
    }

    pub(crate) fn first_unsupported_runtime_author_feature(
        &self,
        allowed_properties: &[&str],
        allow_layers: bool,
        allow_custom_properties: bool,
        allow_background_color: bool,
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_author_feature(
            self,
            allowed_properties,
            allow_layers,
            allow_custom_properties,
            allow_background_color,
        )
    }

    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    pub(crate) fn first_unsupported_runtime_hyphens_author_feature(
        &self,
        allowed_properties: &[&str],
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_hyphens_author_feature(self, allowed_properties)
    }

    pub(crate) fn first_unsupported_runtime_registered_properties_author_feature(
        &self,
        allowed_properties: &[&str],
        allow_background_color: bool,
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_registered_properties_author_feature(
            self,
            allowed_properties,
            allow_background_color,
        )
    }

    pub(crate) fn first_unsupported_runtime_layered_registered_properties_author_feature(
        &self,
        allowed_properties: &[&str],
        allow_background_color: bool,
        allow_visibility_variables: bool,
    ) -> Option<(String, String)> {
        css_profile::first_unsupported_runtime_layered_registered_properties_author_feature(
            self,
            allowed_properties,
            allow_background_color,
            allow_visibility_variables,
        )
    }

    pub(crate) fn first_runtime_author_diagnostic(&self) -> Option<(String, CssParseDiagnostic)> {
        self.stylesheets
            .iter()
            .filter(|stylesheet| stylesheet.origin == CssOrigin::Author)
            .find_map(|stylesheet| {
                stylesheet
                    .diagnostics
                    .first()
                    .cloned()
                    .map(|diagnostic| (stylesheet.id.clone(), diagnostic))
            })
    }

    pub(crate) fn first_runtime_root_html_text_paint_author_diagnostic(
        &self,
    ) -> Option<(String, CssParseDiagnostic)> {
        self.stylesheets
            .iter()
            .filter(|stylesheet| stylesheet.origin == CssOrigin::Author)
            .find_map(|stylesheet| {
                stylesheet
                    .diagnostics
                    .iter()
                    .find(|diagnostic| !ignored_author_diagnostic(&diagnostic.message))
                    .cloned()
                    .map(|diagnostic| (stylesheet.id.clone(), diagnostic))
            })
    }

    pub(crate) fn first_runtime_registered_property_author_diagnostic(
        &self,
    ) -> Option<(String, CssParseDiagnostic)> {
        self.stylesheets
            .iter()
            .filter(|stylesheet| stylesheet.origin == CssOrigin::Author)
            .find_map(|stylesheet| {
                stylesheet
                    .diagnostics
                    .iter()
                    .find(|diagnostic| {
                        !diagnostic
                            .message
                            .starts_with("Unsupported @property descriptor declaration:")
                    })
                    .cloned()
                    .map(|diagnostic| (stylesheet.id.clone(), diagnostic))
            })
    }

    pub(crate) fn iter_stylo_sheets(
        &self,
    ) -> impl ExactSizeIterator<Item = (CssOrigin, &DocumentStyleSheet)> {
        self.stylesheets
            .iter()
            .map(|registered| (registered.origin, &registered.sheet))
    }

    pub(crate) fn raw_style_declaration_sources(&self) -> std::collections::HashMap<usize, String> {
        raw_style::declaration_sources(&self.stylesheets)
    }
}

pub(super) fn parse_inline_style_attribute(
    source: &str,
    base_url: &Url,
    shared_lock: &SharedRwLock,
    quirks_mode: QuirksMode,
) -> (
    Arc<Locked<PropertyDeclarationBlock>>,
    Vec<CssParseDiagnostic>,
) {
    initialize_stylo_preferences();
    let diagnostics = ParseDiagnostics::default();
    let parser_source =
        crate::c10_flex_baseline_css::invalidate_chrome_unsupported_last_baseline(source, false);
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let parser_source =
        crate::c11_4_word_break_css::normalize_css_word_break_break_word(&parser_source, false);
    #[cfg(feature = "c11-4-grid-track-sizing-fixture-test")]
    let parser_source = crate::c11_4_hyphens_css::normalize_css_hyphens(&parser_source, false)
        .unwrap_or_else(|_| source.to_owned());
    let engine_css = crate::webkit_box_css::for_engine(parser_source, false);
    let declarations = parse_style_attribute(
        &engine_css.css,
        &UrlExtraData::from(base_url.clone()),
        Some(&diagnostics),
        quirks_mode,
        CssRuleType::Style,
    );
    let diagnostics = source_diagnostics(diagnostics.take(), &engine_css.places, source, false);
    (Arc::new(shared_lock.wrap(declarations)), diagnostics)
}

/// 진단의 자리를 원문에 맞추고, Stylo가 알리지 않은 선언을 더해 원문의 차례로 놓습니다.
fn source_diagnostics(
    mut diagnostics: Vec<CssParseDiagnostic>,
    places: &crate::webkit_box_css::Places,
    source: &str,
    is_stylesheet: bool,
) -> Vec<CssParseDiagnostic> {
    for diagnostic in &mut diagnostics {
        let place = places.original(SourceLocation {
            line: diagnostic.line,
            column: diagnostic.column,
        });
        diagnostic.column = place.column;
    }
    if is_stylesheet {
        let hidden = crate::prefixed_css::hidden_scrollbar_rules(source);
        diagnostics.retain(|diagnostic| {
            let place = (diagnostic.line, diagnostic.column);
            !(diagnostic.message.starts_with("Invalid rule: '") && hidden.contains(&place))
        });
    }
    let unused = crate::unread_css::unused_declarations(source, is_stylesheet);
    for diagnostic in &mut diagnostics {
        let place = (diagnostic.line, diagnostic.column);
        if let Some(message) = diagnostic.message.strip_suffix(UNKNOWN)
            && unused.contains(&place)
        {
            diagnostic.message = format!("{message}{UNUSED}");
        }
    }
    diagnostics.extend(crate::prefixed_css::undrawn_declarations(
        source,
        is_stylesheet,
    ));
    diagnostics.sort_by_key(|diagnostic| (diagnostic.line, diagnostic.column));
    diagnostics
}

impl Default for StylesheetRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// stylesheet 등록을 거부한 이유입니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StylesheetRegistryError {
    /// ID가 비어 있거나 공백뿐입니다.
    EmptyId,
    /// 같은 ID가 이미 등록되어 있습니다.
    DuplicateId(String),
    /// URL 기준이 절대 URL이 아니거나 파싱할 수 없습니다.
    InvalidBaseUrl { reason: String },
}

impl fmt::Display for StylesheetRegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => formatter.write_str("stylesheet ID는 비어 있을 수 없습니다"),
            Self::DuplicateId(id) => write!(formatter, "stylesheet ID가 중복됩니다: {id}"),
            Self::InvalidBaseUrl { reason } => {
                write!(
                    formatter,
                    "stylesheet 기준 URL을 파싱할 수 없습니다: {reason}"
                )
            }
        }
    }
}

impl Error for StylesheetRegistryError {}

#[cfg(test)]
mod tests {
    use style::stylesheets::StylesheetInDocument;

    use super::*;

    fn source(id: &str, origin: CssOrigin, css: &str) -> StylesheetSource {
        StylesheetSource {
            id: id.to_owned(),
            base_url: format!("https://spinon.invalid/styles/{id}.css"),
            origin,
            css: css.to_owned(),
        }
    }

    #[test]
    fn append_preserves_source_order_and_stylo_origin() {
        let mut registry = StylesheetRegistry::new();
        let mut first = source(
            "author-before-ua",
            CssOrigin::Author,
            ".before { color: red; }",
        );
        first.base_url = "HTTPS://SPINON.INVALID:443/styles/../author.css".to_owned();
        registry.append(first).unwrap();
        registry
            .append(source(
                "ua",
                CssOrigin::UserAgent,
                "@namespace \"http://www.w3.org/1999/xhtml\"; div { display: block; }",
            ))
            .unwrap();
        registry
            .append(source(
                "author-after-ua",
                CssOrigin::Author,
                ".after { color: blue; }",
            ))
            .unwrap();

        let sheets = registry.iter().collect::<Vec<_>>();
        assert_eq!(sheets.len(), 3);
        assert_eq!(sheets[0].id(), "author-before-ua");
        assert_eq!(sheets[0].base_url(), "https://spinon.invalid/author.css");
        assert_eq!(sheets[0].origin(), CssOrigin::Author);
        assert_eq!(sheets[0].source_order(), 0);
        assert_eq!(sheets[1].id(), "ua");
        assert_eq!(sheets[1].origin(), CssOrigin::UserAgent);
        assert_eq!(sheets[1].source_order(), 1);
        assert_eq!(sheets[2].id(), "author-after-ua");
        assert_eq!(sheets[2].origin(), CssOrigin::Author);
        assert_eq!(sheets[2].source_order(), 2);

        let guard = sheets[0].stylo_sheet().0.shared_lock.read();
        assert_eq!(
            sheets[0].stylo_sheet().contents(&guard).origin,
            Origin::Author
        );
        assert_eq!(
            sheets[1].stylo_sheet().contents(&guard).origin,
            Origin::UserAgent
        );
        assert_eq!(
            sheets[2].stylo_sheet().contents(&guard).origin,
            Origin::Author
        );
    }

    #[test]
    fn invalid_or_duplicate_registration_does_not_mutate_registry() {
        let mut registry = StylesheetRegistry::new();
        registry
            .append(source("app", CssOrigin::Author, ".x { color: red; }"))
            .unwrap();

        assert!(matches!(
            registry.append(source(
                "app",
                CssOrigin::UserAgent,
                "div { display: none; }"
            )),
            Err(StylesheetRegistryError::DuplicateId(id)) if id == "app"
        ));
        assert!(matches!(
            registry.append(StylesheetSource {
                id: " \n\t".to_owned(),
                base_url: "https://spinon.invalid/blank.css".to_owned(),
                origin: CssOrigin::Author,
                css: ".x { color: green; }".to_owned(),
            }),
            Err(StylesheetRegistryError::EmptyId)
        ));
        assert!(matches!(
            registry.append(StylesheetSource {
                id: "bad-url".to_owned(),
                base_url: "relative.css".to_owned(),
                origin: CssOrigin::Author,
                css: ".x { color: blue; }".to_owned(),
            }),
            Err(StylesheetRegistryError::InvalidBaseUrl { .. })
        ));
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.iter().next().unwrap().id(), "app");
    }

    #[test]
    fn parser_errors_keep_source_location_and_valid_sheets_are_registered() {
        let mut registry = StylesheetRegistry::new();
        let sheet = registry
            .append(source(
                "invalid-value",
                CssOrigin::Author,
                ".title { color: red;\n width: ???; }",
            ))
            .unwrap();

        assert!(!sheet.diagnostics().is_empty());
        assert!(
            sheet
                .diagnostics()
                .iter()
                .any(|diagnostic| { diagnostic.line == 1 && diagnostic.column == 2 })
        );
        assert_eq!(sheet.source(), ".title { color: red;\n width: ???; }");
        let guard = sheet.stylo_sheet().0.shared_lock.read();
        assert_eq!(
            sheet
                .stylo_sheet()
                .contents(&guard)
                .rules
                .read_with(&guard)
                .0
                .len(),
            1
        );
    }

    #[test]
    fn import_without_a_loader_is_diagnosed_instead_of_requested() {
        let mut registry = StylesheetRegistry::new();
        let sheet = registry
            .append(source(
                "external-import",
                CssOrigin::Author,
                "@import url(\"https://spinon.invalid/remote.css\"); .title { color: red; }",
            ))
            .unwrap();

        assert!(!sheet.diagnostics().is_empty());
        let guard = sheet.stylo_sheet().0.shared_lock.read();
        assert_eq!(
            sheet
                .stylo_sheet()
                .contents(&guard)
                .rules
                .read_with(&guard)
                .0
                .len(),
            1
        );
        drop(guard);
        assert_eq!(registry.len(), 1);
    }
}
