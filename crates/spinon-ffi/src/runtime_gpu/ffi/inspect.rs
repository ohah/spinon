mod semantics;
mod style;

use super::{RuntimeGpuHost, SpinonRuntimeGpuHost, raw_host};
use serde_json::json;
use spinon_core::{HostDocumentSnapshot, HostNodeKind, HostParent, NodeId};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{CString, c_char};
use std::ptr;

// 같은 제출 문서의 선택 경로만 추적한다. 다른 가지에는 규칙 비트를 싣지 않는다.
fn selection_path(doc: &HostDocumentSnapshot, hit: Option<NodeId>) -> Option<BTreeSet<NodeId>> {
    let mut path = BTreeSet::new();
    if let Some(node) = hit {
        let mut handle = doc.connected_handle(node)?;
        // 조사 대상인 main 아래의 노드는 최대 256개다. 셸의 html·body는 세지 않는다.
        for _ in 0..256 {
            path.insert(handle.id());
            let HostParent::Node(parent) = doc.parent(handle)? else {
                break;
            };
            handle = parent;
        }
    }
    Some(path)
}

#[cfg(test)]
mod tests;

// 앱 본문은 제외하고 개발 번들에서 부여한 숫자 표식만 선택한다.
fn inspect(host: &RuntimeGpuHost, point: Option<[f32; 2]>) -> Option<CString> {
    // JS 대기열은 조사 시각의 별도 표본이다. 제출 잠금을 잡기 전에 한 번만 시도한다.
    let scheduler = host.session.try_scheduler_sample();
    let (sequence, current) = host.presentation.lock_current();
    let scene = current
        .as_ref()
        .filter(|s| s.presented && s.sequence == sequence)?;
    let snapshot = &scene.snapshot;
    let key = snapshot.key();
    let doc = host.session.document_for_scene(key)?;
    let layout = host.session.layout_snapshot().completed?;
    let cascade = host.session.ua_cascade_snapshot().completed?;
    if layout.key != cascade.key
        || layout
            .render_snapshot
            .as_ref()?
            .key()
            .with_scroll_state_revision(key.scroll_state_revision())
            != key
    {
        return None;
    }
    let styles = cascade
        .roots
        .iter()
        .flat_map(|root| root.styles.elements.iter())
        .map(|s| (s.node_id, s))
        .collect::<BTreeMap<_, _>>();
    let scale = snapshot
        .page_scale_transform()
        .map_or(1., |m| m.physical_scale());
    let boxes = snapshot
        .boxes()
        .iter()
        .map(|b| (b.node_id(), b))
        .collect::<BTreeMap<_, _>>();
    let mut pending: Vec<_> = doc.root_children().map(|h| (h, 0_u64)).collect();
    pending.reverse();
    let hit = point.and_then(|p| {
        let [x, y] = super::super::presentation::css_point(snapshot, p);
        snapshot.hit_test_element(x, y)
    });
    let path = selection_path(&doc, hit)?;
    let mut selected = 0;
    let mut nodes = Vec::new();
    while let Some((handle, parent)) = pending.pop() {
        let id = handle.id().get();
        let kind = doc.node(handle)?.kind();
        let (tag, disabled, marker) = match kind {
            HostNodeKind::Element(e) => (
                e.local_name(),
                e.attributes()
                    .keys()
                    .any(|a| a.namespace().is_none() && a.local_name() == "disabled"),
                e.attributes().iter().find_map(|(name, value)| {
                    if name.namespace().is_some() || name.local_name() != "data-spinon-source" {
                        return None;
                    }
                    let raw = value.to_string_lossy();
                    let key = raw.parse::<u64>().ok()?;
                    (key > 0 && key < (1_u64 << 48) && raw == key.to_string()).then_some(key)
                }),
            ),
            HostNodeKind::Text(_) => ("#text", false, None),
        };
        let app = parent != 0 || tag == "main";
        if app {
            if nodes.len() >= 256
                || !matches!(
                    tag,
                    "main"
                        | "div"
                        | "button"
                        | "span"
                        | "input"
                        | "img"
                        | "p"
                        | "a"
                        | "ul"
                        | "li"
                        | "#text"
                )
            {
                return None;
            }
            if hit == Some(handle.id()) && tag != "#text" {
                selected = id;
            }
            let geometry = boxes.get(&handle.id()).and_then(|item| {
                let place = snapshot.box_place(handle.id());
                if place.map().is_some() {
                    return None;
                }
                let rect = place.shown_box(item).frame_css_px();
                let [dx, dy] = place.scroll_px();
                let fill = item
                    .paint()
                    .color()
                    .map(|c| [c.red(), c.green(), c.blue(), c.alpha()]);
                Some(json!([
                    [
                        rect.x() * scale - dx as f32,
                        rect.y() * scale - dy as f32,
                        rect.width() * scale,
                        rect.height() * scale
                    ],
                    item.paint_order(),
                    item.hit_test_order(),
                    fill
                ]))
            });
            let details = styles.get(&handle.id()).map(|style| {
                let size = boxes.get(&handle.id()).map(|item| item.frame_css_px());
                let mut values =
                    style::details(style, size, layout.used_box_edges.get(&handle.id()));
                if path.contains(&handle.id())
                    && let Some(rules) = style.matched_rules
                    && let HostNodeKind::Element(el) = kind
                    && !el
                        .attributes()
                        .keys()
                        .any(|a| a.namespace().is_none() && a.local_name() == "style")
                {
                    let (count, matched, inactive) = rules;
                    // 열세 번째 칸은 이전 보고와 같은 규칙 비트다.
                    values[12] = match inactive {
                        Some(bits) => json!([count, matched, bits]),
                        None => json!([count, matched]),
                    };
                }
                values
            });
            nodes.push(if let Some(details) = details {
                json!([id, parent, tag, disabled, geometry, marker, details])
            } else if let Some(source) = marker {
                json!([id, parent, tag, disabled, geometry, source])
            } else {
                json!([id, parent, tag, disabled, geometry])
            });
        }
        if let Some(children) = doc.children(handle) {
            let first = pending.len();
            pending.extend(children.map(|h| (h, if app { id } else { 0 })));
            pending[first..].reverse();
        }
    }
    if nodes.is_empty() || host.presentation_sequence() != sequence {
        return None;
    }
    let controls = super::controls::controls(&doc, snapshot, sequence);
    let semantics = semantics::collect(&nodes, &controls);
    let v = snapshot.viewport_css_px();
    let mut data = json!([
        key.document_revision().get(),
        key.render_tree_revision().get(),
        scale,
        [v.width(), v.height()],
        snapshot.page_scroll_px(),
        nodes,
        selected,
        [
            key.generation().get(),
            key.style_revision().get(),
            key.environment_revision().get(),
            key.intrinsic_size_revision().get(),
            key.scroll_state_revision().get(),
            sequence
        ],
        semantics
    ]);
    if let Some((weighted, counts)) = scheduler {
        let fields = data.as_array_mut()?;
        fields.push(json!([weighted, counts]));
        // main 아래로 제한한 조사 행과 구분해 실제 제출 문서와 장면 전체를 센다.
        fields.push(json!([
            doc.node_count(),
            snapshot.boxes().len(),
            snapshot.images().len()
        ]));
    }
    encode(data)
}

