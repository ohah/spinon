use super::{RuntimeGpuHost, SpinonRuntimeGpuHost, embedded, new_html_host, raw_host};
use crate::runtime_gpu::lock;
use crate::runtime_session::{now, watched};
use spinon_core::{HostDocumentSnapshot, HostNodeKind};
use spinon_ota::{Config, Failure, Recovery, transfer::MAX_WIRE};
use spinon_render::RuntimeRenderSnapshot;
use spinon_runtime::TaskPriority;
use std::ffi::{CStr, c_char};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{ptr, slice};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Policy {
    application_id: String,
    runtime_id: String,
    platform: String,
    architecture: String,
    feature: String,
    key_id: String,
    channel: String,
    data_version: String,
    public_key: [u8; 32],
    #[serde(default = "default_wire_limit")]
    max_wire_bytes: u64,
    #[serde(default = "default_staging_limit")]
    max_staging_bytes: u64,
}

fn default_staging_limit() -> u64 {
    u64::MAX
}

fn default_wire_limit() -> u64 {
    MAX_WIRE
}

impl Policy {
    fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        let policy: Self = serde_json::from_slice(bytes).map_err(|_| "서명 앱 대상 오류")?;
        if !(1..=MAX_WIRE).contains(&policy.max_wire_bytes) {
            return Err("서명 앱의 전송량 한도가 잘못되었습니다");
        }
        Ok(policy)
    }
}

#[cfg(test)]
mod tests;

pub(in crate::runtime_gpu) struct Pending {
    recovery: Recovery,
    attempt: u64,
}

// 앱이 정지한 동안 전용 디렉터리에 교체한 파일 한 개만 소비한다.
// 잘못된 전송 파일은 기존 승인 상태로 부팅하는 데 영향을 주지 않는다.
fn receive(root: &Path, recovery: &mut Recovery, max_wire_bytes: u64) {
    let path = root.join("spinon-update.spu");
    let Ok(info) = fs::symlink_metadata(&path) else {
        return;
    };
    if !info.is_file() || recovery.builtin_only() {
        return;
    }
    if info.len() <= max_wire_bytes
        && let Ok(input) = fs::File::open(&path)
    {
        // 연속 실행이 중단된 경우 복구를 먼저 마치고 파일은 다음 시작에서 처리한다.
        if matches!(
            recovery.install_stream(input, Duration::from_secs(30), now),
            Err(spinon_ota::Error::Busy)
        ) {
            return;
        }
    }
    let _ = fs::remove_file(path);
}

struct Viewport {
    width: f32,
    height: f32,
    scale: f32,
    dark: bool,
}

fn launch(
    html: &str,
    root: &Path,
    bundle: embedded::Bundle,
    policy: Policy,
    viewport: Viewport,
) -> Result<(RuntimeGpuHost, String), String> {
    let host = bundle.host;
    if !root.is_absolute()
        || policy.application_id != host.application_id
        || policy.runtime_id != host.runtime_id
        || policy.platform != host.platform
        || policy.architecture != host.architecture
        || policy.feature != "main"
    {
        return Err("서명 대상과 앱이 일치하지 않습니다".into());
    }
    let config = Config {
        root: root.join("spinon-ota"),
        builtin: PathBuf::new(),
        host,
        feature: policy.feature,
        channel: policy.channel,
        data_version: policy.data_version,
        key_id: policy.key_id,
        public_key: policy.public_key,
        timeout: Duration::from_secs(60),
    };
    let problem = |e| format!("서명 앱 시작 실패 {e:?}");
    let mut recovery =
        Recovery::open_embedded(config, bundle.manifest, bundle.objects).map_err(problem)?;
    recovery
        .set_wire_limit(policy.max_wire_bytes)
        .map_err(problem)?;
    // 이번 후보의 추가 기록에만 적용한다. 내장 부팅과 실패 복구에는 공간을 남긴다.
    recovery.set_staging_limit(policy.max_staging_bytes);
    receive(root, &mut recovery, policy.max_wire_bytes);
    let mut boot = recovery.begin(now().map_err(problem)?).map_err(problem)?;
    loop {
        let attempt = boot.attempt;
        let (host, report) = RuntimeGpuHost::new_app(html)?;
        // 첫 그래프 평가부터 실제 surface의 배율과 장면 revision이 맞아야 한다.
        host.set_environment(
            viewport.width,
            viewport.height,
            viewport.scale,
            viewport.dark,
            5000,
        )
        .map_err(|(_, message)| message)?;
        let result = embedded::app_style(&boot.snapshot)
            .map_err(|_| Failure::InvalidFiles)
            .and_then(|style| {
                let mut reason = Failure::Unhealthy;
                let response = watched(&host.session, Duration::from_secs(4), || {
                    host.evaluate_and_publish(5000, false, || {
                        if let Some(css) = style {
                            let outcome = host.session.replace_app_style(css);
                            if outcome.status != 0 {
                                return outcome;
                            }
                        }
                        let result = host.session.eval_graph(
                            boot.snapshot,
                            "main",
                            TaskPriority::UserVisible,
                        );
                        if result.status != 0 {
                            reason = Failure::Javascript;
                        }
                        result
                    })
                })
                .map_err(|_| Failure::Unhealthy)?;
                response.ok_or(Failure::Timeout)?.map_err(|_| reason)
            });
        if let Err(reason) = result {
            drop(host);
            boot = recovery
                .fail(attempt, reason, now().map_err(problem)?)
                .map_err(problem)?;
            continue;
        }
        *lock(&host.ota) = Some(Pending { recovery, attempt });
        return Ok((host, report));
    }
}

