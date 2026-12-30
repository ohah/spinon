use super::super::actor::CallbackState;
use crate::host::HostDocumentBridge;
use spinon_graph::Snapshot;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

// 세션의 소유 스레드에서만 사용한다. 여러 청크가 참조해도 본문은 한 벌만 보관한다.
pub(crate) struct Styles {
    entry: usize,
    groups: Vec<Vec<usize>>,
    roots: Vec<String>,
    applied: Vec<bool>,
    current: String,
    started: bool,
}

impl Styles {
    pub(super) fn bind(
        graph: &Snapshot,
        entry: usize,
        initial: Option<String>,
        deferred: HashMap<String, String>,
    ) -> Result<Self, &'static str> {
        let current = initial.unwrap_or_default();
        let bytes = deferred
            .values()
            .fold(current.len(), |n, css| n.saturating_add(css.len()));
        let separators = deferred
            .len()
            .saturating_sub(usize::from(current.is_empty()));
        if deferred.len() > 32 || bytes.saturating_add(separators) > 1_048_576 {
            return Err("지연 스타일 개수 또는 크기 초과");
        }
        let mut indices = HashMap::new();
        let mut roots = Vec::new();
        for (id, css) in deferred {
            indices.insert(id, roots.len());
            roots.push(css);
        }
        let mut groups = Vec::new();
        let mut seen = HashSet::new();
        let lazy = graph.deferred_style_owners();
        for id in graph.chunk_ids() {
            let mut order = Vec::new();
            for asset in graph.chunk_resources(id).ok_or("청크 누락")? {
                if let Some(&index) = indices.get(asset) {
                    if !lazy.contains(id) || order.contains(&index) {
                        return Err("지연 스타일의 소유 청크가 잘못됐습니다");
                    }
                    seen.insert(index);
                    order.push(index);
                }
            }
            groups.push(order);
        }
        if seen.len() != roots.len() {
            return Err("소유 청크가 없는 지연 스타일입니다");
        }
        Ok(Self {
            entry,
            groups,
            applied: vec![false; roots.len()],
            roots,
            current,
            started: false,
        })
    }

    fn apply(&mut self, document: &mut HostDocumentBridge, index: usize) -> Result<(), String> {
        let group = self.groups.get(index).ok_or("스타일 청크 번호 오류")?;
        if !self.started && self.entry != index {
            return Err("진입점보다 먼저 지연 스타일을 요청했습니다".into());
        }
        // 직접 선택한 기능의 첫 스타일도 공통 본문과 한 번에 적용한다.
        if self.started && group.iter().all(|&id| self.applied[id]) {
            return Ok(());
        }
        let mut next = self.current.clone();
        for &id in group {
            if !self.applied[id] {
                if !next.is_empty() {
                    next.push('\n');
                }
                next.push_str(&self.roots[id]);
            }
        }
        if !next.is_empty() {
            document.replace_app_style(&next)?;
        }
        self.started = true;
        for &id in group {
            self.applied[id] = true;
        }
        self.current = next;
        Ok(())
    }
}

// SAFETY: V8의 모듈 평가 직전에만 호출한다. 세션 소유 스레드의 CallbackState는
// 런타임 해제까지 살아 있고 문서를 변경하는 동안 V8을 다시 호출하지 않는다.
pub(super) unsafe extern "C" fn activate(data: *mut c_void, index: usize) -> i32 {
    let Some(state) = (unsafe { data.cast::<CallbackState>().as_mut() }) else {
        return -1;
    };
    let Some(styles) = &mut state.graph_styles else {
        return -1;
    };
    if styles.apply(&mut state.document, index).is_err() {
        return -1;
    }
    // 첫 렌더는 진입 JS가 만든다. 지연 모듈만 실제 계산값을 읽을 수 있는 제출까지 기다린다.
    if index == styles.entry || styles.groups[index].is_empty() {
        return 0;
    }
    match state.document.styles_ready() {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(()) => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::root_html::ParsedRootHtml;

    fn document() -> HostDocumentBridge {
        let shell = "<!doctype html><html><head><style></style></head><body></body></html>";
        HostDocumentBridge::new_with_parsed_root_html(ParsedRootHtml::parse(shell).unwrap(), true)
            .unwrap()
    }

    fn styles() -> Styles {
        Styles {
            entry: 1,
            groups: vec![vec![0, 1], vec![], vec![1, 0], vec![0, 2]],
            roots: vec!["a{}".into(), "b{}".into(), "c{}".into()],
            applied: vec![false; 3],
            current: "p{}".into(),
            started: false,
        }
    }

    #[test]
    fn selected_feature_applies_its_group_on_the_first_commit() {
        let mut state = styles();
        state.entry = 2;
        let mut doc = document();
        let before = doc.document_revision();
        assert!(state.apply(&mut doc, 1).is_err());
        state.apply(&mut doc, 2).unwrap();
        assert_eq!(state.current, "p{}\nb{}\na{}");
        assert_eq!(doc.document_revision(), before + 1);
        state.apply(&mut doc, 2).unwrap();
        state.apply(&mut doc, 0).unwrap();
        assert_eq!(doc.document_revision(), before + 1);
        let mut failed = styles();
        failed.entry = 0;
        failed.roots[1] = "</style>".into();
        assert!(failed.apply(&mut doc, 0).is_err());
        assert!(!failed.started);
        assert_eq!(failed.current, "p{}");
        assert_eq!(failed.applied, [false; 3]);
        assert_eq!(doc.document_revision(), before + 1);
    }

    #[test]
    fn one_commit_per_group_preserves_shared_order() {
        let mut state = styles();
        let mut doc = document();
        let before = doc.document_revision();
        assert!(state.apply(&mut doc, 2).is_err());
        assert!(state.apply(&mut doc, 4).is_err());
        assert_eq!(before, doc.document_revision());
        state.apply(&mut doc, 1).unwrap();
        let initial = doc.document_revision();
        state.apply(&mut doc, 2).unwrap();
        assert_eq!(doc.document_revision(), initial + 1);
        assert_eq!(state.current, "p{}\nb{}\na{}");
        state.apply(&mut doc, 2).unwrap();
        state.apply(&mut doc, 0).unwrap();
        assert_eq!(doc.document_revision(), initial + 1);
        state.apply(&mut doc, 3).unwrap();
        let snapshot = doc.snapshot();
        assert_eq!(
            snapshot
                .text_content(snapshot.root_children().next().unwrap())
                .unwrap()
                .to_string_lossy(),
            "p{}\nb{}\na{}\nc{}"
        );
        assert_eq!(doc.document_revision(), initial + 2);
    }

    #[test]
    fn group_failure_keeps_the_previous_text_and_all_pending_files() {
        let mut state = styles();
        let mut doc = document();
        state.apply(&mut doc, 1).unwrap();
        let before = doc.document_revision();
        state.roots[1] = "</STYLE>".into();
        assert!(state.apply(&mut doc, 0).is_err());
        assert_eq!(doc.document_revision(), before);
        assert_eq!(state.applied, [false; 3]);
        assert_eq!(state.current, "p{}");
        state.roots[1] = "b{}".into();
        state.apply(&mut doc, 0).unwrap();
        assert_eq!(state.current, "p{}\na{}\nb{}");
        assert_eq!(state.applied, [true, true, false]);
    }
}
