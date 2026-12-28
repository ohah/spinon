use super::{ERR_LAYOUT, ERR_STALE, RuntimeGpuHost, RuntimeRendererError, lock};
use spinon_render::{RuntimeRenderSnapshot, RuntimeSurfaceGeneration};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};

// 같은 프로세스 안에서 호스트를 다시 만들어도 미처 제출하지 못한 번호를 재발급하지 않는다.
static FRAME_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub(super) struct SpinonSurfaceFrame {
    pub(super) surface_generation: u64,
    pub(super) frame_id: u64,
}

struct Reservation {
    frame: SpinonSurfaceFrame,
    sequence: u64,
    snapshot: Weak<RuntimeRenderSnapshot>,
}

#[derive(Default)]
pub(super) struct SurfaceFrames {
    last_generation: u64,
    retired_through: Option<u64>,
    attached: Option<RuntimeSurfaceGeneration>,
    pending: Option<Reservation>,
    // 이 표면에서 마지막으로 제출에 성공한 장면만 재사용할 수 있다.
    submitted: Option<u64>,
}

impl SurfaceFrames {
    pub(super) fn attach(&mut self) -> Result<(), RuntimeRendererError> {
        self.detach();
        let generation = self
            .last_generation
            .checked_add(1)
            .and_then(RuntimeSurfaceGeneration::new)
            .ok_or_else(|| RuntimeRendererError::Surface("표면 세대 번호 소진".into()))?;
        self.attached = Some(generation);
        self.last_generation = generation.get();
        Ok(())
    }

    pub(super) fn detach(&mut self) {
        self.attached = None;
        self.pending = None;
        self.submitted = None;
    }

    // 마지막 장면을 보관해도 다음 표면에 그대로 예약하지 않는다.
    pub(super) fn retire(&mut self, sequence: u64) {
        if self.attached.is_some() {
            self.retired_through = Some(sequence);
        }
        self.detach();
    }

    fn reserve(
        &mut self,
        sequence: u64,
        snapshot: &Arc<RuntimeRenderSnapshot>,
        ids: &AtomicU64,
    ) -> Result<SpinonSurfaceFrame, i32> {
        let generation = self.attached.ok_or(ERR_LAYOUT)?;
        if self.retired_through.is_some_and(|last| sequence <= last) {
            return Err(ERR_STALE);
        }
        let frame_id = ids
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| ERR_LAYOUT)?
            + 1;
        let frame = SpinonSurfaceFrame {
            surface_generation: generation.get(),
            frame_id,
        };
        // 스크롤로 위치가 바뀌면 같은 순번에서도 Arc::make_mut이 이 약한 참조를 분리한다.
        self.pending = Some(Reservation {
            frame,
            sequence,
            snapshot: Arc::downgrade(snapshot),
        });
        Ok(frame)
    }

    // 다른 프레임의 지연 호출은 현재 예약을 지우지 않는다. 즉시 그리기는 대기 예약을 대체한다.
    pub(super) fn admit(
        &mut self,
        frame: Option<SpinonSurfaceFrame>,
        sequence: u64,
        snapshot: Option<&Arc<RuntimeRenderSnapshot>>,
    ) -> Result<(), (i32, String)> {
        if let Some(frame) = frame
            && !self
                .pending
                .as_ref()
                .zip(snapshot)
                .is_some_and(|(pending, now)| {
                    pending.frame == frame
                        && pending.sequence == sequence
                        && std::ptr::eq(pending.snapshot.as_ptr(), Arc::as_ptr(now))
                })
        {
            return Err((
                ERR_STALE,
                "표면 또는 장면의 제출 예약이 만료됐습니다".into(),
            ));
        }
        self.pending = None;
        // 실제 그리기가 실패한 경우에는 직전 성공을 재사용하지 않는다.
        self.submitted = None;
        Ok(())
    }

    pub(super) fn submitted(&mut self, sequence: u64) {
        if self.attached.is_some() {
            self.submitted = Some(sequence);
        }
    }

    fn reserve_next(
        &mut self,
        scene: &super::presentation::PublishedRuntimeScene,
        scroll: bool,
        ids: &AtomicU64,
    ) -> Result<Option<SpinonSurfaceFrame>, i32> {
        // 이동으로 같은 순번의 스냅샷이 바뀌어도 presented는 해제된다.
        if scroll
            && scene.presented
            && self.submitted == Some(scene.sequence)
            && self.pending.is_none()
        {
            return Ok(None);
        }
        self.reserve(scene.sequence, &scene.snapshot, ids).map(Some)
    }
}

