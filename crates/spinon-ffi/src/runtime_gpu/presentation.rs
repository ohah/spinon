use spinon_core::NodeId;
use spinon_render::{
    RuntimeCursor, RuntimeRenderSnapshot, RuntimeScrollState, RuntimeScrollTarget,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::lock;

pub(super) struct PublishedRuntimeScene {
    pub(super) sequence: u64,
    pub(super) presented: bool,
    pub(super) snapshot: Arc<RuntimeRenderSnapshot>,
}

/// 스크롤하는 대상의 자리와 움직일 수 있는 끝(기기의 픽셀)입니다. 사용자가 움직일 수 없는 축의 끝은 지금 자리입니다.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpinonScroll {
    /// 0이면 문서이고, 아니면 문서 안의 스크롤 상자입니다.
    pub target: u64,
    pub x: i32,
    pub y: i32,
    pub start_x: i32,
    pub start_y: i32,
    pub end_x: i32,
    pub end_y: i32,
}

impl SpinonScroll {
    fn new(target: RuntimeScrollTarget, state: RuntimeScrollState) -> Self {
        let ([x, y], [start_x, start_y], [end_x, end_y]) = (state.at, state.start, state.end);
        Self {
            target: match target {
                RuntimeScrollTarget::Page => 0,
                RuntimeScrollTarget::Box(node) => node.get(),
            },
            x,
            y,
            start_x,
            start_y,
            end_x,
            end_y,
        }
    }
}

pub(super) struct PresentationScenes {
    sequence: AtomicU64,
    scene: Mutex<Option<PublishedRuntimeScene>>,
    /// 마지막으로 표면에 제출한 장면입니다. 그리는 동안에도 JS가 읽도록 따로 잠급니다.
    shown: Mutex<Option<Arc<RuntimeRenderSnapshot>>>,
    present_commit: Mutex<()>,
}

impl PresentationScenes {
    pub(super) fn new() -> Self {
        Self {
            sequence: AtomicU64::new(0),
            scene: Mutex::new(None),
            shown: Mutex::new(None),
            present_commit: Mutex::new(()),
        }
    }

    pub(super) fn invalidate(&self) -> Result<u64, String> {
        // 무효화와 표면 표시를 직렬화한다. 표시가 먼저 잠그면 완료를 기다리고,
        // 무효화가 먼저 잠그면 표시 측에서 새 순번을 확인해 이전 프레임을 버린다.
        let _present_commit = lock(&self.present_commit);
        self.sequence
            .try_update(Ordering::AcqRel, Ordering::Acquire, |value| {
                value.checked_add(1)
            })
            .map(|value| value + 1)
            .map_err(|_| "화면 presentation sequence 값이 소진됐습니다".to_owned())
    }

    pub(super) fn present_if_current(&self, sequence: u64, present: impl FnOnce()) -> bool {
        let _present_commit = lock(&self.present_commit);
        if self.sequence() != sequence {
            return false;
        }
        present();
        true
    }

