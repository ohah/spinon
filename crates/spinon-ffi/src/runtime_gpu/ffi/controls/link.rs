use super::{
    CString, HostDocumentSnapshot, HostNodeKind, NodeId, SpinonRuntimeGpuHost, c_char, lock, ptr,
    raw_host,
};
use crate::runtime_gpu::presentation::css_point;
use spinon_core::HostParent;

#[cfg(test)]
mod tests;

fn destination(doc: &HostDocumentSnapshot, node: NodeId) -> Option<CString> {
    let mut handle = doc.connected_handle(node)?;
    loop {
        if let HostNodeKind::Element(element) = doc.node(handle)?.kind() {
            match element.local_name() {
                "a" => {
                    let value = element.attributes().iter().find_map(|(name, value)| {
                        (name.namespace().is_none() && name.local_name() == "href")
                            .then(|| value.to_string_lossy())
                    })?;
                    // 해시와 루트 상대 주소는 앱 라우터가 처리한다.
                    if value.starts_with('#')
                        || value.starts_with('?')
                        || (value.starts_with('/')
                            && !value.starts_with("//")
                            && !value.contains('\\'))
                    {
                        return None;
                    }
                    if value.len() > 2048 || !value.is_ascii() {
                        return Some(CString::default());
                    }
                    return Some(CString::new(value).unwrap_or_default());
                }
                "button" | "input" => return None,
                _ => {}
            }
        }
        let HostParent::Node(parent) = doc.parent(handle)? else {
            return None;
        };
        handle = parent;
    }
}

/// 직전 제출 장면에서 사용자가 선택한 외부 링크 후보를 반환합니다.
///
/// # Safety
/// 살아 있는 호스트의 렌더 큐에서만 호출합니다. 반환한 포인터가 null이 아니면
/// spinon_runtime_gpu_controls_free로 한 번 반납합니다. 호출 중 호스트를 해제하지 않습니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_link_at(
    host: *mut SpinonRuntimeGpuHost,
    x: f32,
    y: f32,
) -> *mut c_char {
    selected(host, x, y, destination).map_or(ptr::null_mut(), CString::into_raw)
}

/// 렌더 큐가 직전 표시 장면에서 누른 버튼을 조회한다. 1은 선택 촉각, 2는 카메라 권한, 3은 파일 선택이다.
/// 실제 요청은 플랫폼이 설정과 활성 상태를 추가로 확인한 후에만 한다.
///
/// # Safety
/// 살아 있는 호스트를 전달하며 호출 도중 해제하지 않는다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_platform_action_at(
    host: *mut SpinonRuntimeGpuHost,
    x: f32,
    y: f32,
) -> i32 {
    selected(host, x, y, action).unwrap_or_default()
}

fn action(doc: &HostDocumentSnapshot, node: NodeId) -> Option<i32> {
    let mut handle = doc.connected_handle(node)?;
    loop {
        if let HostNodeKind::Element(element) = doc.node(handle)?.kind() {
            match element.local_name() {
                "button" => {
                    let mut kind = None;
                    for (name, value) in element.attributes() {
                        if name.namespace().is_some() {
                            continue;
                        }
                        match name.local_name() {
                            "disabled" | "data-spinon-back" => return None,
                            "id" => {
                                kind = match value.to_string_lossy().as_str() {
                                    "spinon-haptic-selection" => Some(1),
                                    "spinon-camera-permission" => Some(2),
                                    "spinon-file-picker" => Some(3),
                                    _ => None,
                                };
                            }
                            _ => {}
                        }
                    }
                    return kind;
                }
                "a" | "input" => return None,
                _ => {}
            }
        }
        let HostParent::Node(parent) = doc.parent(handle)? else {
            return None;
        };
        handle = parent;
    }
}

fn selected<T>(
    host: *mut SpinonRuntimeGpuHost,
    x: f32,
    y: f32,
    read: impl FnOnce(&HostDocumentSnapshot, NodeId) -> Option<T>,
) -> Option<T> {
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let host = raw_host(host)?;
    let _operation = lock(&host.operation);
    let (seq, scene) = host.presentation.lock_current();
    let current = scene
        .as_ref()
        .filter(|s| s.presented && s.sequence == seq)?;
    let snapshot = &current.snapshot;
    let [x, y] = css_point(snapshot, [x, y]);
    let node = snapshot.hit_test_element(x, y)?;
    let doc = host.session.document_for_scene(snapshot.key())?;
    let value = read(&doc, node)?;
    (host.presentation_sequence() == seq).then_some(value)
}
