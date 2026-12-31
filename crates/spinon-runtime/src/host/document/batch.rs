use super::{
    DocumentBatchOperation, DocumentStage, HostDocumentBridge, MAX_BATCH_STRING_UNITS,
    MAX_DOCUMENT_STRING_UNITS, MAX_NAME_UNITS, MAX_VALUE_UNITS, NodeStringUsage,
    SpinonDocumentReceipt,
};
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, DocumentReceipt, DomString, HostElement,
    HostNodeHandle, HostParent,
};
use std::collections::BTreeMap;

impl HostDocumentBridge {
    pub(super) fn build_and_commit(
        &mut self,
        owner: spinon_core::OwnerId,
        operations: &[DocumentBatchOperation],
        stage: &mut DocumentStage,
        replaced: &[i32],
        range: Option<(HostNodeHandle, u32, u32)>,
    ) -> Result<DocumentReceipt, String> {
        let mut batch = DocumentChangeBatch::new(owner, self.document.document_revision());
        self.reset_edited_sheets(&mut batch, stage, replaced)?;
        for (index, operation) in operations.iter().enumerate() {
            if let DocumentBatchOperation::SetInputValue { node, value } = operation {
                // 위치 없는 대입은 새 복제본 초기화 또는 기존과 같은 값의 단독 대입으로 한정한다.
                if owner != self.owner
                    || (range.is_none()
                        && self.handle(*node).is_some()
                        && (operations.len() != 1
                            || self
                                .current_value(*node)
                                .is_some_and(|old| old.as_ref() != value)))
                {
                    return Err("현재 값의 대입과 선택 위치를 확인하세요".into());
                }
            }
            let operation = self.build_core_operation(operation, stage, index)?;
            batch.push(operation);
        }
        // 앱이 이미 만든 이메일 입력에서 multiple을 쓰면 같은 값도 편집으로 남는다.
        // 초기 속성을 한꺼번에 붙이는 렌더러와 복제본은 원문의 상태를 그대로 따른다.
        if owner == self.owner
            && let Some(change) = self.email_list_edit(operations)
        {
            batch.push(self.build_core_operation(&change, stage, 0)?);
        }
        // 범위 교체는 변경된 값의 길이로 선택을 검증하고 같은 문서 번호로 공개한다.
        if let Some((node, start, end)) = range {
            batch.push(DocumentOperation::SetSelectionRange {
                node,
                start,
                end,
                backward: false,
            });
        } else if let Some(request) = self.pending_selection(owner, operations) {
            batch.push(request);
        }
        self.document
            .commit(batch)
            .map_err(|error| error.to_string())
    }

    fn email_list_edit(&self, ops: &[DocumentBatchOperation]) -> Option<DocumentBatchOperation> {
        use DocumentBatchOperation as Op;
        let (node, name, removing) = match ops {
            [Op::SetAttribute { node, name, .. }] => (*node, name, false),
            [Op::RemoveAttribute { node, name }] => (*node, name, true),
            _ => return None,
        };
        if name != "multiple" {
            return None;
        }
        let element = self.input_element(node)?;
        if !element.is_email_input()
            || element.edited_input_value().is_some()
            || (removing && !self.string_usage.get(&node)?.attributes.contains_key(name))
        {
            return None;
        }
        let value = element.current_input_value()?;
        Some(Op::SetInputValue {
            node,
            value: if removing {
                value.into_owned()
            } else {
                HostElement::trim_email_list(&value).into_owned()
            },
        })
    }

