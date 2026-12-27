use super::{
    ERR_ARGUMENT, ERR_STALE, NodeId, RuntimeGpuHost, SpinonRuntimeGpuHost, WaitAndPublishOptions,
    c_char, controls, lock, raw_host, write_host_coded_result,
};

impl RuntimeGpuHost {
    fn system_back(
        &self,
        expected: u64,
        node: NodeId,
        timeout: u64,
    ) -> Result<String, (i32, String)> {
        let _operation = lock(&self.operation);
        let stale = || {
            (
                ERR_STALE,
                "이 화면에 연결된 뒤로 가기 버튼이 없습니다".to_owned(),
            )
        };
        {
            let (seq, current) = self.presentation.lock_current();
            let scene = current
                .as_ref()
                .filter(|s| s.presented && s.sequence == seq && seq == expected)
                .ok_or_else(stale)?;
            let doc = self
                .session
                .document_for_scene(scene.snapshot.key())
                .ok_or_else(stale)?;
            // 플랫폼에서 임의로 보낸 노드나 이전에 등록했던 버튼을 활성화하지 않는다.
            if !controls(&doc, &scene.snapshot, seq).iter().any(|c| {
                c["id"].as_u64() == Some(node.get()) && c["backSequence"].as_u64() == Some(expected)
            }) {
                return Err(stale());
            }
        }
        let (next, key) = self
            .presentation
            .take_control(node, Some(expected))
            .ok_or_else(stale)?;
        let result = self.session.dispatch_presented(key, node);
        if result.status != 0 {
            return Err((result.status, result.report));
        }
        self.wait_and_publish(next, timeout, WaitAndPublishOptions::default())
    }
}

/// 마지막으로 제출한 장면에서 뒤로 가기에 지정한 단일 버튼을 실행합니다.
///
/// # Safety
/// 렌더 큐에서만 호출합니다. host의 해제와 경합하지 않고 출력 버퍼는 호출 중 유효해야 합니다.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spinon_runtime_gpu_host_system_back(
    host: *mut SpinonRuntimeGpuHost,
    sequence: u64,
    node: u64,
    timeout: u64,
    output: *mut c_char,
    capacity: usize,
) -> i32 {
    let (Some(host), Some(node)) = (raw_host(host), NodeId::new(node)) else {
        return ERR_ARGUMENT;
    };
    if timeout == 0 || output.is_null() || capacity == 0 {
        return ERR_ARGUMENT;
    }
    write_host_coded_result(host.system_back(sequence, node, timeout), output, capacity)
}
