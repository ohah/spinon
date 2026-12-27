// S05.2 시험 앱 전용이다. 모든 접근은 한 작업자에서 직렬화한다.
use spinon_core::{EnvironmentRevision, HostDocumentSnapshot, HostNodeHandle, StyleRevision};
use spinon_render::{
    CssRect, CssSize, OpaqueCssSrgb, RuntimeButtonInputError, RuntimeConfirmedFrameRegistry,
    RuntimePaint, RuntimePresentationToken, RuntimeRenderBox, RuntimeRenderKey,
    RuntimeRenderSnapshot, RuntimeSurfaceGeneration,
};
use spinon_runtime::{RuntimeSession, TaskPriority};
use std::ffi::{CStr, c_char};
use std::sync::Arc;
use std::time::{Duration, Instant};

const INVALID: i32 = -1;
const RUNTIME: i32 = -2;
const DRAW: i32 = -3;
const STALE: i32 = 2;
const MISSING: i32 = 1;
const COLOR: u32 = 0x84f4c2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpinonS05Frame {
    surface: u64,
    frame: u64,
    document: u64,
    render: u64,
    node: u64,
    sequence: u64,
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    rgb: u32,
    value: u32,
}

pub struct SpinonS05Counter {
    session: RuntimeSession,
    registry: RuntimeConfirmedFrameRegistry,
    pending: Option<RuntimePresentationToken>,
    last: Option<SpinonS05Frame>,
    pressed: Option<u64>,
    failed: bool,
}

impl SpinonS05Counter {
    fn open(source: &str) -> Option<Self> {
        let (session, _) = RuntimeSession::new().ok()?;
        let registry = session
            .create_button_registry(RuntimeSurfaceGeneration::new(1)?, 1)
            .ok()?;
        for script in [source, "example.counter(); /* S05_COUNTER_APP_FIXTURE */"] {
            let result = session.eval(script, TaskPriority::Background);
            if result.status != 0 || result.report.contains("timer_failures=") {
                return None;
            }
        }
        Some(Self {
            session,
            registry,
            pending: None,
            last: None,
            pressed: None,
            failed: false,
        })
    }

