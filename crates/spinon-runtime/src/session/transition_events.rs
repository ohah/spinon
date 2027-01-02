//! 화면에 내보낸 전환의 이벤트를 JS 프레임의 첫 단계에서 문서에 전달합니다.

use super::SpinonV8Runtime;
use super::ua_cascade::RuntimeUaCascadeHandle;
use crate::host::HostDocumentBridge;
use crate::v8::{TransitionMessage, spinon_v8_runtime_run_frame};
use spinon_core::GeneratedPlace;
use spinon_style::TransitionEventKind;

/// 모은 전환 이벤트를 보내고 프레임 콜백을 실행합니다.
pub(super) fn run_frame(
    runtime: *mut SpinonV8Runtime,
    document: &HostDocumentBridge,
    cascade: &RuntimeUaCascadeHandle,
    age_us: u64,
) -> i32 {
    let events = cascade.take_transition_events(document.generation());
    let nodes = if events.is_empty() {
        Default::default()
    } else {
        document.external_ids_by_node()
    };
    // JS가 이미 회수한 노드에는 리스너가 남아 있을 수 없다.
    let messages: Vec<_> = (events.iter())
        .filter_map(|event| {
            Some(TransitionMessage {
                property: event.property.as_ptr().cast(),
                property_length: event.property.len(),
                elapsed: event.elapsed,
                node: *nodes.get(&event.element)?,
                kind: match event.kind {
                    TransitionEventKind::Run => 0,
                    TransitionEventKind::Start => 1,
                    TransitionEventKind::End => 2,
                    TransitionEventKind::Cancel => 3,
                },
                place: match event.place {
                    None => 0,
                    Some(GeneratedPlace::Before) => 1,
                    Some(GeneratedPlace::After) => 2,
                },
            })
        })
        .collect();
    // SAFETY: 이름은 호출하는 동안 `events`가 소유하며 V8 소유 스레드에서만 부른다.
    unsafe { spinon_v8_runtime_run_frame(runtime, age_us, messages.as_ptr(), messages.len()) }
}