    #[cfg(test)]
    pub(super) fn present_commit_gate_is_held_for_test(&self) -> bool {
        matches!(
            self.present_commit.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }

    pub(super) fn sequence(&self) -> u64 {
        self.sequence.load(Ordering::Acquire)
    }

    pub(super) fn publish(&self, sequence: u64, snapshot: RuntimeRenderSnapshot) -> bool {
        self.publish_inner(sequence, snapshot, || {})
    }

    #[cfg(test)]
    pub(super) fn publish_with_interleaved_action_for_test(
        &self,
        sequence: u64,
        snapshot: RuntimeRenderSnapshot,
        before_final_check: impl FnOnce(),
    ) -> bool {
        self.publish_inner(sequence, snapshot, before_final_check)
    }

    fn publish_inner(
        &self,
        sequence: u64,
        mut snapshot: RuntimeRenderSnapshot,
        before_final_check: impl FnOnce(),
    ) -> bool {
        let mut scene = lock(&self.scene);
        if self.sequence() != sequence {
            return false;
        }
        let previous = scene.take();
        // 문서가 바뀌어도 읽던 자리에 머문다. 문서가 짧아졌으면 새 끝에서 멈춘다.
        if let Some(previous) = &previous {
            snapshot.keep_scroll_from(&previous.snapshot);
        }
        *scene = Some(PublishedRuntimeScene {
            sequence,
            presented: false,
            snapshot: Arc::new(snapshot),
        });
        before_final_check();
        // `scene` 잠금이 중간 후보를 가립니다. 그 사이 새 요청이 오면 후보를 되돌립니다.
        if self.sequence() != sequence {
            *scene = previous;
            return false;
        }
        true
    }

    /// 화면의 점(기기의 픽셀)에서 내용을 `delta`만큼 왼쪽과 위로 옮기려고 할 때 움직일 대상을 찾습니다. 장면이 없으면
    /// `None`입니다.
    pub(super) fn scroll_target_at(
        &self,
        point: [f32; 2],
        delta: [i32; 2],
    ) -> Option<SpinonScroll> {
        let scene = lock(&self.scene);
        let snapshot = &scene.as_ref()?.snapshot;
        let [x, y] = css_point(snapshot, point);
        let target = snapshot.scroll_target_at(x, y, delta);
        let state = snapshot.scroll_state_on_screen(target).unwrap_or_default();
        Some(SpinonScroll::new(target, state))
    }

    /// 화면의 점(기기의 픽셀)에 마우스 포인터가 있을 때의 모양입니다.
    pub(super) fn cursor_at(&self, point: [f32; 2]) -> RuntimeCursor {
        let scene = lock(&self.scene);
        let snapshot = scene.as_ref().map(|scene| &scene.snapshot);
        let cursor = snapshot.map(|snapshot| {
            let [x, y] = css_point(snapshot, point);
            snapshot.cursor_at(x, y)
        });
        cursor.unwrap_or_default()
    }

    /// 사용자가 끈 만큼 대상을 옮기고 옮긴 뒤의 자리를 돌려줍니다. 상자가 문서에서 없어졌으면 문서의 자리를 돌려주고
    /// 아무것도 옮기지 않습니다. 장면이 없으면 `None`입니다.
    pub(super) fn scroll_by(&self, target: u64, delta: [i32; 2]) -> Option<SpinonScroll> {
        let mut scene = lock(&self.scene);
        let published = scene.as_mut()?;
        let snapshot = &mut published.snapshot;
        let mut target =
            NodeId::new(target).map_or(RuntimeScrollTarget::Page, RuntimeScrollTarget::Box);
        let state = match snapshot.scroll_state_on_screen(target) {
            // 자리만 읽을 때는 장면을 복사하지 않는다.
            Some(state) if state.moved(delta) == state.at => state,
            Some(_) => {
                published.presented = false;
                Arc::make_mut(snapshot).drag(target, delta)?
            }
            None => {
                target = RuntimeScrollTarget::Page;
                snapshot.scroll_state(target).unwrap_or_default()
            }
        };
        Some(SpinonScroll::new(target, state))
    }

    pub(super) fn take_edit(&self, node: NodeId) -> Option<(u64, spinon_render::RuntimeRenderKey)> {
        self.take_control(node, None)
    }

    pub(super) fn take_control(
        &self,
        node: NodeId,
        expected: Option<u64>,
    ) -> Option<(u64, spinon_render::RuntimeRenderKey)> {
        let scene = lock(&self.scene);
        let _commit = lock(&self.present_commit);
        let current = scene
            .as_ref()
            .filter(|s| s.presented && s.sequence == self.sequence())?;
        if expected.is_some_and(|sequence| sequence != current.sequence)
            || !current.snapshot.boxes().iter().any(|b| b.node_id() == node)
        {
            return None;
        }
        let next = current.sequence.checked_add(1)?;
        self.sequence.store(next, Ordering::Release);
        Some((next, current.snapshot.key()))
    }

    /// 실제로 제출한 장면에서만 한 번 대상을 고른다. 좌표 조회와 순번 교체 사이에 다른 갱신을 허용하지 않는다.
    pub(super) fn take_tap(
        &self,
        point: [f32; 2],
    ) -> Result<(u64, spinon_render::RuntimeRenderKey, Option<NodeId>), &'static str> {
        let scene = lock(&self.scene);
        let _commit = lock(&self.present_commit);
        let current = scene
            .as_ref()
            .filter(|s| s.presented && s.sequence == self.sequence())
            .ok_or("현재 화면에 제출한 장면이 없습니다")?;
        let snapshot = &current.snapshot;
        let [x, y] = css_point(snapshot, point);
        let node = snapshot.hit_test_element(x, y);
        let next = current
            .sequence
            .checked_add(1)
            .ok_or("화면 순번이 소진됐습니다")?;
        self.sequence.store(next, Ordering::Release);
        Ok((next, snapshot.key(), node))
    }

    /// 표면에 제출했거나 표면이 사라진 장면을 JS의 조회에 알립니다.
    pub(super) fn set_shown(&self, snapshot: Option<&Arc<RuntimeRenderSnapshot>>) {
        *lock(&self.shown) = snapshot.cloned();
    }

    // 다음 장면을 준비하거나 그리는 동안에는 화면에 남아 있는 장면을 읽는다. 문서나 환경이 바뀌었는지는 읽는 쪽에서 장면의
    // 번호로 확인한다.
    pub(super) fn current_for_dom(&self) -> Option<Arc<RuntimeRenderSnapshot>> {
        lock(&self.shown).clone()
    }

    pub(super) fn lock_current(&self) -> (u64, MutexGuard<'_, Option<PublishedRuntimeScene>>) {
        let sequence = self.sequence();
        let scene = lock(&self.scene);
        (sequence, scene)
    }
}

/// 기기의 픽셀로 잰 점을 화면의 CSS 좌표로 바꿉니다.
pub(super) fn css_point(snapshot: &RuntimeRenderSnapshot, point: [f32; 2]) -> [f32; 2] {
    let transform = snapshot.page_scale_transform();
    let scale = transform.map_or(1.0, |transform| transform.physical_scale());
    point.map(|px| px / scale)
}
