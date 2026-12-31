//! 문서 조회는 현재 스냅샷에서만 실행하고 스타일·레이아웃을 갱신하지 않는다.

use std::sync::Arc;

use cssparser::{CowRcStr, Parser as CssParser};
use selectors::Element;
use selectors::matching::{
    MatchingContext, MatchingForInvalidation, MatchingMode, NeedsSelectorFlags, SelectorCaches,
    matches_selector_list,
};
use selectors::parser::{ParseRelative, SelectorList};
use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostParent};
use style::{
    context::QuirksMode,
    selector_parser::{NonTSPseudoClass, PseudoElement, SelectorImpl, SelectorParser},
    stylesheets::{Namespaces, Origin, UrlExtraData},
};
use style_traits::{ParseError, StyleParseErrorKind};

use super::{StyloDocumentView, acquire_standard_stylo_preferences};

/// 자손 검색은 기준 요소를 빼고, 일치 여부와 가장 가까운 조상 검색은 본인부터 시작한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomQuery {
    First,
    All,
    Matches,
    Closest,
}

/// 파싱 오류, 모바일 조회 한도, 잘못된 연결 키는 호출자에게 구분해 전달한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomQueryError {
    Syntax,
    Limit,
    InvalidTree,
}

// Servo 빌드의 기본 설정은 :has와 :nth-child(... of ...)를 막는다.
// 조회는 HTML 스타일시트의 설정과 독립적으로 두 기능을 사용하고 프로세스 설정을 바꾸지 않는다.
struct QueryParser<'a>(SelectorParser<'a>);

impl<'i> selectors::Parser<'i> for QueryParser<'_> {
    type Impl = SelectorImpl;
    type Error = StyleParseErrorKind;

    fn parse_has(&self) -> bool {
        true
    }
    fn parse_nth_child_of(&self) -> bool {
        true
    }
    fn parse_is_and_where(&self) -> bool {
        true
    }
    fn allow_forgiving_selectors(&self) -> bool {
        true
    }

    fn parse_non_ts_pseudo_class(
        &self,
        name: CowRcStr<'i>,
    ) -> Result<NonTSPseudoClass, ParseError> {
        self.0.parse_non_ts_pseudo_class(name)
    }

    fn parse_non_ts_functional_pseudo_class(
        &self,
        name: CowRcStr<'i>,
        parser: &mut CssParser<'i>,
        after_part: bool,
    ) -> Result<NonTSPseudoClass, ParseError> {
        self.0
            .parse_non_ts_functional_pseudo_class(name, parser, after_part)
    }

    fn parse_pseudo_element(&self, name: CowRcStr<'i>) -> Result<PseudoElement, ParseError> {
        self.0.parse_pseudo_element(name)
    }
}

fn append_children(
    snapshot: &HostDocumentSnapshot,
    parent: HostNodeHandle,
    stack: &mut Vec<HostNodeHandle>,
) {
    let start = stack.len();
    if let Some(children) = snapshot.children(parent) {
        stack.extend(children);
    }
    stack[start..].reverse();
}

/// 기준 요소를 생략하면 문서에서 검색한다. 분리된 요소도 자기 트리 안의 조상과 형제를 본다.
pub fn query_dom(
    snapshot: HostDocumentSnapshot,
    scope: Option<HostNodeHandle>,
    query: DomQuery,
    selector: &str,
) -> Result<Vec<HostNodeHandle>, DomQueryError> {
    query_dom_with_editor(snapshot, scope, query, selector, None)
}

/// 편집기가 알린 값이 비었는지만 전달한다. 기존 value 속성 선택자는 문서에 확정된 값을 본다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QueryEditor {
    pub element: HostNodeHandle,
    pub value_is_empty: bool,
}

fn tree_root(snapshot: &HostDocumentSnapshot, mut node: HostNodeHandle) -> HostNodeHandle {
    while let Some(HostParent::Node(parent)) = snapshot.parent(node) {
        node = parent;
    }
    node
}

