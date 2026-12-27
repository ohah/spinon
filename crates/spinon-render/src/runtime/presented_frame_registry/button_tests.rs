use super::{
    RuntimeButtonInputError as Error, RuntimeConfirmedFrameError as FrameError,
    RuntimeConfirmedFrameRegistry as Registry, RuntimeSurfaceGeneration as Generation,
};
use crate::{
    CssRect, CssSize, RuntimePaint, RuntimeRenderBox, RuntimeRenderKey, RuntimeRenderSnapshot,
};
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation as Op, DomString, EnvironmentRevision,
    HostDocument, HostNodeHandle, HostParent, OwnerId, StyleRevision,
};
use std::num::NonZeroU64;
use std::sync::Arc;

const ORIGIN: [f32; 2] = [12., 6.];
const POINT: [f32; 2] = [27., 21.];

fn owner() -> OwnerId {
    OwnerId::new(2).unwrap()
}
fn gen1() -> Generation {
    Generation::new(1).unwrap()
}
fn registry() -> Registry {
    Registry::new(gen1(), 2).unwrap()
}

fn write(doc: &mut HostDocument, operations: Vec<Op>) {
    let mut batch = DocumentChangeBatch::new(owner(), doc.document_revision());
    for op in operations {
        batch.push(op);
    }
    doc.commit(batch).unwrap();
}

fn root(doc: &mut HostDocument, kind: &str) -> HostNodeHandle {
    let node = doc.reserve_node_handle().unwrap();
    write(
        doc,
        vec![
            Op::CreateElement {
                node,
                namespace: "http://www.w3.org/1999/xhtml".into(),
                local_name: kind.into(),
            },
            Op::InsertBefore {
                parent: HostParent::Root,
                node,
                before: None,
            },
        ],
    );
    node
}

fn frame(doc: &HostDocument, target: HostNodeHandle) -> Arc<RuntimeRenderSnapshot> {
    let doc = doc.snapshot();
    let key = RuntimeRenderKey::new(
        doc.generation(),
        doc.document_revision(),
        doc.render_tree_revision(),
        StyleRevision::INITIAL,
        EnvironmentRevision::INITIAL,
    );
    let item = RuntimeRenderBox::new(
        target.id(),
        CssRect::new(0., 0., 10., 10.).unwrap(),
        RuntimePaint::None,
        0,
    );
    Arc::new(
        RuntimeRenderSnapshot::new(key, CssSize::new(100., 80.).unwrap(), vec![item])
            .unwrap()
            .with_page_scale_transform(2., 1.5)
            .unwrap(),
    )
}

fn ready() -> (Registry, HostDocument, HostNodeHandle) {
    let mut doc = HostDocument::new().unwrap();
    let button = root(&mut doc, "button");
    let mut reg = registry();
    let token = reg
        .submit_button(frame(&doc, button), &doc.snapshot(), button, ORIGIN)
        .unwrap();
    reg.confirm_presented(&token).unwrap();
    (reg, doc, button)
}

#[test]
fn input_waits_for_confirmation_and_uses_each_frames_original_geometry() {
    let mut doc = HostDocument::new().unwrap();
    let button = root(&mut doc, "button");
    let mut reg = registry();
    let first = frame(&doc, button);
    let token = reg
        .submit_button(first.clone(), &doc.snapshot(), button, ORIGIN)
        .unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::NoPresentedFrame
    );
    reg.confirm_presented(&token).unwrap();
    let second = Arc::new(first.with_page_scale_transform(4., 1.).unwrap());
    let later = reg
        .submit_button(second, &doc.snapshot(), button, [120., 20.])
        .unwrap();
    let click = reg.select_button(gen1(), POINT).unwrap();
    assert_eq!(click.sequence().get(), 2);
    assert_eq!(click.token(), &token);
    assert_eq!(click.key(), first.key());
    assert_eq!(click.owner(), owner());
    assert_eq!(click.target(), button);
    assert_eq!(click.point_css_px(), [5., 5.]);
    reg.confirm_presented(&later).unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::OutsideViewport
    );
    let moved = reg.select_button(gen1(), [140., 40.]).unwrap();
    assert_eq!(moved.token(), &later);
    assert_eq!(moved.point_css_px(), [5., 5.]);
    assert_eq!(moved.sequence().get(), 4);
    assert_eq!(click.token(), &token);
    assert_eq!(click.point_css_px(), [5., 5.]);
}

