use super::super::super::{ERR_STALE, RuntimeGpuHost, SpinonRuntimeGpuHost, raw_host};
use super::super::{ERR_ARGUMENT, write_host_status};
use serde_json::json;
use spinon_core::HostNodeKind;
use std::collections::BTreeMap;
use std::ffi::c_char;
use std::ptr;

#[unsafe(no_mangle)]
/// 고정 블록 입력의 배치와 표면을 대조할 호스트를 만든다.
///
/// # Safety
/// 호출 동안 output은 capacity 바이트를 쓸 수 있어야 한다. 성공 시 host_free로 한 번 해제한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_s08_new(
    output: *mut c_char,
    capacity: usize,
) -> *mut SpinonRuntimeGpuHost {
    if output.is_null() || capacity == 0 {
        return ptr::null_mut();
    }
    let (mut host, report) = match RuntimeGpuHost::new_block_paint_fixture() {
        Ok(result) => result,
        Err(error) => {
            crate::write_report(output, capacity, &error);
            return ptr::null_mut();
        }
    };
    host.surface_pixel_readback_test = cfg!(target_os = "ios");
    if !crate::write_report(output, capacity, &report) {
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(host)).cast()
}

fn observe(host: &RuntimeGpuHost, environment: u64) -> Option<String> {
    let (sequence, current) = host.presentation.lock_current();
    let scene = current
        .as_ref()
        .filter(|s| s.presented && s.sequence == sequence)?;
    let snapshot = &scene.snapshot;
    let key = snapshot.key();
    if environment != key.environment_revision().get() {
        return None;
    }
    let doc = host.session.document_for_scene(key)?;
    let layout = host.session.layout_snapshot();
    let cascade = host.session.ua_cascade_snapshot();
    let geometry = layout.completed?;
    let styles = cascade.completed?;
    if layout.requested != Some(geometry.key)
        || cascade.requested != Some(styles.key)
        || geometry.key != styles.key
        || geometry.render_snapshot.as_ref()?.key() != key
    {
        return None;
    }
    let mut names = BTreeMap::new();
    let mut nodes = Vec::new();
    let mut pending: Vec<_> = doc.root_children().collect();
    pending.reverse();
    while let Some(node) = pending.pop() {
        if nodes.len() >= 9 {
            return None;
        }
        let HostNodeKind::Element(element) = doc.node(node)?.kind() else {
            return None;
        };
        let id = element.attributes().iter().find_map(|(name, value)| {
            (name.namespace().is_none() && name.local_name() == "id")
                .then(|| value.to_string_lossy())
        })?;
        let number = node.id().get();
        let frame = geometry.frames.iter().find(|f| f.node_id == number)?;
        let style = styles
            .roots
            .iter()
            .flat_map(|r| r.styles.elements.iter())
            .find(|s| s.node_id == node.id())?;
        let mut properties = BTreeMap::new();
        for name in [
            "display",
            "background-color",
            "color",
            "font-size",
            "font-family",
        ] {
            properties.insert(name, style.properties.get(name)?);
        }
        nodes.push(json!({"id":id,"properties":properties,
            "rect":{"x":frame.x,"y":frame.y,"width":frame.width,"height":frame.height}}));
        names.insert(node.id(), id);
        if let Some(children) = doc.children(node) {
            let start = pending.len();
            pending.extend(children);
            pending[start..].reverse();
        }
    }
    let boxes = snapshot
        .boxes()
        .iter()
        .map(|item| names.get(&item.node_id()))
        .collect::<Option<Vec<_>>>()?;
    let viewport = snapshot.viewport_css_px();
    (host.presentation_sequence() == sequence).then(|| {
        json!({
            "schema":"S08_BLOCK_OBSERVATION","sequence":sequence,"environment":environment,
            "document":key.document_revision().get(),"render":key.render_tree_revision().get(),
            "generation":key.generation().get(),"style":key.style_revision().get(),
            "width":viewport.width(),"height":viewport.height(),"boxes":boxes,"nodes":nodes
        })
        .to_string()
    })
}

#[unsafe(no_mangle)]
/// 제출된 블록 장면을 문서 순서대로 읽는다. 장면과 요청 환경이 어긋나면 -12를 반환한다.
///
/// # Safety
/// 호출 동안 host는 유효해야 하며 해제와 경합하면 안 된다. output은 capacity 바이트를 쓸 수 있어야 한다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_s08_observe(
    host: *mut SpinonRuntimeGpuHost,
    environment: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    if output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    let Some(host) = raw_host(host) else {
        return ERR_ARGUMENT;
    };
    match observe(host, environment) {
        Some(report) => write_host_status(0, report, output, capacity),
        None => write_host_status(
            ERR_STALE,
            "현재 제출된 장면과 배치가 필요합니다".into(),
            output,
            capacity,
        ),
    }
}