    fn build_core_operation(
        &mut self,
        operation: &DocumentBatchOperation,
        stage: &mut DocumentStage,
        index: usize,
    ) -> Result<DocumentOperation, String> {
        let at = |message: String| format!("문서 변경 {index}에서 거부했습니다: {message}");
        match operation {
            DocumentBatchOperation::CreateElement {
                id,
                namespace,
                name,
            } => {
                validate_new_id(*id, &stage.handles).map_err(at)?;
                let units = namespace.encode_utf16().count() + name.encode_utf16().count();
                add_string_units(&mut stage.string_units, units).map_err(at)?;
                stage.string_usage.insert(
                    *id,
                    NodeStringUsage {
                        base_units: units,
                        ..NodeStringUsage::default()
                    },
                );
                let handle = self
                    .document
                    .reserve_node_handle()
                    .map_err(|error| at(error.to_string()))?;
                stage.reserved.push(handle);
                stage.handles.insert(*id, handle);
                stage.external_ids.insert(handle, *id);
                Ok(DocumentOperation::CreateElement {
                    node: handle,
                    namespace: namespace.clone(),
                    local_name: name.clone(),
                })
            }
            DocumentBatchOperation::CreateText { id, data } => {
                validate_new_id(*id, &stage.handles).map_err(at)?;
                add_string_units(&mut stage.string_units, data.len()).map_err(at)?;
                stage.string_usage.insert(
                    *id,
                    NodeStringUsage {
                        text_units: data.len(),
                        ..NodeStringUsage::default()
                    },
                );
                let handle = self
                    .document
                    .reserve_node_handle()
                    .map_err(|error| at(error.to_string()))?;
                stage.reserved.push(handle);
                stage.handles.insert(*id, handle);
                stage.external_ids.insert(handle, *id);
                Ok(DocumentOperation::CreateText {
                    node: handle,
                    data: DomString::from_utf16(data.clone()),
                })
            }
            DocumentBatchOperation::Append { parent, node } => {
                let parent = core_parent(*parent, &stage.handles).map_err(at)?;
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                Ok(DocumentOperation::InsertBefore {
                    parent,
                    node,
                    before: None,
                })
            }
            DocumentBatchOperation::InsertBefore {
                parent,
                node,
                before,
            } => {
                let parent = core_parent(*parent, &stage.handles).map_err(at)?;
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                let before = if *before == 0 {
                    None
                } else {
                    Some(required_handle(*before, &stage.handles).map_err(at)?)
                };
                Ok(DocumentOperation::InsertBefore {
                    parent,
                    node,
                    before,
                })
            }
            DocumentBatchOperation::Remove { parent, node } => {
                let parent = core_parent(*parent, &stage.handles).map_err(at)?;
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                Ok(DocumentOperation::RemoveChild { parent, node })
            }
            DocumentBatchOperation::SetText { node, data } => {
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                let external_id = stage
                    .external_ids
                    .get(&node)
                    .copied()
                    .ok_or_else(|| at("문서 연결 키를 찾지 못했습니다".to_owned()))?;
                let usage = stage
                    .string_usage
                    .get_mut(&external_id)
                    .ok_or_else(|| at("문자열 사용량 항목이 없습니다".to_owned()))?;
                stage.string_units = stage.string_units.saturating_sub(usage.text_units);
                add_string_units(&mut stage.string_units, data.len()).map_err(at)?;
                usage.text_units = data.len();
                Ok(DocumentOperation::SetTextData {
                    node,
                    data: DomString::from_utf16(data.clone()),
                })
            }
            DocumentBatchOperation::SetInputValue { node, value } => {
                let handle = required_handle(*node, &stage.handles).map_err(at)?;
                let usage = stage
                    .string_usage
                    .get_mut(node)
                    .ok_or_else(|| at("문자열 사용량 항목이 없습니다".to_owned()))?;
                stage.string_units -= usage.input_value_units;
                add_string_units(&mut stage.string_units, value.len()).map_err(at)?;
                usage.input_value_units = value.len();
                let trimmed = HostElement::trim_url_value(value);
                usage.input_padding_units = value.len() - trimmed.len();
                usage.numeric_after_trim = HostElement::is_number_value(trimmed);
                usage.list_padding_units = HostElement::email_list_padding(value);
                Ok(DocumentOperation::SetInputValue {
                    node: handle,
                    value: DomString::from_utf16(value.clone()).into(),
                })
            }
            DocumentBatchOperation::SetAttribute { node, name, value } => {
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                let external_id = stage
                    .external_ids
                    .get(&node)
                    .copied()
                    .ok_or_else(|| at("문서 연결 키를 찾지 못했습니다".to_owned()))?;
                let usage = stage
                    .string_usage
                    .get_mut(&external_id)
                    .ok_or_else(|| at("문자열 사용량 항목이 없습니다".to_owned()))?;
                let old_units = usage.attributes.get(name).copied().unwrap_or(0);
                stage.string_units = stage.string_units.saturating_sub(old_units);
                if name == "type" {
                    usage.email = value.len() == 5
                        && String::from_utf16_lossy(value).eq_ignore_ascii_case("email");
                    let clears_number = usage.input_value_units != 0
                        && value.len() == 6
                        && String::from_utf16_lossy(value).eq_ignore_ascii_case("number")
                        && (usage.input_padding_units != 0 || !usage.numeric_after_trim);
                    if clears_number || !HostElement::uses_current_input_value(value) {
                        let moved = std::mem::take(&mut usage.input_value_units);
                        stage.string_units -= moved;
                        if moved != 0 && HostElement::reflects_input_value(value) {
                            let units = "value".len() + moved;
                            stage.string_units -=
                                usage.attributes.insert("value".into(), units).unwrap_or(0);
                            add_string_units(&mut stage.string_units, units).map_err(at)?;
                        }
                        usage.input_padding_units = 0;
                        usage.list_padding_units = 0;
                        usage.numeric_after_trim = false;
                    } else if usage.email
                        || (value.len() == 3
                            && String::from_utf16_lossy(value).eq_ignore_ascii_case("url"))
                    {
                        usage.trim_input(
                            &mut stage.string_units,
                            usage.email && usage.attributes.contains_key("multiple"),
                        );
                    }
                } else if usage.email && name == "multiple" {
                    usage.trim_input(&mut stage.string_units, true);
                }
                let name_units = name.encode_utf16().count();
                if name.eq_ignore_ascii_case("media") {
                    stage.string_units -= std::mem::take(&mut usage.media_units);
                }
                add_string_units(&mut stage.string_units, name_units + value.len()).map_err(at)?;
                usage
                    .attributes
                    .insert(name.clone(), name_units + value.len());
                let name = AttributeName::new(None, name.clone())
                    .ok_or_else(|| at("속성 이름이 잘못되었습니다".to_owned()))?;
                Ok(DocumentOperation::SetAttribute {
                    node,
                    name,
                    value: DomString::from_utf16(value.clone()),
                })
            }
            DocumentBatchOperation::RemoveAttribute { node, name } => {
                let node = required_handle(*node, &stage.handles).map_err(at)?;
                let external_id = stage
                    .external_ids
                    .get(&node)
                    .copied()
                    .ok_or_else(|| at("문서 연결 키를 찾지 못했습니다".to_owned()))?;
                let usage = stage
                    .string_usage
                    .get_mut(&external_id)
                    .ok_or_else(|| at("문자열 사용량 항목이 없습니다".to_owned()))?;
                if name == "type" {
                    usage.email = false;
                }
                let old_units = usage.attributes.remove(name).unwrap_or(0);
                if old_units != 0 && name.eq_ignore_ascii_case("media") {
                    stage.string_units -= std::mem::take(&mut usage.media_units);
                }
                stage.string_units = stage.string_units.saturating_sub(old_units);
                let name = AttributeName::new(None, name.clone())
                    .ok_or_else(|| at("속성 이름이 잘못되었습니다".to_owned()))?;
                Ok(DocumentOperation::RemoveAttribute { node, name })
            }
        }
    }
}

