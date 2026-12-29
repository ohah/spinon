mod back;
mod link;
mod list;
mod local_page;
mod names;
mod references;
mod selection;

use super::{ERR_ARGUMENT, SpinonRuntimeGpuHost, raw_host, write_host_coded_result};
use crate::runtime_gpu::tap_history::TapRefusal;
use crate::runtime_gpu::{ERR_STALE, RuntimeGpuHost, WaitAndPublishOptions, lock};
use serde_json::json;
use spinon_core::{HostDocumentSnapshot, HostNodeKind, NodeId};
use spinon_render::{CssClip, RuntimeRenderSnapshot};
use std::collections::BTreeMap;
use std::ffi::{CString, c_char};
use std::ptr;

// 직접 설정한 DOM 속성도 확인한다. 알 수 없는 힌트는 기본 텍스트 키보드를 유지한다.
fn input_mode(value: &str) -> Option<&'static str> {
    [
        "text", "numeric", "decimal", "tel", "email", "url", "search",
    ]
    .into_iter()
    .find(|mode| value.eq_ignore_ascii_case(mode))
}

fn enter_key_hint(value: &str) -> Option<&'static str> {
    ["enter", "done", "go", "next", "previous", "search", "send"]
        .into_iter()
        .find(|hint| value.eq_ignore_ascii_case(hint))
}

// 상자와 각 조상의 창을 따로 화면으로 옮긴다. 안쪽의 이동량은 바깥 창에 적용하지 않는다.
fn clipped_frame(
    [mut x, mut y, width, height]: [f32; 4],
    scale: f32,
    clips: impl Iterator<Item = (CssClip, [i32; 2])>,
) -> [f32; 4] {
    let (mut w, mut h) = (width, height);
    for (clip, [dx, dy]) in clips {
        if let Some(axis) = clip.x() {
            let right = (x + w).min(axis.max() * scale - dx as f32);
            x = x.max(axis.min() * scale - dx as f32);
            w = right - x;
        }
        if let Some(axis) = clip.y() {
            let bottom = (y + h).min(axis.max() * scale - dy as f32);
            y = y.max(axis.min() * scale - dy as f32);
            h = bottom - y;
        }
        if w <= 0. || h <= 0. {
            return [0.; 4];
        }
    }
    [x, y, w, h]
}

