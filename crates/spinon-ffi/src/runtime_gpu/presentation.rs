use spinon_render::RuntimeRenderSnapshot;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::lock;

pub(super) struct PublishedRuntimeScene {
    pub(super) sequence: u64,
    pub(super) snapshot: Arc<RuntimeRenderSnapshot>,
}

/// 문서를 스크롤한 자리와 끝(기기의 픽셀)입니다. 사용자가 스크롤할 수 없는 축의 끝은 0입니다.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpinonPageScroll {
    pub x: i32,
    pub y: i32,
    pub limit_x: i32,
    pub limit_y: i32,
}

pub(super) struct PresentationScenes {
    sequence: AtomicU64,
    scene: Mutex<Option<PublishedRuntimeScene>>,
    present_commit: Mutex<()>,
}

impl PresentationScenes {
    pub(super) fn new() -> Self {
        Self {
            sequence: AtomicU64::new(0),
            scene: Mutex::new(None),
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
            snapshot.set_page_scroll_px(previous.snapshot.page_scroll_px());
        }
        *scene = Some(PublishedRuntimeScene {
            sequence,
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

    /// 사용자가 끈 만큼 문서를 옮기고 옮긴 뒤의 자리를 돌려줍니다. 장면이 없으면 `None`입니다.
    pub(super) fn scroll_page_by(&self, delta: [i32; 2]) -> Option<SpinonPageScroll> {
        let mut scene = lock(&self.scene);
        let snapshot = &mut scene.as_mut()?.snapshot;
        let end = snapshot.page_scroll_limit_px();
        let is_scrollable = snapshot
            .page()
            .map(spinon_render::RuntimePage::is_scrollable);
        let limit = [0, 1].map(|axis| match is_scrollable {
            Some(is_scrollable) if is_scrollable[axis] => end[axis],
            _ => 0,
        });
        let before = snapshot.page_scroll_px();
        let after = [0, 1].map(|axis| match limit[axis] {
            0 => before[axis],
            limit => before[axis].saturating_add(delta[axis]).clamp(0, limit),
        });
        if after != before {
            Arc::make_mut(snapshot).set_page_scroll_px(after);
        }
        Some(SpinonPageScroll {
            x: after[0],
            y: after[1],
            limit_x: limit[0],
            limit_y: limit[1],
        })
    }

    pub(super) fn lock_current(&self) -> (u64, MutexGuard<'_, Option<PublishedRuntimeScene>>) {
        let sequence = self.sequence();
        let scene = lock(&self.scene);
        (sequence, scene)
    }
}