/// 유효성 조회도 CSS와 같은 조상 및 편집 중인 값을 읽는다. 지원 범위를 벗어난 조건은 None이다.
pub fn query_text_validity(
    snapshot: HostDocumentSnapshot,
    node: HostNodeHandle,
    editing: Option<QueryEditor>,
) -> Result<Option<super::TextValidity>, DomQueryError> {
    let _preferences = acquire_standard_stylo_preferences();
    let root = tree_root(&snapshot, node);
    let mut view = StyloDocumentView::for_selector_query(Arc::new(snapshot), root)
        .map_err(|_| DomQueryError::InvalidTree)?;
    view.editing = editing;
    Ok(view
        .element(node)
        .ok_or(DomQueryError::InvalidTree)?
        .text_validity())
}

/// 편집 중인 한 요소의 안내 문구와 유효성 상태를 이번 조회에만 적용한다.
pub fn query_dom_with_editor(
    snapshot: HostDocumentSnapshot,
    scope: Option<HostNodeHandle>,
    query: DomQuery,
    selector: &str,
    editing: Option<QueryEditor>,
) -> Result<Vec<HostNodeHandle>, DomQueryError> {
    if selector.encode_utf16().count() > 1024 || selector.matches('(').count() > 32 {
        return Err(DomQueryError::Limit);
    }
    let _preferences = acquire_standard_stylo_preferences();
    let url = url::Url::parse("https://spinon.invalid/document.html")
        .map_err(|_| DomQueryError::InvalidTree)?;
    let parser = QueryParser(SelectorParser {
        stylesheet_origin: Origin::Author,
        namespaces: &Namespaces::default(),
        url_data: &UrlExtraData::from(url),
        for_supports_rule: false,
    });
    let list = SelectorList::parse(&parser, &mut CssParser::new(selector), ParseRelative::No)
        .map_err(|_| DomQueryError::Syntax)?;
    let snapshot = Arc::new(snapshot);
    let roots: Vec<_> = if let Some(element) = scope {
        vec![tree_root(&snapshot, element)]
    } else if matches!(query, DomQuery::Matches | DomQuery::Closest) {
        return Err(DomQueryError::InvalidTree);
    } else {
        snapshot.root_children().collect()
    };
    let mut found = Vec::new();
    for root in roots {
        let mut view = StyloDocumentView::for_selector_query(Arc::clone(&snapshot), root)
            .map_err(|_| DomQueryError::InvalidTree)?;
        view.editing = editing;
        let anchor = scope.unwrap_or(root);
        let element = view.element(anchor).ok_or(DomQueryError::InvalidTree)?;
        let mut caches = SelectorCaches::default();
        let mut context = MatchingContext::<SelectorImpl>::new(
            MatchingMode::Normal,
            None,
            &mut caches,
            QuirksMode::NoQuirks,
            NeedsSelectorFlags::No,
            MatchingForInvalidation::No,
        );
        if scope.is_some() {
            context.scope_element = Some(element.opaque());
        }
        let descendants = matches!(query, DomQuery::First | DomQuery::All);
        let mut pending = Vec::new();
        if descendants && scope.is_some() {
            append_children(&snapshot, anchor, &mut pending);
        } else {
            pending.push(anchor);
        }
        while let Some(handle) = pending.pop() {
            let Some(candidate) = view.element(handle) else {
                continue;
            };
            if matches_selector_list(&list, &candidate, &mut context) {
                found.push(handle);
                if query != DomQuery::All {
                    return Ok(found);
                }
            }
            if descendants {
                append_children(&snapshot, handle, &mut pending);
            } else if query == DomQuery::Closest
                && let Some(HostParent::Node(parent)) = snapshot.parent(handle)
            {
                pending.push(parent);
            }
        }
    }
    Ok(found)
}
