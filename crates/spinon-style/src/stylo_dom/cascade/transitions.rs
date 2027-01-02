//! 계산값이 바뀐 요소의 전환을 시작하고, 정한 시각의 값을 스타일에 넣습니다.
//!
//! 시작과 취소, 되돌리기는 [CSS Transitions의 규칙](https://drafts.csswg.org/css-transitions/#starting)을 구현한
//! Stylo에 맡깁니다. 여기서는 요소마다 직전의 스타일을 보관하고, 진행 중인 값을 캐스케이드의 전환 단계에 넣을 선언으로
//! 바꿉니다. `em`으로 적은 길이와 상속한 값은 그 단계에서 함께 다시 계산됩니다.

use std::{collections::BTreeMap, fmt};

use spinon_core::NodeId;
use style::{
    Atom,
    animation::{AnimationState, ElementAnimationSet, Transition},
    context::{
        RegisteredSpeculativePainter, RegisteredSpeculativePainters, SharedStyleContext,
        StyleSystemOptions,
    },
    properties::{
        ComputedValues, PropertyDeclarationBlock, animated_properties::AnimationValueMap,
    },
    selector_parser::SnapshotMap,
    servo_arc::Arc,
    shared_lock::StylesheetGuards,
    stylist::Stylist,
    traversal_flags::TraversalFlags,
};

/// 한 화면을 계산하고 남긴, 요소마다의 스타일과 진행 중인 전환입니다.
///
/// 시각은 부른 쪽이 정한 시계의 초입니다. 화면에 내보내지 않은 계산의 결과는 다음 계산에 넘기지 않아야 합니다.
#[derive(Default)]
pub struct StyleTransitions {
    time: f64,
    elements: BTreeMap<NodeId, ElementTransitions>,
}

struct ElementTransitions {
    /// 전환을 넣기 전의 스타일입니다. 다음 계산에서 값이 바뀌었는지 견줍니다.
    style: Arc<ComputedValues>,
    running: Vec<Transition>,
}

impl fmt::Debug for StyleTransitions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StyleTransitions")
            .field("time", &self.time)
            .field("elements", &self.elements.len())
            .field("running", &self.running().count())
            .finish()
    }
}

impl StyleTransitions {
    /// 이 화면을 계산한 시각입니다.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// 값이 다음에 바뀔 수 있는 시각입니다. 진행 중이면 이 화면의 시각이고, 모두 지연 중이면 가장 먼저 시작하는
    /// 시각입니다. 전환이 없으면 `None`입니다.
    pub fn next_change(&self) -> Option<f64> {
        let starts = self.running().map(|item| item.start_time.max(self.time));
        starts.min_by(f64::total_cmp)
    }

    fn running(&self) -> impl Iterator<Item = &Transition> {
        self.elements.values().flat_map(|element| &element.running)
    }
}

/// 직전 화면에서 이어 받아 이번 화면의 전환을 모읍니다.
pub(super) struct TransitionUpdate<'a> {
    pub(super) previous: &'a StyleTransitions,
    pub(super) next: &'a mut StyleTransitions,
}

impl<'a> TransitionUpdate<'a> {
    pub(super) fn new(
        previous: &'a StyleTransitions,
        next: &'a mut StyleTransitions,
        time: f64,
    ) -> Self {
        *next = StyleTransitions {
            time,
            elements: BTreeMap::new(),
        };
        Self { previous, next }
    }

    /// 전환을 빼고 계산한 스타일을 받아, 전환 단계에 넣을 이 시각의 선언을 돌려줍니다.
    ///
    /// 처음 나타난 요소와 그리지 않던 요소에는 견줄 스타일이 없어 전환이 시작되지 않습니다.
    pub(super) fn sample(
        &mut self,
        stylist: &Stylist,
        guards: &StylesheetGuards<'_>,
        node: NodeId,
        computed: &ComputedValues,
    ) -> Option<PropertyDeclarationBlock> {
        if computed.clone_display().is_none() {
            return None;
        }
        let time = self.next.time;
        let style = without_rules(computed);
        let mut set = ElementAnimationSet::default();
        if let Some(previous) = self.previous.elements.get(&node) {
            let unfinished = previous.running.iter().filter(|item| !item.has_ended(time));
            set.transitions.extend(unfinished.cloned());
            if computed.get_ui().specifies_transitions() || !set.transitions.is_empty() {
                let snapshot_map = SnapshotMap::new();
                let context = SharedStyleContext {
                    stylist,
                    visited_styles_enabled: false,
                    options: StyleSystemOptions::default(),
                    guards: guards.clone(),
                    current_time_for_animations: time,
                    traversal_flags: TraversalFlags::empty(),
                    snapshot_map: &snapshot_map,
                    animations: Default::default(),
                    registered_speculative_painters: &NoPainters,
                };
                set.update_transitions_for_new_style(true, &context, Some(&previous.style), &style);
                set.transitions
                    .retain(|item| item.state != AnimationState::Canceled);
            }
        }
        let running = set.transitions;
        let values = running
            .iter()
            .map(|item| {
                let value = item.calculate_value(time);
                (value.id().to_owned(), value)
            })
            .collect::<AnimationValueMap>();
        self.next
            .elements
            .insert(node, ElementTransitions { style, running });
        (!values.is_empty()).then(|| PropertyDeclarationBlock::from_animation_value_map(&values))
    }
}

/// 다음 계산까지 보관할 스타일입니다. 규칙을 남기면 이미 버린 스타일시트의 선언이 함께 남습니다.
fn without_rules(computed: &ComputedValues) -> Arc<ComputedValues> {
    let mut style = computed.clone_with_flags(computed.flags, None);
    if let Some(style) = Arc::get_mut(&mut style) {
        style.rules = None;
    }
    style
}

struct NoPainters;

impl RegisteredSpeculativePainters for NoPainters {
    fn get(&self, _name: &Atom) -> Option<&dyn RegisteredSpeculativePainter> {
        None
    }
}
