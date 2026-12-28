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
    let Some(host) = raw_host(host) else {
        return ptr::null_mut();
    };
    let _operation = lock(&host.operation);
    let (seq, scene) = host.presentation.lock_current();
    let Some(current) = scene.as_ref().filter(|s| s.presented && s.sequence == seq) else {
        return ptr::null_mut();
    };
    let snapshot = &current.snapshot;
    let [x, y] = css_point(snapshot, [x, y]);
    let Some(node) = snapshot.hit_test_element(x, y) else {
        return ptr::null_mut();
    };
    let Some(doc) = host.session.document_for_scene(snapshot.key()) else {
        return ptr::null_mut();
    };
    let value = destination(&doc, node);
    if host.presentation_sequence() != seq {
        return ptr::null_mut();
    }
    value.map_or(ptr::null_mut(), CString::into_raw)
}