fn encode(mut data: serde_json::Value) -> Option<CString> {
    let mut encoded = serde_json::to_vec(&data).ok()?;
    // 장면 크기 통계가 기존 장면의 스타일·대기열·컨트롤을 밀어내지 않게 한다.
    if encoded.len() > 65_456 && data.as_array()?.len() == 11 {
        data.as_array_mut()?.pop();
        encoded = serde_json::to_vec(&data).ok()?;
    }
    // 새 키워드 때문에 기존 규칙과 대기열, 컨트롤이 사라지지 않게 한다.
    if encoded.len() > 65_456 {
        for row in data[5].as_array_mut()? {
            if let Some(detail) = row.get_mut(6).and_then(serde_json::Value::as_array_mut)
                && detail.len() == 14
            {
                detail.truncate(if detail[12].is_null() { 12 } else { 13 });
            }
        }
        encoded = serde_json::to_vec(&data).ok()?;
    }
    // 대기열, 컨트롤 순으로 덜어 내고 기존 8칸까지 유지한다.
    while encoded.len() > 65_456 && data.as_array()?.len() > 8 {
        data.as_array_mut()?.pop();
        encoded = serde_json::to_vec(&data).ok()?;
    }
    // 외부 봉투의 PID와 보고 번호 공간을 남긴다. 상세 값 때문에 기본 트리를 잃지 않는다.
    if encoded.len() > 65_456 {
        for row in data[5].as_array_mut()? {
            let values = row.as_array_mut()?;
            if values.len() == 7 {
                values.truncate(if values[5].is_null() { 5 } else { 6 });
            }
        }
        encoded = serde_json::to_vec(&data).ok()?;
    }
    if encoded.len() > 65_456 {
        return None;
    }
    CString::new(encoded).ok()
}

#[unsafe(no_mangle)]
/// 개발 중 직전 GPU 제출 장면의 문서 구조와 상자 정보를 UTF-8 JSON으로 복사합니다.
///
/// # Safety
/// host가 유효한 동안 draw와 같은 렌더 큐에서 호출합니다. null이 아닌 결과는
/// spinon_runtime_gpu_controls_free로 한 번만 반환합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_inspect(
    host: *mut SpinonRuntimeGpuHost,
) -> *mut c_char {
    raw_host(host)
        .and_then(|host| inspect(host, None))
        .map_or(ptr::null_mut(), CString::into_raw)
}

#[unsafe(no_mangle)]
/// 마지막 제출 장면을 소비하지 않고 표면의 물리 픽셀에서 입력을 받을 요소를 찾습니다.
///
/// # Safety
/// host가 유효한 동안 draw와 같은 렌더 큐에서 호출합니다. null이 아닌 결과는
/// spinon_runtime_gpu_controls_free로 한 번만 반환합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_inspect_at(
    host: *mut SpinonRuntimeGpuHost,
    x: f32,
    y: f32,
) -> *mut c_char {
    raw_host(host)
        .and_then(|host| inspect(host, Some([x, y])))
        .map_or(ptr::null_mut(), CString::into_raw)
}