pub(super) fn controls(
    doc: &HostDocumentSnapshot,
    scene: &RuntimeRenderSnapshot,
    sequence: u64,
) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut targets = Vec::new();
    let mut titles = Vec::new();
    let mut page_present = false;
    let scale = scene
        .page_scale_transform()
        .map_or(1., |m| m.physical_scale());
    let boxes = scene
        .boxes()
        .iter()
        .map(|b| (b.node_id(), b))
        .collect::<BTreeMap<_, _>>();
    let frame = |node: NodeId, clip: bool| {
        let item = boxes.get(&node)?;
        let place = scene.box_place(node);
        // 회전된 상자는 축에 평행한 네이티브 편집기로 정확히 덮을 수 없다.
        if place.map().is_some() {
            return None;
        }
        let shown = place.shown_box(item);
        let frame = shown.frame_css_px();
        let [dx, dy] = place.scroll_px();
        let (x, y) = (frame.x() * scale - dx as f32, frame.y() * scale - dy as f32);
        let (w, h) = (frame.width() * scale, frame.height() * scale);
        if w <= 0. || h <= 0. {
            return None;
        }
        // 네이티브 편집기는 편집 중인 뷰의 원래 크기와 위치를 유지한다.
        if !clip {
            return Some([x, y, w, h]);
        }
        let own = (shown.hit_test_clip_css_px(), [dx, dy]);
        Some(clipped_frame(
            [x, y, w, h],
            scale,
            std::iter::once(own).chain(place.ports()),
        ))
    };
    let has_box = |id| boxes.contains_key(&id);
    let names = references::References::new(doc, &has_box);
    let mut pending: Vec<_> = doc.root_children().collect();
    pending.reverse();
    while let Some(handle) = pending.pop() {
        let Some(HostNodeKind::Element(element)) = doc.node(handle).map(|n| n.kind()) else {
            continue;
        };
        let kind = element.local_name();
        if kind == "div"
            && !page_present
            && doc.first_child(handle).is_none()
            && let Some(page) = local_page::control(element, handle.id(), &frame)
        {
            out.push(page);
            page_present = true;
            continue;
        }
        if kind == "ul"
            && let Some(list) = list::control(doc, handle, &|node| frame(node, true), &names)
        {
            out.push(list);
            continue;
        }
        if !matches!(kind, "button" | "input" | "a" | "img" | "p") {
            if let Some(children) = doc.children(handle) {
                let start = pending.len();
                pending.extend(children);
                pending[start..].reverse();
            }
            continue;
        }
        if kind == "p"
            && let Some(children) = doc.children(handle)
        {
            let start = pending.len();
            pending.extend(children);
            pending[start..].reverse();
        }
        let node = handle.id();
        let Some([x, y, w, h]) = frame(node, kind != "input") else {
            continue;
        };
        let visible = w > 0. && h > 0.;
        let attr = |key: &str| {
            element
                .attributes()
                .iter()
                .find(|(name, _)| name.namespace().is_none() && name.local_name() == key)
                .map(|(_, v)| v.to_string_lossy())
        };
        let text = || doc.text_content(handle).map(|t| t.to_string_lossy());
        let label = names
            .name(element)
            .unwrap_or_else(|| names::control_name(kind, attr, text));
        if kind == "p" && attr("id").as_deref() == Some("spinon-screen-title") {
            titles.push((visible && !label.trim().is_empty()).then_some(out.len()));
        }
        if label.is_empty() && !matches!(kind, "input" | "button") {
            continue;
        }
        if kind == "button"
            && attr("disabled").is_none()
            && attr("data-spinon-back").as_deref() == Some("true")
        {
            targets.push(visible.then_some(out.len()));
        }
        // 잘린 버튼과 제목도 중복 지정 판정에는 남긴다.
        if !visible {
            continue;
        }
        let mut control = json!({"id": node.get(), "kind":kind, "label":label, "disabled":attr("disabled").is_some(),
            "value":attr("value").unwrap_or_default(), "placeholder":attr("placeholder").unwrap_or_default(),
            "x":x, "y":y, "width":w, "height":h});
        if kind == "input" {
            control["selectionSequence"] = json!(sequence);
            if let Some(request) = element.selection_request() {
                control["selection"] = json!({
                    "revision":request.revision.get().to_string(),
                    "start":request.start, "end":request.end, "backward":request.backward
                });
            }
            if attr("readonly").is_some() {
                control["readOnly"] = json!(true);
            }
            if let Some(mode) = attr("inputmode").as_deref().and_then(input_mode) {
                control["inputMode"] = json!(mode);
            }
            if let Some(hint) = attr("enterkeyhint").as_deref().and_then(enter_key_hint) {
                control["enterKeyHint"] = json!(hint);
            }
        }
        out.push(control);
    }
    // 제목이 없거나 여럿이면 시스템에 잘못된 한 항목을 고르지 않는다.
    if let [Some(index)] = titles.as_slice() {
        out[*index]["screenTitle"] = json!(true);
    }
    if let [Some(index)] = targets.as_slice() {
        out[*index]["backSequence"] = json!(sequence);
    }
    out
}

fn observes_viewport(doc: &HostDocumentSnapshot) -> bool {
    let mut pending: Vec<_> = doc.root_children().collect();
    while let Some(handle) = pending.pop() {
        if let Some(HostNodeKind::Element(element)) = doc.node(handle).map(|n| n.kind())
            && element.local_name() == "div"
            && element
                .attributes()
                .keys()
                .any(|a| a.namespace().is_none() && a.local_name() == "data-spinon-viewport")
        {
            return true;
        }
        if let Some(children) = doc.children(handle) {
            pending.extend(children);
        }
    }
    false
}

impl RuntimeGpuHost {
    fn sync_viewport(&self, timeout: u64) -> Result<String, (i32, String)> {
        let _operation = lock(&self.operation);
        let stale = || {
            (
                ERR_STALE,
                "현재 문서의 화면 범위를 확인할 수 없습니다".to_owned(),
            )
        };
        // V8을 호출하기 전에 화면 잠금을 놓는다. 스크롤 직후 아직 표시하지 않은 장면도 대상이다.
        let read_viewport = || {
            let (seq, scene) = self.presentation.lock_current();
            let snapshot = &scene
                .as_ref()
                .filter(|s| s.sequence == seq)
                .ok_or_else(stale)?
                .snapshot;
            let scale = snapshot
                .page_scale_transform()
                .map_or(1., |m| f64::from(m.physical_scale()));
            Ok((
                snapshot.key(),
                f64::from(snapshot.page_scroll_px()[1].max(0)) / scale,
                f64::from(snapshot.viewport_css_px().height()),
            ))
        };
        let (mut key, mut top, mut height) = read_viewport()?;
        let mut remaining = timeout;
        let doc = if let Some(doc) = self.session.document_for_scene(key) {
            doc
        } else {
            // 스크롤 입력보다 먼저 V8이 문서를 바꾸고 렌더 큐의 갱신 알림은 뒤에
            // 도착할 수 있다. 이전 장면의 이동을 보존하고 새 문서의 끝에서 자른다.
            // 유효한 장면 하나에 한해 콜백 호출 전에만 한 번 다시 준비한다.
            let start = std::time::Instant::now();
            let sequence = self.presentation.invalidate().map_err(|e| (ERR_STALE, e))?;
            self.wait_and_publish(sequence, timeout, WaitAndPublishOptions::default())?;
            (key, top, height) = read_viewport()?;
            remaining = timeout.saturating_sub(start.elapsed().as_millis() as u64);
            self.session.document_for_scene(key).ok_or_else(stale)?
        };
        if !observes_viewport(&doc) {
            return Ok(String::new());
        }
        let result = self.session.dispatch_viewport(top, height);
        if result.status != 0 {
            return Err((result.status, result.report));
        }
        if self.session.document_for_scene(key).is_some() {
            return Ok(String::new());
        }
        let sequence = self.presentation.invalidate().map_err(|e| (ERR_STALE, e))?;
        self.wait_and_publish(sequence, remaining, WaitAndPublishOptions::default())
    }