pub(super) fn add_string_units(total: &mut usize, units: usize) -> Result<(), String> {
    *total = total
        .checked_add(units)
        .filter(|total| *total <= MAX_DOCUMENT_STRING_UNITS)
        .ok_or_else(|| {
            format!(
                "QuotaExceededError: 런타임 문서는 UTF-16 코드 단위 {MAX_DOCUMENT_STRING_UNITS}개까지 보존합니다"
            )
        })?;
    Ok(())
}

pub(super) fn validate_string_limits(operations: &[DocumentBatchOperation]) -> Result<(), String> {
    let mut total_units = 0usize;
    for (index, operation) in operations.iter().enumerate() {
        let at = |message: String| format!("문서 변경 {index}에서 거부했습니다: {message}");
        let (name_units, namespace_units, value_units) = match operation {
            DocumentBatchOperation::CreateElement {
                namespace, name, ..
            } => (
                name.encode_utf16().count(),
                namespace.encode_utf16().count(),
                0,
            ),
            DocumentBatchOperation::CreateText { data, .. }
            | DocumentBatchOperation::SetText { data, .. } => (0, 0, data.len()),
            DocumentBatchOperation::SetInputValue { value, .. } => (0, 0, value.len()),
            DocumentBatchOperation::SetAttribute { name, value, .. } => {
                (name.encode_utf16().count(), 0, value.len())
            }
            DocumentBatchOperation::RemoveAttribute { name, .. } => {
                (name.encode_utf16().count(), 0, 0)
            }
            DocumentBatchOperation::Append { .. }
            | DocumentBatchOperation::InsertBefore { .. }
            | DocumentBatchOperation::Remove { .. } => (0, 0, 0),
        };
        if name_units > MAX_NAME_UNITS || namespace_units > MAX_NAME_UNITS {
            return Err(at(format!(
                "이름 또는 namespace는 UTF-16 코드 단위 {MAX_NAME_UNITS}개까지 허용합니다"
            )));
        }
        if value_units > MAX_VALUE_UNITS {
            return Err(at(format!(
                "문자열 값은 UTF-16 코드 단위 {MAX_VALUE_UNITS}개까지 허용합니다"
            )));
        }
        let operation_units = name_units + namespace_units + value_units;
        total_units = total_units
            .checked_add(operation_units)
            .filter(|units| *units <= MAX_BATCH_STRING_UNITS)
            .ok_or_else(|| {
                at(format!(
                    "문서 변경 묶음 문자열은 UTF-16 코드 단위 {MAX_BATCH_STRING_UNITS}개까지 허용합니다"
                ))
            })?;
    }
    Ok(())
}

