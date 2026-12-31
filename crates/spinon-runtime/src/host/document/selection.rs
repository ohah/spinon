//! JS가 읽는 범위와 편집기에 보낼 요청을 분리한다. 관측만으로 장면 번호를 바꾸지 않는다.
use super::{DocumentBatchOperation as Op, HostDocumentBridge, is_text_input};
use spinon_core::{HostElement, HostNodeKind};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Range {
    start: u32,
    end: u32,
    direction: i32,
}

impl Range {
    fn requested(start: u32, end: u32, direction: &str) -> Self {
        Self {
            start: start.min(end),
            end,
            direction: match direction {
                "backward" => -1,
                "forward" => 1,
                _ => 0,
            },
        }
    }

    fn measured([anchor, caret]: [u32; 2]) -> Self {
        Self {
            start: anchor.min(caret),
            end: anchor.max(caret),
            direction: if anchor > caret { -1 } else { 0 },
        }
    }
}

#[derive(Debug)]
struct Edit {
    id: i32,
    value: Vec<u16>,
    range: Option<Range>,
    requested: bool,
    composing: bool,
}

#[derive(Debug, Default)]
pub(super) struct Selections {
    fields: BTreeMap<i32, Range>,
    focused: Option<i32>,
    // 새 편집값이 렌더러에서 아직 커밋되지 않았어도 입력 처리기는 해당 편집 위치를 읽는다.
    incoming: Option<Edit>,
}

impl Selections {
    pub(super) fn forget(&mut self, id: i32) {
        if self.focused == Some(id) {
            self.focused = None;
        }
        self.clear_range(id);
    }

    fn clear_range(&mut self, id: i32) {
        self.fields.remove(&id);
        if self.incoming.as_ref().is_some_and(|r| r.id == id) {
            self.incoming = None;
        }
    }

    pub(super) fn requested(&mut self, id: i32, start: u32, end: u32, direction: &str) {
        self.clear_range(id);
        self.fields
            .insert(id, Range::requested(start, end, direction));
    }

    fn current(&self, id: i32) -> Range {
        let mut range = self.stored(id);
        // 커서만 있을 때 포커스를 잃으면 요청했던 방향을 다시 읽을 수 있다.
        if self.focused == Some(id) && range.start == range.end && range.direction < 0 {
            range.direction = 1;
        }
        range
    }

    fn stored(&self, id: i32) -> Range {
        self.incoming
            .as_ref()
            .filter(|r| r.id == id)
            .and_then(|r| r.range)
            .or_else(|| self.fields.get(&id).copied())
            .unwrap_or_default()
    }
}

fn attribute<'a>(el: &'a HostElement, name: &str) -> Option<&'a [u16]> {
    el.attributes()
        .iter()
        .find(|(k, _)| k.namespace().is_none() && k.local_name() == name)
        .map(|(_, v)| v.code_units())
}

impl HostDocumentBridge {
    pub(super) fn input_element(&self, id: i32) -> Option<&HostElement> {
        match self.document.node(self.handle(id)?)?.kind() {
            HostNodeKind::Element(el)
                if el.namespace() == "http://www.w3.org/1999/xhtml"
                    && el.local_name() == "input" =>
            {
                Some(el)
            }
            _ => None,
        }
    }

    pub(super) fn selectable_input(&self, id: i32) -> Option<&HostElement> {
        let el = self.input_element(id)?;
        // 일반 DOM의 선택 지원을 네이티브 편집기 종류로 확대하지 않는다.
        let allowed = if self.document.node(self.handle(id)?)?.owner() == self.owner {
            el.supports_input_selection()
        } else {
            el.is_text_input()
        };
        allowed.then_some(el)
    }

