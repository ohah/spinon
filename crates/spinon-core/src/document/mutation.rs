use std::collections::{BTreeMap, BTreeSet};

use crate::NodeId;

use super::{
    ParentRef,
    types::{
        DocumentError, DocumentErrorKind, DocumentGeneration, DocumentOperation, HostElement,
        HostNode, HostNodeHandle, HostNodeKind, HostParent, OwnerId, SelectionRequest, valid_name,
    },
};

use super::candidate::Candidate;

fn reset_sheet_media(element: &mut HostElement, name: &super::AttributeName) {
    if name.namespace().is_none()
        && name.local_name().eq_ignore_ascii_case("media")
        && let Some(sheet) = &mut element.stylesheet
    {
        sheet.media = None;
        if sheet.css.is_none() && !sheet.disabled {
            element.stylesheet = None;
        }
    }
}

pub(super) fn apply_operation(
    candidate: &mut Candidate,
    generation: DocumentGeneration,
    owner: OwnerId,
    reserved_ids: &BTreeSet<NodeId>,
    operation: &DocumentOperation,
    index: usize,
    created: &mut Vec<NodeId>,
) -> Result<(), DocumentError> {
    let at = |kind| DocumentError::operation(index, kind);
    match operation {
        DocumentOperation::CreateElement {
            node,
            namespace,
            local_name,
        } => {
            let id = check_generation(*node, generation).map_err(at)?;
            if !valid_name(local_name) {
                return Err(at(DocumentErrorKind::InvalidName));
            }
            if candidate.nodes().contains_key(&id) {
                return Err(at(DocumentErrorKind::DuplicateNodeId(id)));
            }
            if !reserved_ids.contains(&id) {
                return Err(at(DocumentErrorKind::UnreservedNodeId(id)));
            }
            candidate.insert(
                id,
                HostNode {
                    id,
                    owner,
                    parent: None,
                    children: Vec::new(),
                    kind: HostNodeKind::Element(HostElement {
                        namespace: namespace.clone(),
                        local_name: local_name.clone(),
                        attributes: BTreeMap::new(),
                        attribute_order: Vec::new(),
                        states: BTreeSet::new(),
                        selection: None,
                        custom_validity: None,
                        stylesheet: None,
                    }),
                },
            );
            created.push(id);
            Ok(())
        }
        DocumentOperation::CreateText { node, data } => {
            let id = check_generation(*node, generation).map_err(at)?;
            if candidate.nodes().contains_key(&id) {
                return Err(at(DocumentErrorKind::DuplicateNodeId(id)));
            }
            if !reserved_ids.contains(&id) {
                return Err(at(DocumentErrorKind::UnreservedNodeId(id)));
            }
            candidate.insert(
                id,
                HostNode {
                    id,
                    owner,
                    parent: None,
                    children: Vec::new(),
                    kind: HostNodeKind::Text(data.clone()),
                },
            );
            created.push(id);
            Ok(())
        }
        DocumentOperation::InsertBefore {
            parent,
            node,
            before,
        } => insert_before(candidate, generation, owner, *parent, *node, *before).map_err(at),
        DocumentOperation::RemoveChild { parent, node } => {
            remove_child(candidate, generation, owner, *parent, *node).map_err(at)
        }
        DocumentOperation::SetTextData { node, data } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            match &mut target.kind {
                HostNodeKind::Text(current) => {
                    if current != data {
                        *current = data.clone();
                    }
                    Ok(())
                }
                HostNodeKind::Element(_) => Err(at(DocumentErrorKind::WrongNodeKind(id))),
            }
        }
        DocumentOperation::SetAttribute { node, name, value } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            match &mut target.kind {
                HostNodeKind::Element(element) => {
                    if element.selection.is_some()
                        && name.namespace().is_none()
                        && matches!(name.local_name(), "type" | "value")
                        && element.attribute(name) != Some(value)
                    {
                        element.selection = None;
                    }
                    // 같은 값을 다시 써도 CSSOM에서만 편집했던 매체 조건은 해제한다.
                    reset_sheet_media(element, name);
                    match element.attributes.get_mut(name) {
                        Some(current) => {
                            if current != value {
                                current.clone_from(value);
                            }
                        }
                        None => {
                            element.attributes.insert(name.clone(), value.clone());
                            element.attribute_order.push(name.clone());
                        }
                    }
                    Ok(())
                }
                HostNodeKind::Text(_) => Err(at(DocumentErrorKind::WrongNodeKind(id))),
            }
        }
        DocumentOperation::RemoveAttribute { node, name } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            match &mut target.kind {
                HostNodeKind::Element(element) => {
                    if element.attributes.remove(name).is_some() {
                        reset_sheet_media(element, name);
                        element.attribute_order.retain(|key| key != name);
                        if name.namespace().is_none()
                            && matches!(name.local_name(), "type" | "value")
                        {
                            element.selection = None;
                        }
                    }
                    Ok(())
                }
                HostNodeKind::Text(_) => Err(at(DocumentErrorKind::WrongNodeKind(id))),
            }
        }
        DocumentOperation::SetAdoptedStyleSheets(sheets) => {
            candidate.adopted_sheets = Some(sheets.clone());
            Ok(())
        }
        DocumentOperation::SetStyleSheet { node, .. }
        | DocumentOperation::SetStyleSheetMedia { node, .. } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            let HostNodeKind::Element(element) = &mut target.kind else {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            };
            if element.namespace() != "http://www.w3.org/1999/xhtml"
                || element.local_name() != "style"
            {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            }
            let sheet = element.stylesheet.get_or_insert_with(Default::default);
            if let DocumentOperation::SetStyleSheetMedia { media, .. } = operation {
                sheet.media.clone_from(media);
            } else if let DocumentOperation::SetStyleSheet { css, disabled, .. } = operation {
                sheet.css.clone_from(css);
                sheet.disabled = *disabled;
            }
            if sheet.css.is_none() && !sheet.disabled && sheet.media.is_none() {
                element.stylesheet = None;
            }
            Ok(())
        }
        DocumentOperation::SetCustomValidity { node, message } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            let HostNodeKind::Element(element) = &mut target.kind else {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            };
            if element.namespace() != "http://www.w3.org/1999/xhtml"
                || element.local_name() != "input"
            {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            }
            element.custom_validity = (!message.code_units().is_empty()).then(|| message.clone());
            Ok(())
        }
        DocumentOperation::SetSelectionRange {
            node,
            start,
            end,
            backward,
        } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let revision = candidate.base_revision;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            let HostNodeKind::Element(element) = &mut target.kind else {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            };
            if element.namespace() != "http://www.w3.org/1999/xhtml"
                || element.local_name() != "input"
            {
                return Err(at(DocumentErrorKind::WrongNodeKind(id)));
            }
            let mut length = 0;
            for (name, value) in element.attributes() {
                if name.namespace().is_some() {
                    continue;
                }
                match name.local_name() {
                    "type" if !value.to_string_lossy().eq_ignore_ascii_case("text") => {
                        return Err(at(DocumentErrorKind::WrongNodeKind(id)));
                    }
                    "value" => length = u32::try_from(value.code_units().len()).unwrap_or(u32::MAX),
                    _ => {}
                }
            }
            let end = (*end).min(length);
            let start = (*start).min(end);
            element.selection = Some(Box::new(SelectionRequest {
                revision,
                start,
                end,
                backward: *backward && start < end,
            }));
            Ok(())
        }
        DocumentOperation::SetElementState {
            node,
            state,
            enabled,
        } => {
            let id = check_generation(*node, generation).map_err(at)?;
            let target = candidate
                .node_mut(&id)
                .ok_or_else(|| at(DocumentErrorKind::UnknownNode(id)))?;
            check_owner(target, owner).map_err(at)?;
            match &mut target.kind {
                HostNodeKind::Element(element) => {
                    if *enabled {
                        element.states.insert(*state);
                    } else {
                        element.states.remove(state);
                    }
                    Ok(())
                }
                HostNodeKind::Text(_) => Err(at(DocumentErrorKind::WrongNodeKind(id))),
            }
        }
    }
}

