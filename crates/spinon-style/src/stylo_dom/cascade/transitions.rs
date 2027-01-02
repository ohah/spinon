//! 계산값이 바뀐 요소의 전환을 시작하고, 정한 시각의 값을 스타일에 넣습니다.
//!
//! 시작과 취소, 되돌리기는 [CSS Transitions의 규칙](https://drafts.csswg.org/css-transitions/#starting)을 구현한
//! Stylo에 맡깁니다. 여기서는 요소마다 직전의 스타일을 보관하고, 진행 중인 값을 캐스케이드의 전환 단계에 넣을 선언으로
//! 바꿉니다. `em`으로 적은 길이와 상속한 값은 그 단계에서 함께 다시 계산됩니다.

use std::{collections::BTreeMap, fmt, mem};

use spinon_core::{GeneratedPlace, NodeId};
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
    /// 몇 번째 계산인지 나타냅니다. 먼저 시작한 전환의 이벤트를 먼저 보냅니다.
    generation: u64,
    elements: BTreeMap<NodeId, ElementTransitions>,
    events: Vec<(EventOrder, TransitionEvent)>,
}

struct ElementTransitions {
    /// 문서에서 몇 번째로 계산한 요소인지 나타냅니다.
    order: usize,
    /// 전환을 넣기 전의 스타일입니다. 다음 계산에서 값이 바뀌었는지 견줍니다.
    style: Arc<ComputedValues>,
    running: Vec<Running>,
}

/// 진행 중인 전환과 그것이 시작한 계산의 번호입니다.
struct Running {
    generation: u64,
    transition: Transition,
}

/// 전환 이벤트의 종류입니다. 같은 전환의 이벤트는 이 순서로 보냅니다.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TransitionEventKind {
    Run,
    Start,
    End,
    Cancel,
}

/// 전환의 단계가 바뀌었음을 문서에 알리는 이벤트입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitionEvent {
    pub kind: TransitionEventKind,
    pub element: NodeId,
    /// 요소에 덧붙인 상자의 전환이면 그 자리입니다.
    pub place: Option<GeneratedPlace>,
    /// 물리적인 개별 속성의 이름입니다.
    pub property: String,
    /// 지연을 뺀 경과 시간(초)입니다.
    pub elapsed: f64,
}