fn marker(doc: &HostDocumentSnapshot, scene: &RuntimeRenderSnapshot) -> bool {
    let mut pending: Vec<_> = doc.root_children().collect();
    let mut found = None;
    while let Some(handle) = pending.pop() {
        let Some(HostNodeKind::Element(el)) = doc.node(handle).map(|n| n.kind()) else {
            continue;
        };
        if el.attributes().iter().any(|(name, v)| {
            name.namespace().is_none()
                && name.local_name() == "id"
                && v.to_string_lossy() == "spinon-ota-ready"
        }) {
            if found.is_some()
                || el.local_name() != "p"
                || !doc
                    .text_content(handle)
                    .is_some_and(|v| !v.to_string_lossy().trim().is_empty())
            {
                return false;
            }
            found = Some(handle.id());
        }
        if let Some(children) = doc.children(handle) {
            pending.extend(children)
        }
    }
    scene.boxes().iter().any(|item| {
        if Some(item.node_id()) != found {
            return false;
        }
        let frame = scene
            .box_place(item.node_id())
            .shown_box(item)
            .frame_css_px();
        frame.width() > 0. && frame.height() > 0.
    })
}

#[unsafe(no_mangle)]
/// 앱 바이너리의 그래프와 공개 검증 설정으로 서명 앱을 시작합니다.
///
/// # Safety
/// 입력은 각 길이만큼 읽을 수 있고 출력은 capacity만큼 쓸 수 있어야 합니다.
/// directory는 앱 전용 경로를 나타내는 NUL 종료 UTF-8입니다. 버퍼는 호출 동안 유효해야 합니다.
/// 반환한 호스트는 해당 렌더 큐에서만 사용하고 host_free로 한 번 해제합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_new_ota_preview(
    source: *const u8,
    source_length: usize,
    directory: *const c_char,
    target: *const u8,
    target_length: usize,
    payload: *const u8,
    payload_length: usize,
    policy: *const u8,
    policy_length: usize,
    width: f32,
    height: f32,
    scale: f32,
    dark: i32,
    output: *mut c_char,
    capacity: usize,
) -> *mut SpinonRuntimeGpuHost {
    if !cfg!(target_arch = "aarch64")
        || !matches!(dark, 0 | 1)
        || directory.is_null()
        || target.is_null()
        || !(1..=embedded::MAX_TARGET).contains(&target_length)
        || payload.is_null()
        || !(1..=embedded::MAX_PAYLOAD).contains(&payload_length)
        || policy.is_null()
        || !(1..=embedded::MAX_TARGET).contains(&policy_length)
    {
        return ptr::null_mut();
    }
    let Ok(directory) = unsafe { CStr::from_ptr(directory) }.to_str() else {
        return ptr::null_mut();
    };
    let target = unsafe { slice::from_raw_parts(target, target_length) };
    let payload = unsafe { slice::from_raw_parts(payload, payload_length) };
    let policy = unsafe { slice::from_raw_parts(policy, policy_length) };
    unsafe {
        new_html_host(source, source_length, output, capacity, |html| {
            let bundle = embedded::container(target, payload, std::env::consts::OS)?;
            let policy = Policy::parse(policy)?;
            launch(
                html,
                Path::new(directory),
                bundle,
                policy,
                Viewport {
                    width,
                    height,
                    scale,
                    dark: dark == 1,
                },
            )
        })
    }
}

#[unsafe(no_mangle)]
/// 렌더 큐에서 GPU 제출에 성공한 뒤 승인 상태를 확인합니다.
///
/// # Safety
/// host는 렌더 큐가 소유한 유효한 호스트여야 하며 다른 호출과 겹치지 않아야 합니다.
pub unsafe extern "C" fn spinon_runtime_gpu_host_ota_presented(
    host: *mut SpinonRuntimeGpuHost,
) -> i32 {
    let Some(host) = raw_host(host) else {
        return -1;
    };
    let mut state = lock(&host.ota);
    let Some(pending) = state.as_mut() else {
        return 0;
    };
    let ready = {
        let (seq, scene) = host.presentation.lock_current();
        let Some(scene) = scene.as_ref().filter(|s| s.presented && s.sequence == seq) else {
            return 0;
        };
        let Some(doc) = host.session.document_for_scene(scene.snapshot.key()) else {
            return 0;
        };
        let ready = marker(&doc, &scene.snapshot);
        if host.presentation_sequence() != seq {
            return 0;
        }
        ready
    };
    match now().and_then(|time| pending.recovery.presented(pending.attempt, ready, time)) {
        Ok(true) => *state = None,
        Ok(false) => {}
        Err(_) => return -1,
    }
    0
}