impl RuntimeGpuHost {
    pub(super) fn reserve_surface_frame(
        &self,
        scroll: bool,
    ) -> Result<Option<SpinonSurfaceFrame>, i32> {
        let (sequence, current) = self.presentation.lock_current();
        let mut frames = lock(&self.surface_frames);
        if frames.attached.is_none() {
            return Err(ERR_LAYOUT);
        }
        let scene = current
            .as_ref()
            .filter(|s| s.sequence == sequence)
            .ok_or(ERR_STALE)?;
        if self.presentation_sequence() != sequence {
            return Err(ERR_STALE);
        }
        frames.reserve_next(scene, scroll, &FRAME_ID)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PresentationScenes, tests::page_scene};
    use super::*;

    #[test]
    fn scrolling_replaces_the_snapshot_but_reading_position_keeps_the_frame() {
        let pages = PresentationScenes::new();
        let sequence = pages.invalidate().unwrap();
        assert!(pages.publish(sequence, page_scene([301., 200.], [true; 2])));
        let ids = AtomicU64::new(0);
        let mut frames = SurfaceFrames::default();
        frames.attach().unwrap();
        let reserve = |frames: &mut SurfaceFrames| {
            let (now, scene) = pages.lock_current();
            assert_eq!(now, sequence);
            let snapshot = &scene.as_ref().unwrap().snapshot;
            let frame = frames.reserve(sequence, snapshot, &ids).unwrap();
            assert_eq!(Arc::strong_count(snapshot), 1);
            frame
        };
        let admit = |frames: &mut SurfaceFrames, frame| {
            let (now, scene) = pages.lock_current();
            assert_eq!(now, sequence);
            frames.admit(Some(frame), now, Some(&scene.as_ref().unwrap().snapshot))
        };
        let same = reserve(&mut frames);
        assert_eq!(pages.scroll_by(0, [0, 0]).unwrap().y, 0);
        admit(&mut frames, same).unwrap();
        let old = reserve(&mut frames);
        assert_eq!(pages.scroll_by(0, [0, 10]).unwrap().y, 10);
        assert_eq!(admit(&mut frames, old).unwrap_err().0, ERR_STALE);
        let fresh = reserve(&mut frames);
        admit(&mut frames, fresh).unwrap();
    }