/// 한 번에 보낼 이벤트의 순서입니다.
///
/// 시각이 흘러 생긴 이벤트는 예정한 시각대로 먼저 보내고, 스타일이 바뀌어 생긴 취소와 시작을 그다음에 보냅니다. 같으면
/// [합성 순서](https://drafts.csswg.org/css-transitions-2/#animation-composite-order)를 따릅니다.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct EventOrder {
    cause: EventCause,
    /// 나노초입니다.
    time: i64,
    element: usize,
    generation: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum EventCause {
    Time,
    Canceled,
    Started,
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
        let elements = self.elements.values();
        elements.flat_map(|element| element.running.iter().map(|item| &item.transition))
    }

    /// 직전 화면과 이 화면 사이에 생긴 이벤트를 보낼 순서대로 꺼냅니다. 화면을 내보낸 뒤에만 보내야 합니다.
    pub fn take_events(&mut self) -> Vec<TransitionEvent> {
        let mut events = mem::take(&mut self.events);
        events.sort_by(|(left, a), (right, b)| {
            left.cmp(right)
                .then_with(|| a.property.cmp(&b.property))
                .then_with(|| a.kind.cmp(&b.kind))
        });
        events.into_iter().map(|(_, event)| event).collect()
    }

    fn push(
        &mut self,
        kind: TransitionEventKind,
        node: NodeId,
        item: &Running,
        element: usize,
        cause: EventCause,
    ) {
        let Running {
            generation,
            transition,
        } = item;
        let created = transition.start_time - transition.delay;
        let delay = to_microseconds(transition.delay);
        let duration = to_microseconds(transition.property_animation.duration);
        // 음수 지연은 그만큼 지난 것으로 센다.
        let started = (0.0 - delay).clamp(0.0, duration);
        let (time, elapsed) = match kind {
            TransitionEventKind::Run => (self.time, started),
            TransitionEventKind::Start => (created + delay, started),
            TransitionEventKind::End => (created + delay + duration, duration),
            TransitionEventKind::Cancel => {
                let elapsed = (self.time - transition.start_time).clamp(0.0, duration);
                (self.time, to_microseconds(elapsed))
            }
        };
        // 스타일이 바뀌어 생긴 이벤트는 모두 이 화면의 시각에 생겼다.
        let time = if cause == EventCause::Time {
            time
        } else {
            self.time
        };
        let order = EventOrder {
            cause,
            time: (time * 1e9).round() as i64,
            element,
            generation: *generation,
        };
        let event = TransitionEvent {
            kind,
            element: node.originating_element(),
            place: GeneratedPlace::of(node),
            property: transition
                .property_animation
                .property_id()
                .name()
                .into_owned(),
            elapsed,
        };
        self.events.push((order, event));
    }

    /// 직전 화면에서 이어 온 전환이 그사이에 지난 단계를 알립니다. 아직 끝나지 않았으면 `true`입니다.
    fn pass_time(&mut self, node: NodeId, item: &Running, element: usize, previous: f64) -> bool {
        let start = item.transition.start_time;
        if (previous < start) && (start <= self.time) {
            self.push(
                TransitionEventKind::Start,
                node,
                item,
                element,
                EventCause::Time,
            );
        }
        let has_ended = item.transition.has_ended(self.time);
        if has_ended {
            self.push(
                TransitionEventKind::End,
                node,
                item,
                element,
                EventCause::Time,
            );
        }
        !has_ended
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
            generation: previous.generation + 1,
            ..StyleTransitions::default()
        };
        Self { previous, next }
    }

    /// 지웠거나 더는 그리지 않는 요소의 전환을 취소합니다.
    pub(super) fn finish(previous: &StyleTransitions, next: &mut StyleTransitions) {
        for (node, element) in &previous.elements {
            if next.elements.contains_key(node) {
                continue;
            }
            for item in &element.running {
                if next.pass_time(*node, item, element.order, previous.time) {
                    next.push(
                        TransitionEventKind::Cancel,
                        *node,
                        item,
                        element.order,
                        EventCause::Canceled,
                    );
                }
            }
        }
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
        let order = self.next.elements.len();
        let style = without_rules(computed);
        let mut set = ElementAnimationSet::default();
        let mut running = Vec::new();
        if let Some(previous) = self.previous.elements.get(&node) {
            let mut unfinished = Vec::new();
            for item in &previous.running {
                if (self.next).pass_time(node, item, previous.order, self.previous.time) {
                    unfinished.push(item);
                }
            }
            let kept = unfinished.iter().map(|item| item.transition.clone());
            set.transitions.extend(kept);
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
            }
            // Stylo는 이어 온 전환의 자리를 그대로 두고 새 전환을 뒤에 붙인다.
            for (index, transition) in set.transitions.into_iter().enumerate() {
                let earlier = unfinished.get(index);
                let generation = earlier.map_or(self.next.generation, |item| item.generation);
                let is_canceled = transition.state == AnimationState::Canceled;
                if earlier.is_none() && is_canceled {
                    // 이 계산에서 만들었다가 바로 바꾼 전환은 시작한 적이 없다.
                    continue;
                }
                let item = Running {
                    generation,
                    transition,
                };
                let push = |next: &mut StyleTransitions, kind, order, cause| {
                    next.push(kind, node, &item, order, cause);
                };
                if earlier.is_none() {
                    push(
                        self.next,
                        TransitionEventKind::Run,
                        order,
                        EventCause::Started,
                    );
                    if item.transition.start_time <= time {
                        push(
                            self.next,
                            TransitionEventKind::Start,
                            order,
                            EventCause::Started,
                        );
                    }
                } else if is_canceled {
                    push(
                        self.next,
                        TransitionEventKind::Cancel,
                        previous.order,
                        EventCause::Canceled,
                    );
                    continue;
                }
                running.push(item);
            }
        }
        let values = running
            .iter()
            .map(|item| {
                let value = item.transition.calculate_value(time);
                (value.id().to_owned(), value)
            })
            .collect::<AnimationValueMap>();
        let element = ElementTransitions {
            order,
            style,
            running,
        };
        self.next.elements.insert(node, element);
        (!values.is_empty()).then(|| PropertyDeclarationBlock::from_animation_value_map(&values))
    }
}

/// 엔진은 초를 f32로 읽습니다. `.2s`가 0.20000000298이 되지 않고, `.3s`와 지연 `.1s` 뒤의 `.2s`가 함께 끝나도록
/// 마이크로초까지만 남깁니다.
fn to_microseconds(seconds: f64) -> f64 {
    (seconds * 1e6).round() / 1e6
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