fn insert_before(
    candidate: &mut Candidate,
    generation: DocumentGeneration,
    owner: OwnerId,
    parent: HostParent,
    node: HostNodeHandle,
    before: Option<HostNodeHandle>,
) -> Result<(), DocumentErrorKind> {
    let node_id = check_generation(node, generation)?;
    let parent = parent_ref(parent, generation)?;
    let child = candidate
        .nodes()
        .get(&node_id)
        .ok_or(DocumentErrorKind::UnknownNode(node_id))?;
    check_owner(child, owner)?;

    match parent {
        ParentRef::Root => {}
        ParentRef::Node(parent_id) => {
            let parent_node = candidate
                .nodes()
                .get(&parent_id)
                .ok_or(DocumentErrorKind::UnknownNode(parent_id))?;
            check_owner(parent_node, owner)?;
            if !matches!(parent_node.kind, HostNodeKind::Element(_)) {
                return Err(DocumentErrorKind::InvalidParent(parent_id));
            }
            if node_id == parent_id || is_ancestor(candidate, node_id, parent_id) {
                return Err(DocumentErrorKind::Hierarchy {
                    node: node_id,
                    parent: parent_id,
                });
            }
        }
    }

    let before_id = before
        .map(|handle| check_generation(handle, generation))
        .transpose()?;
    if let Some(reference_id) = before_id {
        let reference = candidate
            .nodes()
            .get(&reference_id)
            .ok_or(DocumentErrorKind::UnknownNode(reference_id))?;
        if reference.parent != Some(parent) {
            return Err(DocumentErrorKind::InvalidReference(reference_id));
        }
        check_owner(reference, owner)?;
    }

    let old_parent = candidate.nodes()[&node_id].parent;
    if old_parent == Some(parent) && before_id == Some(node_id) {
        return Ok(());
    }

    if old_parent == Some(parent) {
        let current_children = children(candidate, parent).to_vec();
        let current_index = current_children
            .iter()
            .position(|id| *id == node_id)
            .ok_or(DocumentErrorKind::NotFound(node_id))?;
        let mut after_remove = current_children.clone();
        after_remove.remove(current_index);
        let target_index = before_id
            .map(|reference| {
                after_remove
                    .iter()
                    .position(|id| *id == reference)
                    .ok_or(DocumentErrorKind::InvalidReference(reference))
            })
            .transpose()?
            .unwrap_or(after_remove.len());
        if target_index == current_index {
            return Ok(());
        }
    }

    if let Some(old_parent) = old_parent {
        let old_children = children_mut(candidate, old_parent);
        let position = old_children
            .iter()
            .position(|id| *id == node_id)
            .ok_or(DocumentErrorKind::NotFound(node_id))?;
        old_children.remove(position);
    }

    let new_children = children_mut(candidate, parent);
    let target_index = before_id
        .map(|reference| {
            new_children
                .iter()
                .position(|id| *id == reference)
                .ok_or(DocumentErrorKind::InvalidReference(reference))
        })
        .transpose()?
        .unwrap_or(new_children.len());
    new_children.insert(target_index, node_id);
    candidate.node_mut(&node_id).expect("validated node").parent = Some(parent);

    Ok(())
}