    pub(super) fn current_value(&self, id: i32) -> Option<std::borrow::Cow<'_, [u16]>> {
        let el = self.selectable_input(id)?;
        el.current_input_value()
    }

    pub(crate) fn set_input_value(
        &mut self,
        id: i32,
        value: Vec<u16>,
        start: u32,
        end: u32,
    ) -> Result<super::SpinonDocumentReceipt, String> {
        let node = self.handle(id).ok_or("입력 노드를 찾지 못했습니다")?;
        if start > end || end as usize > value.len() || value.iter().any(|c| matches!(c, 10 | 13)) {
            return Err("한 줄 입력의 값과 선택 위치를 확인하세요".into());
        }
        let change = Op::SetInputValue { node: id, value };
        let receipt = self.commit_with_range(self.owner, &[change], Some((node, start, end)))?;
        self.selections.requested(id, start, end, "none");
        Ok(receipt)
    }

    pub(super) fn edited_value(&self, id: i32) -> Option<&[u16]> {
        Some(self.input_element(id)?.edited_input_value()?.code_units())
    }

    pub(super) fn selection_component(
        &self,
        id: i32,
        component: i32,
    ) -> Result<Option<i32>, String> {
        if self.selectable_input(id).is_none() {
            self.input_element(id)
                .ok_or("선택을 읽을 입력이 없습니다")?;
            return Ok(None);
        }
        let range = self.selections.current(id);
        match component {
            0 => Ok(Some(range.start as i32)),
            1 => Ok(Some(range.end as i32)),
            2 => Ok(Some(range.direction)),
            _ => Err("선택 조회 항목이 잘못되었습니다".into()),
        }
    }

    /// 장면, 입력 소유권과 실제 값을 확인한 편집기 관찰만 이 키를 바꾼다.
    pub(crate) fn focused_input(&self) -> Option<i32> {
        self.selections.focused
    }

    pub(crate) fn observe_selection(
        &mut self,
        key: spinon_render::RuntimeRenderKey,
        node: spinon_core::NodeId,
        value: &[u16],
        positions: [u32; 2],
        context: Option<crate::EditorSelectionContext>,
    ) -> Option<(i32, bool)> {
        let id = self.presented_input_target(key, node, true)?;
        if positions.iter().any(|&i| i as usize > value.len())
            || self.current_value(id).as_deref() != Some(value)
        {
            return None;
        }
        let mut range = Range::measured(positions);
        let previous = self.selections.current(id);
        if let Some(editor) = context {
            if editor.document_order && positions[0] > positions[1] {
                return None;
            }
            let stored = self.selections.stored(id);
            // 문서 순서만 돌려주는 편집기는 역방향을 구별하지 못한다.
            // 기준점 순서를 아는 경우에도 오름차순은 forward와 none을 구별하지 못한다.
            if range.start == stored.start
                && range.end == stored.end
                && (editor.document_order
                    || range.start == range.end
                    || (range.direction == 0 && stored.direction == 1))
            {
                range = stored;
            }
            if editor.focused {
                self.selections.focused = Some(id);
            } else if self.selections.focused == Some(id) {
                self.selections.focused = None;
            }
        }
        self.selections.fields.insert(id, range);
        Some((id, self.selections.current(id) != previous))
    }

    // 값 편집을 전파하기 직전에만 읽는다. 편집 중인 범위와 직전 커밋을 비교한다.
    pub(super) fn editor_moved(&self, id: i32) -> bool {
        self.selections
            .incoming
            .as_ref()
            .filter(|e| e.id == id)
            .and_then(|e| e.range)
            .is_some_and(|range| {
                self.selections.fields.get(&id).copied().unwrap_or_default() != range
            })
    }

    pub(crate) fn begin_editor_input(
        &mut self,
        id: i32,
        value: &[u16],
        positions: Option<[u32; 2]>,
        composing: bool,
    ) {
        self.selections.incoming = Some(Edit {
            id,
            value: value.to_vec(),
            range: positions.map(Range::measured),
            requested: false,
            composing,
        });
    }

    pub(super) fn query_editor(&self) -> Option<spinon_style::QueryEditor> {
        let edit = self.selections.incoming.as_ref()?;
        Some(spinon_style::QueryEditor {
            element: self.handle(edit.id)?,
            value_is_empty: edit.value.is_empty(),
        })
    }

    pub(super) fn input_value(
        &self,
        id: i32,
    ) -> Result<(std::borrow::Cow<'_, [u16]>, bool), String> {
        let el = self.input_element(id).ok_or("값을 읽을 입력이 없습니다")?;
        if let Some(edit) = &self.selections.incoming
            && edit.id == id
        {
            return Ok((std::borrow::Cow::Borrowed(&edit.value), edit.composing));
        }
        Ok((
            el.current_input_value().unwrap_or_else(|| {
                std::borrow::Cow::Borrowed(attribute(el, "value").unwrap_or_default())
            }),
            false,
        ))
    }

    pub(crate) fn finish_text_selection(&mut self) {
        if let Some(edit) = self.selections.incoming.take()
            && let Some(range) = edit.range
            && self.current_value(edit.id).as_deref() == Some(edit.value.as_slice())
        {
            self.selections.fields.insert(edit.id, range);
        }
    }

    // 처리기에서 선택한 위치는 아직 속성에 없는 새 문자열을 기준으로 한다.
    pub(super) fn defer_selection(
        &mut self,
        id: i32,
        start: u32,
        end: u32,
        direction: &str,
    ) -> bool {
        let Some(edit) = self.selections.incoming.as_ref().filter(|e| e.id == id) else {
            return false;
        };
        if self.current_value(id).as_deref() == Some(edit.value.as_slice()) {
            return false;
        }
        let end = end.min(edit.value.len() as u32);
        let Some(edit) = &mut self.selections.incoming else {
            return false;
        };
        edit.requested = true;
        edit.range = Some(Range::requested(start, end, direction));
        true
    }

    // 렌더러가 같은 값을 확정할 때에만 해당 묶음의 마지막 연산으로 선택을 함께 제출한다.
    pub(super) fn pending_selection(
        &self,
        owner: spinon_core::OwnerId,
        ops: &[Op],
    ) -> Option<spinon_core::DocumentOperation> {
        let edit = self.selections.incoming.as_ref()?;
        if owner != self.renderer || !edit.requested {
            return None;
        }
        let range = edit.range?;
        let mut accepted = false;
        for op in ops {
            let (name, value) = match op {
                Op::SetAttribute { node, name, value } if *node == edit.id => {
                    (name, Some(value.as_slice()))
                }
                Op::RemoveAttribute { node, name } if *node == edit.id => (name, None),
                _ => continue,
            };
            match name.as_str() {
                "type" if value != attribute(self.input_element(edit.id)?, name) => return None,
                "value" => accepted = value.unwrap_or_default() == edit.value,
                _ => {}
            }
        }
        accepted.then_some(spinon_core::DocumentOperation::SetSelectionRange {
            node: self.handle(edit.id)?,
            start: range.start,
            end: range.end,
            backward: range.direction < 0,
        })
    }

    // 동일 값 대입은 유지한다. 한 묶음에서 중간에 바뀌었다가 돌아온 경우도 포함한다.
    pub(super) fn changed_inputs(&self, ops: &[Op]) -> BTreeMap<i32, Option<usize>> {
        let mut changed = BTreeMap::new();
        for op in ops {
            let (id, name, value) = match op {
                Op::SetAttribute { node, name, value } => {
                    (*node, name.as_str(), Some(value.as_slice()))
                }
                Op::RemoveAttribute { node, name } => (*node, name.as_str(), None),
                _ => continue,
            };
            // 분리된 DOM 입력은 초기값이 짧아져도 JS에서 마지막으로 지정한 범위를 읽는다.
            if name == "value"
                && (self.edited_value(id).is_some()
                    || self.handle(id).is_some_and(|handle| {
                        !self.document.is_connected(handle)
                            && self
                                .document
                                .node(handle)
                                .is_some_and(|node| node.owner() == self.owner)
                    }))
            {
                continue;
            }
            if matches!(name, "value" | "type")
                && self.input_element(id).and_then(|el| attribute(el, name)) != value
            {
                // 일반 DOM의 문자 종류만 바꿀 때는 길이가 달라지는 주소 보정을 구분한다.
                let previous = if name == "type"
                    && self
                        .handle(id)
                        .and_then(|h| self.document.node(h))
                        .is_some_and(|n| n.owner() == self.owner)
                {
                    self.current_value(id).map(|v| v.len())
                } else {
                    None
                };
                if previous.is_none() {
                    changed.insert(id, None);
                } else {
                    changed.entry(id).or_insert(previous);
                }
            }
        }
        changed
    }

    pub(super) fn accept_input_changes(&mut self, changed: BTreeMap<i32, Option<usize>>) {
        // 비활성화되거나 분리된 편집기는 포커스 해제 응답을 보낼 수 없다.
        if let Some(id) = self.selections.focused
            && (!self
                .handle(id)
                .is_some_and(|h| self.document.is_connected(h))
                || self
                    .input_element(id)
                    .is_none_or(|el| !is_text_input(el) || attribute(el, "disabled").is_some()))
        {
            self.selections.focused = None;
        }
        for (id, previous) in changed {
            let Some(value) = self.current_value(id) else {
                self.selections.forget(id);
                continue;
            };
            if previous == Some(value.len()) {
                continue;
            }
            // 주소로 전환하며 공백을 지우면 새 끝에 놓고, 값이 같은 경우 기존 선택은 보존한다.
            let end = if previous.is_some()
                || self
                    .handle(id)
                    .and_then(|h| self.document.node(h))
                    .is_some_and(|n| n.owner() == self.renderer)
            {
                value.len() as u32
            } else {
                0
            };
            let range = self
                .selections
                .incoming
                .as_ref()
                .filter(|e| e.id == id && e.value.as_slice() == value.as_ref())
                .and_then(|e| e.range)
                .unwrap_or_else(|| Range::measured([end, end]));
            self.selections.clear_range(id);
            self.selections.fields.insert(id, range);
        }
    }
}