impl From<DocumentReceipt> for SpinonDocumentReceipt {
    fn from(receipt: DocumentReceipt) -> Self {
        Self {
            document_revision: receipt.document_revision().get(),
            render_tree_revision: receipt.render_tree_revision().get(),
            node_count: 0,
            changed: i32::from(receipt.changed()),
        }
    }
}

fn validate_new_id(id: i32, handles: &BTreeMap<i32, HostNodeHandle>) -> Result<(), String> {
    if id <= 0 {
        return Err("새 노드 ID는 양의 32비트 정수여야 합니다".to_owned());
    }
    if handles.contains_key(&id) {
        return Err(format!("노드 연결 키를 재사용했습니다: {id}"));
    }
    Ok(())
}

fn required_handle(
    external_id: i32,
    handles: &BTreeMap<i32, HostNodeHandle>,
) -> Result<HostNodeHandle, String> {
    if external_id <= 0 {
        return Err("노드 ID는 양의 32비트 정수여야 합니다".to_owned());
    }
    handles
        .get(&external_id)
        .copied()
        .ok_or_else(|| format!("알 수 없는 노드 연결 키입니다: {external_id}"))
}

fn core_parent(
    external_id: i32,
    handles: &BTreeMap<i32, HostNodeHandle>,
) -> Result<HostParent, String> {
    if external_id == 0 {
        return Ok(HostParent::Root);
    }
    if external_id < 0 {
        return Err("부모 ID는 0 또는 양의 32비트 정수여야 합니다".to_owned());
    }
    required_handle(external_id, handles).map(HostParent::Node)
}