fn remove_child(
    candidate: &mut Candidate,
    generation: DocumentGeneration,
    owner: OwnerId,
    parent: HostParent,
    node: HostNodeHandle,
) -> Result<(), DocumentErrorKind> {
    let parent = parent_ref(parent, generation)?;
    let node_id = check_generation(node, generation)?;
    let target = candidate
        .nodes()
        .get(&node_id)
        .ok_or(DocumentErrorKind::UnknownNode(node_id))?;
    check_owner(target, owner)?;
    if target.parent != Some(parent) {
        return Err(DocumentErrorKind::NotFound(node_id));
    }
    if let ParentRef::Node(parent_id) = parent {
        let parent_node = candidate
            .nodes()
            .get(&parent_id)
            .ok_or(DocumentErrorKind::UnknownNode(parent_id))?;
        check_owner(parent_node, owner)?;
        if !matches!(parent_node.kind, HostNodeKind::Element(_)) {
            return Err(DocumentErrorKind::InvalidParent(parent_id));
        }
    }
    let children = children_mut(candidate, parent);
    let position = children
        .iter()
        .position(|id| *id == node_id)
        .ok_or(DocumentErrorKind::NotFound(node_id))?;
    children.remove(position);
    candidate.node_mut(&node_id).expect("validated node").parent = None;
    Ok(())
}

fn check_generation(
    handle: HostNodeHandle,
    generation: DocumentGeneration,
) -> Result<NodeId, DocumentErrorKind> {
    if handle.generation != generation {
        return Err(DocumentErrorKind::StaleGeneration {
            expected: generation.get(),
            actual: handle.generation.get(),
        });
    }
    Ok(handle.id)
}

fn parent_ref(
    parent: HostParent,
    generation: DocumentGeneration,
) -> Result<ParentRef, DocumentErrorKind> {
    match parent {
        HostParent::Root => Ok(ParentRef::Root),
        HostParent::Node(handle) => Ok(ParentRef::Node(check_generation(handle, generation)?)),
    }
}

fn check_owner(node: &HostNode, expected: OwnerId) -> Result<(), DocumentErrorKind> {
    if node.owner == expected {
        Ok(())
    } else {
        Err(DocumentErrorKind::OwnershipConflict {
            node: node.id,
            expected,
            actual: node.owner,
        })
    }
}

fn children<'a>(candidate: &'a Candidate<'_>, parent: ParentRef) -> &'a [NodeId] {
    match parent {
        ParentRef::Root => candidate.roots(),
        ParentRef::Node(parent) => {
            &candidate
                .nodes()
                .get(&parent)
                .expect("parent validated")
                .children
        }
    }
}

fn children_mut<'a>(candidate: &'a mut Candidate<'_>, parent: ParentRef) -> &'a mut Vec<NodeId> {
    match parent {
        ParentRef::Root => candidate.roots_mut(),
        ParentRef::Node(parent) => {
            &mut candidate
                .node_mut(&parent)
                .expect("parent validated")
                .children
        }
    }
}

pub(super) fn is_connected(nodes: &BTreeMap<NodeId, HostNode>, id: NodeId) -> bool {
    connected_path(nodes, id, |_| true)
}

pub(super) fn connected_path(
    nodes: &BTreeMap<NodeId, HostNode>,
    id: NodeId,
    mut visit: impl FnMut(NodeId) -> bool,
) -> bool {
    let mut current = id;
    loop {
        if !visit(current) {
            return false;
        }
        match nodes.get(&current).and_then(|node| node.parent) {
            Some(ParentRef::Root) => return true,
            Some(ParentRef::Node(parent)) => current = parent,
            None => return false,
        }
    }
}

fn is_ancestor(candidate: &Candidate, possible_ancestor: NodeId, mut node: NodeId) -> bool {
    while let Some(ParentRef::Node(parent)) =
        candidate.nodes().get(&node).and_then(|value| value.parent)
    {
        if parent == possible_ancestor {
            return true;
        }
        node = parent;
    }
    false
}
