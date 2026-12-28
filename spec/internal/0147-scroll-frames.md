# 0147 · 문서 앱의 스크롤과 프레임 제출

0.1.0-draft · E04 · [계획](../../plan/e04-document-frames.md) · [측정과 화면](evidence/e04-document-frames-2026-12-29/README.md)

## 한 번의 변경과 화면 범위

[문서 렌더러](../../packages/renderer/src/document.mjs)가 한 커밋 안의 텍스트·스타일·요소 명령을 모아 Rust로 넘긴다. [Android](../../packages/cli/native/SpinonActivity.java)와 [iOS](../../packages/cli/native/ios.mm)는 렌더 큐에서 갱신을 시작하기 전까지 도착한 비동기 문서 알림을 하나로 모은다. 입력 처리가 이미 동기화한 문서를 뒤늦은 알림이 다시 제출하지 않는다. 다른 시점에 커밋된 별개 변경을 하나로 합치거나 중간의 스크롤 동작을 지우지 않는다.

[모바일 호스트](../../packages/cli/native/app.h)는 드래그와 관성 스크롤에서 대상을 고른 뒤 물리 픽셀로 이동하고, 실제로 움직이지 않아도 먼저 [화면 범위](0112-document-list.md)를 동기화한다. 콜백이나 비동기 문서 변경으로 새 장면이 발행될 수 있기 때문이다. 그 뒤 같은 렌더 큐에서 [예약 함수](../../crates/spinon-ffi/src/runtime_gpu/ffi/surface.rs)를 호출한다.

```cpp
SpinonSurfaceFrame frame{};
int status = spinon_runtime_gpu_host_reserve_scroll_frame(host, &frame);
if (status == 0) {
  status = spinon_runtime_gpu_host_draw_reserved(host, frame, report, sizeof(report));
} else if (status == 1) {
  return true;
}
return status == 0;
```

## 예약 결과

- 0이면 새 예약이다. [현재 장면](../../crates/spinon-ffi/src/runtime_gpu/presentation.rs)이 실제로 움직이면 같은 순번에서도 제출 여부를 지운다. 새 문서의 위치가 전과 같아도 그린다. 이미 대기하던 예약은 새 번호로 대체한다.
- 1이면 현재 표면에 직전 제출을 유지한다. [표면 세대](../../crates/spinon-ffi/src/runtime_gpu/surface_frames.rs)가 같고, 지금 발행한 장면의 순번과 마지막으로 성공한 제출의 순번이 같고, 아직 그 장면이 제출된 상태이며 다른 예약이 없을 때만 반환한다. 프레임 출력은 0으로 비운다. 새 텍스처를 요청하거나 프레임 번호를 소비하지 않고 새 진단 트리·레이아웃 알림·OTA 표시 신호도 발생하지 않는다.
- null 인자는 -1, 표면 부재·번호 소진은 -11, 만료한 장면은 -12다. 쓰기 가능한 출력이 있으면 0으로 비운다. 렌더 큐에서 유효한 호스트만 쓰며 반환한 예약은 한 번만 소비한다.
- 명시적인 `spinon_runtime_gpu_host_reserve_surface_frame`은 강제로 새 예약을 만든다. [그리기](../../crates/spinon-ffi/src/runtime_gpu/renderer.rs)를 시작하면 과거 성공을 지우고 현재 장면 제출에 성공해야 기록한다. 분리, 재생성, 같은 크기로 다시 구성한 표면의 첫 프레임은 유지 대상이 아니다.

## 자원과 관찰 범위

같은 GPU 렌더러에서 [글자 텍스처](../../crates/spinon-render-wgpu/src/renderer/glyphs.rs)는 크기와 바이트가 같으면 재사용한다. 위치는 별도로 계산하고 기존 정점 버퍼의 용량이 충분하면 같은 버퍼에 쓴다. 텍스처 캐시는 64 MiB 범위를 넘으면 비운다. [이미지](../../crates/spinon-render-wgpu/src/renderer/images.rs)는 현재 장면에서 참조하는 자원을 유지한다. 표면의 렌더러를 다시 만들면 새 자원을 쓴다. 저장한 검사 결과는 실제 장치의 합성 완료 시각, 입력 지연, 전력 절감량을 나타내지 않는다.