    // React의 상태 갱신이 예약될 수 있다. 이전 문서를 새 프레임으로 제출하지 않는다.
    fn snapshot(&self, after: u64) -> Result<(HostDocumentSnapshot, HostNodeHandle, u32), i32> {
        let start = Instant::now();
        loop {
            let doc = self
                .session
                .snapshot_document_for_runtime_fixture()
                .map_err(|_| RUNTIME)?;
            if doc.render_tree_revision().get() > after {
                let mut children = doc.root_children();
                let node = children.next().ok_or(DRAW)?;
                if children.next().is_some() {
                    return Err(DRAW);
                }
                drop(children);
                let text = doc.text_content(node).ok_or(DRAW)?.to_string_lossy();
                let value = text.parse::<u32>().map_err(|_| DRAW)?;
                if value > 999 || text != value.to_string() {
                    return Err(DRAW);
                }
                // GPU 제출 전 동일한 Rust 트리를 읽는 JS DOM의 결과도 대조한다.
                let verify = format!(
                    "if (document.documentElement?.textContent !== '{value}') throw Error('S05_COUNTER_DOM')"
                );
                let result = self.session.eval(&verify, TaskPriority::Background);
                if result.status != 0 || result.report.contains("timer_failures=") {
                    return Err(RUNTIME);
                }
                return Ok((doc, node, value));
            }
            if start.elapsed() >= Duration::from_secs(5) {
                return Err(RUNTIME);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn draw(
        &mut self,
        width: u32,
        height: u32,
        after: u64,
        sequence: u64,
    ) -> Result<SpinonS05Frame, i32> {
        let (doc, node, value) = self.snapshot(after)?;
        let key = RuntimeRenderKey::new(
            doc.generation(),
            doc.document_revision(),
            doc.render_tree_revision(),
            StyleRevision::INITIAL,
            EnvironmentRevision::INITIAL,
        );
        let unit = width.min(height) / 100;
        let (w, h) = (76 * unit, 40 * unit);
        let (x, y) = ((width - w) / 2, (height - h) / 2);
        let paint = RuntimePaint::Opaque(OpaqueCssSrgb::new(
            (COLOR >> 16) as u8,
            (COLOR >> 8) as u8,
            COLOR as u8,
        ));
        let bounds = CssRect::new(x as f32, y as f32, w as f32, h as f32).map_err(|_| DRAW)?;
        let item = RuntimeRenderBox::new(node.id(), bounds, paint, 0);
        let viewport = CssSize::new(width as f32, height as f32).map_err(|_| DRAW)?;
        let snapshot = RuntimeRenderSnapshot::new(key, viewport, vec![item])
            .map_err(|_| DRAW)?
            .with_page_scale_transform(1., 1.)
            .map_err(|_| DRAW)?;
        let token = self
            .registry
            .submit_button(Arc::new(snapshot), &doc, node, [0., 0.])
            .map_err(|_| DRAW)?;
        let frame = SpinonS05Frame {
            surface: token.surface_generation().get(),
            frame: token.frame_id().get(),
            document: key.document_revision().get(),
            render: key.render_tree_revision().get(),
            node: node.id().get(),
            sequence,
            width,
            height,
            x,
            y,
            w,
            h,
            rgb: COLOR,
            value,
        };
        // 화면 확인 표식은 세대와 프레임에 16비트씩 쓴다. 넘치면 재사용하지 않는다.
        if frame.surface > 65535 || frame.frame > 65535 {
            return Err(DRAW);
        }
        self.pressed = None;
        self.pending = Some(token);
        self.last = Some(frame);
        Ok(frame)
    }

    fn surface(&mut self, width: u32, height: u32) -> Result<SpinonS05Frame, i32> {
        if self.failed || !(200..=16384).contains(&width) || !(200..=16384).contains(&height) {
            return Err(INVALID);
        }
        if let Some(last) = self.last {
            let next = RuntimeSurfaceGeneration::new(last.surface + 1).ok_or(DRAW)?;
            self.registry
                .advance_surface_generation(next)
                .map_err(|_| DRAW)?;
            self.pending = None;
        }
        self.draw(width, height, 0, 0)
    }

    fn confirm(&mut self, surface: u64, frame: u64) -> Result<(), i32> {
        let token = self.pending.as_ref().ok_or(STALE)?;
        if self.failed
            || token.surface_generation().get() != surface
            || token.frame_id().get() != frame
        {
            return Err(STALE);
        }
        self.registry.confirm_presented(token).map_err(|_| STALE)?;
        self.pending = None;
        Ok(())
    }

    fn press(&mut self, id: u64) -> i32 {
        self.pressed = None;
        if self.failed || self.pending.is_some() || self.last.map(|f| f.frame) != Some(id) {
            return STALE;
        }
        self.pressed = Some(id);
        0
    }

    fn tap(&mut self, id: u64, x: f32, y: f32) -> Result<SpinonS05Frame, i32> {
        let last = self.last.ok_or(STALE)?;
        // 미확인 상태에서 시작된 입력은 떼기 전에 확인이 도착해도 복구하지 않는다.
        if self.pressed.take() != Some(id)
            || self.failed
            || self.pending.is_some()
            || id != last.frame
        {
            return Err(STALE);
        }
        if !x.is_finite() || !y.is_finite() {
            return Err(INVALID);
        }
        let click = self
            .registry
            .select_button(self.registry.surface_generation(), [x, y])
            .map_err(|e| match e {
                RuntimeButtonInputError::OutsideViewport | RuntimeButtonInputError::HitMiss => {
                    MISSING
                }
                _ => STALE,
            })?;
        if click.token().frame_id().get() != id {
            return Err(STALE);
        }
        let sequence = click.sequence().get();
        let receiver = self
            .session
            .try_dispatch_button(click)
            .map_err(|_| RUNTIME)?;
        // JS에 전달한 뒤에는 응답이 불확실해도 같은 탭을 재시도하지 않는다.
        self.failed = true;
        let reply = receiver
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| RUNTIME)?;
        if reply.sequence.get() != sequence || reply.frame_id.get() != id || reply.result.is_err() {
            return Err(RUNTIME);
        }
        let result = self.draw(last.width, last.height, last.render, sequence)?;
        self.failed = false;
        Ok(result)
    }
}

// source는 호출 동안 유효한 NUL 종료 UTF-8이다. 반환값의 소유권은 직렬 작업자에게 간다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_new(source: *const c_char) -> *mut SpinonS05Counter {
    if source.is_null() {
        return std::ptr::null_mut();
    }
    unsafe { CStr::from_ptr(source) }
        .to_str()
        .ok()
        .and_then(SpinonS05Counter::open)
        .map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(s)))
}

// 나머지 함수는 new에서 받은 살아 있는 포인터와 독립적인 출력 메모리만 받는다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_surface(
    state: *mut SpinonS05Counter,
    width: u32,
    height: u32,
    out: *mut SpinonS05Frame,
) -> i32 {
    let Some(state) = (unsafe { state.as_mut() }) else {
        return INVALID;
    };
    if out.is_null() {
        return INVALID;
    }
    match state.surface(width, height) {
        Ok(frame) => {
            unsafe { out.write(frame) };
            0
        }
        Err(e) => {
            if e != INVALID {
                state.failed = true;
            }
            e
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_confirm(
    state: *mut SpinonS05Counter,
    surface: u64,
    frame: u64,
) -> i32 {
    let Some(state) = (unsafe { state.as_mut() }) else {
        return INVALID;
    };
    state.confirm(surface, frame).map_or_else(|e| e, |_| 0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_press(state: *mut SpinonS05Counter, frame: u64) -> i32 {
    let Some(state) = (unsafe { state.as_mut() }) else {
        return INVALID;
    };
    state.press(frame)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_tap(
    state: *mut SpinonS05Counter,
    frame: u64,
    x: f32,
    y: f32,
    out: *mut SpinonS05Frame,
) -> i32 {
    let Some(state) = (unsafe { state.as_mut() }) else {
        return INVALID;
    };
    if out.is_null() {
        return INVALID;
    }
    match state.tap(frame, x, y) {
        Ok(next) => {
            unsafe { out.write(next) };
            0
        }
        Err(e) => e,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_s05_counter_free(state: *mut SpinonS05Counter) {
    if !state.is_null() {
        drop(unsafe { Box::from_raw(state) });
    }
}