#[test]
fn edges_use_the_physical_origin_and_half_open_css_viewport() {
    let (mut reg, _, _) = ready();
    assert_eq!(
        reg.select_button(gen1(), ORIGIN).unwrap().point_css_px(),
        [0., 0.]
    );
    for point in [
        [11., 6.],
        [12., 5.],
        [312., 6.],
        [12., 246.],
        [f32::MAX, 12.],
    ] {
        assert_eq!(
            reg.select_button(gen1(), point).unwrap_err(),
            Error::OutsideViewport
        );
    }
    for point in [[42., 6.], [12., 36.], [311., 245.]] {
        assert_eq!(
            reg.select_button(gen1(), point).unwrap_err(),
            Error::HitMiss
        );
    }
    for point in [[f32::INFINITY, 7.], [12., f32::NAN]] {
        assert_eq!(
            reg.select_button(gen1(), point).unwrap_err(),
            Error::InvalidFrameTransform
        );
    }
}

#[test]
fn stale_or_invalid_metadata_cannot_consume_a_submission() {
    let mut doc = HostDocument::new().unwrap();
    let button = root(&mut doc, "button");
    let mut reg = registry();
    let old = frame(&doc, button);
    let mut no_scale = (*old).clone();
    no_scale.page_scale_transform = None;
    assert_eq!(
        reg.submit_button(Arc::new(no_scale), &doc.snapshot(), button, ORIGIN)
            .unwrap_err(),
        Error::InvalidFrameTransform
    );
    assert_eq!(
        reg.submit_button(old.clone(), &doc.snapshot(), button, [0., f32::NAN])
            .unwrap_err(),
        Error::InvalidFrameTransform
    );
    let other = HostDocument::new().unwrap();
    assert_eq!(
        reg.submit_button(old.clone(), &other.snapshot(), button, ORIGIN)
            .unwrap_err(),
        Error::StaleDocumentGeneration
    );
    let div = root(&mut doc, "div");
    assert_eq!(
        reg.submit_button(old, &doc.snapshot(), button, ORIGIN)
            .unwrap_err(),
        Error::DocumentRevisionMismatch
    );
    assert_eq!(
        reg.submit_button(frame(&doc, div), &doc.snapshot(), div, ORIGIN)
            .unwrap_err(),
        Error::InvalidButtonRoot
    );
    assert_eq!(reg.pending_count(), 0);
    let token = reg
        .submit_button(frame(&doc, div), &doc.snapshot(), button, ORIGIN)
        .unwrap();
    assert_eq!(token.frame_id().get(), 1);
    reg.confirm_presented(&token).unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::HitMiss
    );
}

#[test]
fn resize_and_newer_document_revisions_do_not_retarget_a_selected_click() {
    let (mut reg, mut doc, button) = ready();
    let click = reg.select_button(gen1(), POINT).unwrap();
    let session = reg.button_session();
    let generation = Generation::new(2).unwrap();
    reg.advance_surface_generation(generation).unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::Frame(FrameError::StaleSurfaceGeneration)
    );
    assert_eq!(
        reg.select_button(generation, POINT).unwrap_err(),
        Error::NoPresentedFrame
    );
    write(
        &mut doc,
        vec![Op::SetAttribute {
            node: button,
            name: AttributeName::new(None, "hidden").unwrap(),
            value: DomString::from(""),
        }],
    );
    assert_ne!(click.key().document_revision(), doc.document_revision());
    assert_eq!(
        click.into_connected_target(&session, &doc.snapshot(), owner()),
        Ok(button)
    );
}