    fn controls_json(&self, revision: u64) -> Option<CString> {
        let (seq, scene) = self.presentation.lock_current();
        let scene = scene
            .as_ref()
            .filter(|s| s.presented && s.sequence == seq)?;
        let doc = self.session.document_for_scene(scene.snapshot.key())?;
        let data = serde_json::to_string(&controls(&doc, &scene.snapshot, seq)).ok()?;
        if self.presentation_sequence() != seq {
            return None;
        }
        let json = CString::new(data).ok()?;
        lock(&self.taps).remember(revision, seq, doc, scene.snapshot.clone());
        Some(json)
    }

    fn edit_text(
        &self,
        node: NodeId,
        value: Vec<u16>,
        positions: Option<[u32; 2]>,
        composing: bool,
        timeout: u64,
    ) -> Result<String, (i32, String)> {
        let _operation = lock(&self.operation);
        let (sequence, key) = self
            .presentation
            .take_edit(node)
            .ok_or_else(|| (ERR_STALE, "현재 화면의 입력 대상이 아닙니다".to_owned()))?;
        let result = self
            .session
            .dispatch_editor_input(key, node, value, positions, composing);
        if result.status != 0 {
            return Err((result.status, result.report));
        }
        self.wait_and_publish(sequence, timeout, WaitAndPublishOptions::default())
    }
}

#[unsafe(no_mangle)]
/// 화면에 제출한 컨트롤의 위치와 이름을 UTF-8 JSON 배열로 복사합니다.
///
/// # Safety
/// host가 유효한 동안 draw와 같은 큐에서 호출합니다. 반환한 문자열은 호출자가 해제합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_controls(
    host: *mut SpinonRuntimeGpuHost,
) -> *mut c_char {
    raw_host(host)
        .and_then(|host| host.controls_json(0))
        .map_or(ptr::null_mut(), CString::into_raw)
}

/// 일반 터치 대조용 순번과 함께 컨트롤을 읽습니다.
///
/// # Safety
/// 유효한 호스트의 렌더 큐에서 순서대로 호출합니다. 반환한 문자열은 controls_free로 반납합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_touch_controls(
    host: *mut SpinonRuntimeGpuHost,
    revision: u64,
) -> *mut c_char {
    raw_host(host)
        .and_then(|h| h.controls_json(revision))
        .map_or(ptr::null_mut(), CString::into_raw)
}

/// 전달된 두 결과 사이에서 해당 지점이 같은 일반 버튼을 계속 가리켰으면 1입니다.
///
/// # Safety
/// 호스트의 렌더 큐에서 호출하고 같은 큐에서 판정 직후 한 번만 탭을 보냅니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_same_button(
    host: *mut SpinonRuntimeGpuHost,
    from: u64,
    to: u64,
    x: f32,
    y: f32,
) -> i32 {
    i32::from(check_button(raw_host(host), from, to, [x, y]).is_ok())
}

pub(super) fn check_button(
    host: Option<&RuntimeGpuHost>,
    from: u64,
    to: u64,
    point: [f32; 2],
) -> Result<(), TapRefusal> {
    let host = host.ok_or(TapRefusal::Invalid)?;
    let (seq, scene) = host.presentation.lock_current();
    let scene = scene
        .as_ref()
        .filter(|s| s.presented && s.sequence == seq)
        .ok_or(TapRefusal::NotPresented)?;
    let decision = lock(&host.taps).check(from, to, seq, point);
    if decision == Err(TapRefusal::NewScene) {
        // 문서를 얻는 동안 이력 잠금을 잡지 않는다. 다시 얻은 뒤 연속 구간을 재확인한다.
        let doc = host
            .session
            .document_for_scene(scene.snapshot.key())
            .ok_or(TapRefusal::NewScene)?;
        lock(&host.taps).check_redraw([from, to], seq, point, doc, scene.snapshot.clone())?;
    } else {
        decision?;
    }
    if host.presentation_sequence() != seq {
        return Err(TapRefusal::Superseded);
    }
    Ok(())
}