    #[test]
    fn recreation_and_replacement_refuse_previous_frames_before_draw() {
        let scene = Arc::new(page_scene([301., 200.], [true; 2]));
        let ids = AtomicU64::new(0);
        let mut frames = SurfaceFrames::default();
        assert_eq!(frames.reserve(8, &scene, &ids), Err(ERR_LAYOUT));
        frames.attach().unwrap();
        let first = frames.reserve(8, &scene, &ids).unwrap();
        frames.detach();
        assert_eq!(
            frames.admit(Some(first), 8, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
        frames.attach().unwrap();
        let skipped = frames.reserve(8, &scene, &ids).unwrap();
        let current = frames.reserve(8, &scene, &ids).unwrap();
        assert_eq!(current.surface_generation, first.surface_generation + 1);
        assert!(skipped.frame_id < current.frame_id);
        for old in [
            first,
            skipped,
            SpinonSurfaceFrame {
                surface_generation: 1,
                ..current
            },
        ] {
            assert_eq!(
                frames.admit(Some(old), 8, Some(&scene)).unwrap_err().0,
                ERR_STALE
            );
        }
        frames.admit(Some(current), 8, Some(&scene)).unwrap();
        assert_eq!(
            frames.admit(Some(current), 8, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
    }

    #[test]
    fn sessions_and_scene_changes_do_not_share_admission() {
        let scene = Arc::new(page_scene([301., 200.], [true; 2]));
        let ids = AtomicU64::new(0);
        let mut a = SurfaceFrames::default();
        let mut b = SurfaceFrames::default();
        a.attach().unwrap();
        b.attach().unwrap();
        let first = a.reserve(5, &scene, &ids).unwrap();
        let second = b.reserve(5, &scene, &ids).unwrap();
        assert_eq!(
            a.admit(Some(second), 5, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
        assert_eq!(
            a.admit(Some(first), 6, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
        b.admit(Some(second), 5, Some(&scene)).unwrap();
        let replaced = a.reserve(6, &scene, &ids).unwrap();
        a.admit(None, 6, Some(&scene)).unwrap();
        assert_eq!(
            a.admit(Some(replaced), 6, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
    }

    #[test]
    fn old_scene_needs_republication_even_if_the_document_is_unchanged() {
        let scene = Arc::new(page_scene([301., 200.], [true; 2]));
        let ids = AtomicU64::new(0);
        let mut frames = SurfaceFrames::default();
        frames.attach().unwrap();
        let first = frames.reserve(2, &scene, &ids).unwrap();
        frames.retire(2);
        frames.attach().unwrap();
        assert_eq!(frames.reserve(2, &scene, &ids), Err(ERR_STALE));
        let fresh = frames.reserve(3, &scene, &ids).unwrap();
        assert_eq!(fresh.frame_id, first.frame_id + 1);
        assert_eq!(
            frames.admit(Some(first), 3, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
        frames.admit(Some(fresh), 3, Some(&scene)).unwrap();
    }

    #[test]
    fn scrolling_only_reuses_successfully_submitted_frames_on_the_same_surface() {
        let pages = PresentationScenes::new();
        let sequence = pages.invalidate().unwrap();
        assert!(pages.publish(sequence, page_scene([301., 200.], [true; 2])));
        let ids = AtomicU64::new(0);
        let mut frames = SurfaceFrames::default();
        frames.attach().unwrap();
        let reserve = |frames: &mut SurfaceFrames, scroll| {
            let (_, scene) = pages.lock_current();
            frames.reserve_next(scene.as_ref().unwrap(), scroll, &ids)
        };
        let draw = |frames: &mut SurfaceFrames, frame, success| {
            let (sequence, mut current) = pages.lock_current();
            let scene = current.as_mut().unwrap();
            frames.admit(Some(frame), sequence, Some(&scene.snapshot))?;
            if success {
                scene.presented = true;
                frames.submitted(sequence);
            }
            Ok::<_, (i32, String)>(())
        };
        let first = reserve(&mut frames, true).unwrap().unwrap();
        draw(&mut frames, first, true).unwrap();
        for _ in 0..100 {
            assert_eq!(pages.scroll_by(0, [0, -17]).unwrap().y, 0);
            assert_eq!(reserve(&mut frames, true), Ok(None));
        }
        assert_eq!(ids.load(Ordering::Relaxed), 1);
        assert_eq!(pages.scroll_by(0, [0, 1]).unwrap().y, 1);
        let moved = reserve(&mut frames, true).unwrap().unwrap();
        draw(&mut frames, moved, true).unwrap();
        assert_eq!(reserve(&mut frames, true), Ok(None));
        let explicit = reserve(&mut frames, false).unwrap().unwrap();
        let pending = reserve(&mut frames, true).unwrap().unwrap();
        assert_eq!(draw(&mut frames, explicit, true).unwrap_err().0, ERR_STALE);
        // 위의 늦은 제출이 새 예약을 없애지 않는다. 실제 제출이 실패하면 재시도한다.
        draw(&mut frames, pending, false).unwrap();
        let retry = reserve(&mut frames, true).unwrap().unwrap();
        draw(&mut frames, retry, true).unwrap();
        frames.detach();
        assert_eq!(reserve(&mut frames, true), Err(ERR_LAYOUT));
        frames.attach().unwrap();
        let fresh = reserve(&mut frames, true).unwrap().unwrap();
        assert_ne!(fresh.surface_generation, retry.surface_generation);
        draw(&mut frames, fresh, true).unwrap();
        // 동기화가 같은 위치에서 새 문서를 발행해도 제출한다.
        let sequence = pages.invalidate().unwrap();
        assert!(pages.publish(sequence, page_scene([301., 200.], [true; 2])));
        let next = reserve(&mut frames, true).unwrap().unwrap();
        draw(&mut frames, next, true).unwrap();
        assert_eq!(reserve(&mut frames, true), Ok(None));
    }

    #[test]
    fn exhausted_counters_never_wrap() {
        let mut frames = SurfaceFrames {
            last_generation: u64::MAX - 1,
            ..Default::default()
        };
        frames.attach().unwrap();
        let scene = Arc::new(page_scene([301., 200.], [true; 2]));
        let ids = AtomicU64::new(u64::MAX - 1);
        let frame = frames.reserve(1, &scene, &ids).unwrap();
        assert_eq!(frame.frame_id, u64::MAX);
        assert_eq!(frames.reserve(1, &scene, &ids), Err(ERR_LAYOUT));
        assert!(frames.attach().is_err());
        assert_eq!(
            frames.admit(Some(frame), 1, Some(&scene)).unwrap_err().0,
            ERR_STALE
        );
        assert!(frames.attached.is_none());
    }
}
