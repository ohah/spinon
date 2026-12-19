use spinon_render::RuntimeRenderSnapshot;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use super::lock;

pub(super) struct PublishedRuntimeScene {
    pub(super) sequence: u64,
    pub(super) snapshot: Arc<RuntimeRenderSnapshot>,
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
        snapshot: RuntimeRenderSnapshot,
        before_final_check: impl FnOnce(),
    ) -> bool {
        let mut scene = lock(&self.scene);
        if self.sequence() != sequence {
            return false;
        }
        let previous = scene.take();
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

    pub(super) fn lock_current(&self) -> (u64, MutexGuard<'_, Option<PublishedRuntimeScene>>) {
        let sequence = self.sequence();
        let scene = lock(&self.scene);
        (sequence, scene)
    }
}