#[unsafe(no_mangle)]
/// 컨트롤 문자열을 반환합니다.
///
/// # Safety
/// null 또는 controls나 link_at이 반환했고 아직 해제하지 않은 원본 포인터만 받습니다.
pub unsafe extern "C" fn spinon_runtime_gpu_controls_free(data: *mut c_char) {
    if !data.is_null() {
        drop(unsafe { CString::from_raw(data) });
    }
}

#[unsafe(no_mangle)]
/// 현재 페이지의 세로 위치와 높이를 관찰 중인 렌더러에 전달합니다.
///
/// # Safety
/// host는 렌더 큐에서만 사용하고 해제와 경합하지 않습니다. output은 호출 동안 capacity 바이트를 쓸 수 있어야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_sync_viewport(
    host: *mut SpinonRuntimeGpuHost,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    if timeout == 0 || output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    write_host_coded_result(host.sync_viewport(timeout), output, capacity)
}

#[unsafe(no_mangle)]
/// 현재 화면의 한 줄 입력에 플랫폼 편집값을 전달합니다.
///
/// # Safety
/// host는 렌더 큐에서만 사용하고 해제와 경합하지 않습니다. text는 length개의 UTF-16 유닛을
/// 읽을 수 있어야 하며 output은 capacity 바이트를 쓸 수 있어야 합니다. 버퍼는 호출 동안 유효합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_edit_text(
    host: *mut SpinonRuntimeGpuHost,
    node: u64,
    text: *const u16,
    length: usize,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let (Some(host), Some(node)) = (raw_host(host), NodeId::new(node)) else {
        return ERR_ARGUMENT;
    };
    if text.is_null() || length > 1_048_576 || timeout == 0 || output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    let value = unsafe { std::slice::from_raw_parts(text, length) }.to_vec();
    write_host_coded_result(
        host.edit_text(node, value, None, false, timeout),
        output,
        capacity,
    )
}

#[cfg(test)]
mod tests {
    use super::{CssClip, clipped_frame, enter_key_hint, input_mode};
    use spinon_render::CssAxisClip;

    #[test]
    fn input_mode_is_an_ascii_keyboard_hint() {
        for mode in [
            "text", "numeric", "decimal", "tel", "email", "url", "search",
        ] {
            assert_eq!(input_mode(&mode.to_ascii_uppercase()), Some(mode));
        }
        for unsupported in ["", "none", "number", "tel ", "ſearch", "text\0"] {
            assert_eq!(input_mode(unsupported), None);
        }
    }

    #[test]
    fn enter_key_hint_accepts_only_seven_ascii_keywords() {
        for hint in ["enter", "done", "go", "next", "previous", "search", "send"] {
            assert_eq!(enter_key_hint(&hint.to_ascii_uppercase()), Some(hint));
        }
        for unsupported in ["", "return", "next ", " go", "ſend", "send\0", "text"] {
            assert_eq!(enter_key_hint(unsupported), None);
        }
    }

    #[test]
    fn control_clips_follow_their_own_scroll_in_physical_pixels() {
        let frame = [16., 20., 96., 48.];
        let x = CssClip::unconstrained().with_x(CssAxisClip::new(16., 56.).unwrap());
        let y = CssClip::unconstrained().with_y(CssAxisClip::new(24., 48.).unwrap());
        let outer = CssClip::unconstrained().with_y(CssAxisClip::new(0., 32.).unwrap());
        let clips = [(x, [3, 50]), (y, [20, 10]), (outer, [0, 5])];
        assert_eq!(
            clipped_frame(frame, 2., clips.into_iter()),
            [29., 38., 80., 21.]
        );
        assert_eq!(
            clipped_frame(frame, 2., [(x, [96, 0])].into_iter()),
            [0.; 4]
        );
        assert_eq!(
            clipped_frame(frame, 2., [(y, [0, 76])].into_iter()),
            [0.; 4]
        );
        assert_eq!(
            clipped_frame(frame, 2., [(CssClip::empty(), [0, 0])].into_iter()),
            [0.; 4]
        );
        assert_eq!(clipped_frame(frame, 2., std::iter::empty()), frame);
    }
}