#[test]
fn a_foreign_session_or_document_and_a_different_owner_are_rejected() {
    let (mut reg, doc, _) = ready();
    let session = reg.button_session();
    let other = HostDocument::new().unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT)
            .unwrap()
            .into_connected_target(&registry().button_session(), &doc.snapshot(), owner()),
        Err(Error::StaleRuntimeGeneration)
    );
    assert_eq!(
        reg.select_button(gen1(), POINT)
            .unwrap()
            .into_connected_target(&session, &other.snapshot(), owner()),
        Err(Error::StaleDocumentGeneration)
    );
    assert_eq!(
        reg.select_button(gen1(), POINT)
            .unwrap()
            .into_connected_target(&session, &doc.snapshot(), OwnerId::new(1).unwrap()),
        Err(Error::OwnerMismatch)
    );
}

#[test]
fn detachment_never_retargets_a_replacement_and_reinsertion_uses_the_same_handle() {
    let (mut reg, mut doc, button) = ready();
    let session = reg.button_session();
    let removed = reg.select_button(gen1(), POINT).unwrap();
    let reinserted = reg.select_button(gen1(), POINT).unwrap();
    write(
        &mut doc,
        vec![Op::RemoveChild {
            parent: HostParent::Root,
            node: button,
        }],
    );
    let other = root(&mut doc, "button");
    assert_ne!(other, button);
    assert_eq!(
        removed.into_connected_target(&session, &doc.snapshot(), owner()),
        Err(Error::TargetDetached)
    );
    write(
        &mut doc,
        vec![Op::InsertBefore {
            parent: HostParent::Root,
            node: button,
            before: None,
        }],
    );
    assert_eq!(
        reinserted.into_connected_target(&session, &doc.snapshot(), owner()),
        Ok(button)
    );
}

#[test]
fn confirming_a_noninteractive_frame_clears_the_previous_button() {
    let (mut reg, doc, button) = ready();
    let token = reg.submit(frame(&doc, button)).unwrap();
    assert!(reg.select_button(gen1(), POINT).is_ok());
    reg.confirm_presented(&token).unwrap();
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::HitMiss
    );
}

#[test]
fn input_and_submission_sequences_never_wrap() {
    let (mut reg, doc, button) = ready();
    reg.next_input_sequence = NonZeroU64::new(u64::MAX);
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap().sequence().get(),
        u64::MAX
    );
    assert_eq!(
        reg.select_button(gen1(), POINT).unwrap_err(),
        Error::InputSequenceExhausted
    );
    let (mut another, _, _) = ready();
    another.set_next_frame_id_for_test(u64::MAX);
    another.submit(frame(&doc, button)).unwrap();
    assert_eq!(
        another.select_button(gen1(), POINT).unwrap_err(),
        Error::Frame(FrameError::FrameIdExhausted)
    );
}

#[test]
fn an_old_document_snapshot_cannot_authorize_a_later_input() {
    let (mut reg, mut doc, button) = ready();
    let before = doc.snapshot();
    write(
        &mut doc,
        vec![Op::SetAttribute {
            node: button,
            name: AttributeName::new(None, "id").unwrap(),
            value: DomString::from("updated"),
        }],
    );
    let token = reg
        .submit_button(frame(&doc, button), &doc.snapshot(), button, ORIGIN)
        .unwrap();
    reg.confirm_presented(&token).unwrap();
    let click = reg.select_button(gen1(), POINT).unwrap();
    assert_eq!(
        click.into_connected_target(&reg.button_session(), &before, owner()),
        Err(Error::DocumentRevisionMismatch)
    );
    assert_eq!(
        reg.select_button(gen1(), [-100., f32::INFINITY])
            .unwrap_err(),
        Error::InvalidFrameTransform
    );
}

#[test]
fn a_failed_confirmation_and_discard_never_publish_pending_geometry() {
    let (mut reg, doc, button) = ready();
    let discarded = reg
        .submit_button(frame(&doc, button), &doc.snapshot(), button, [300., 500.])
        .unwrap();
    reg.discard_unpresented(&discarded).unwrap();
    assert_eq!(
        reg.confirm_presented(&discarded).unwrap_err(),
        FrameError::UnknownOrDiscardedFrame
    );
    let click = reg.select_button(gen1(), POINT).unwrap();
    assert_eq!(click.token().frame_id().get(), 1);
    assert_eq!(click.point_css_px(), [5., 5.]);
}
