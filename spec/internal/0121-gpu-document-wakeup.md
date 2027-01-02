# 0121 · 비동기 문서 갱신

**0.1.0-draft** · J02 · [비교 계획](../../plan/j02-gpu-timer.md) · [실행 근거](evidence/j02-gpu-timer-2026-12-28/README.md)

CLI로 생성한 모바일 문서 앱이 [세션 타이머](0089-timer-lifecycle.md)에서 게시한 문서를 렌더 큐로 전달한다. 웹은 브라우저가 갱신한다. 시험 전용 카운터의 실행 방식을 변경하지 않는다.

## 호스트 경계

[헤더](../../crates/spinon-ffi/include/spinon_ffi.h)와 [구현](../../crates/spinon-ffi/src/runtime_gpu/ffi/document_wakeup.rs)은 렌더 큐가 소유한 유효한 호스트를 받는다.

| 함수 | 계약 |
| --- | --- |
| spinon_runtime_gpu_host_watch_document(host, wake, context) | 앱 평가 전에 한 번 등록한다. 성공 0, null·중복 -1, 종료 -6이다. 콜백과 context는 host_free가 반환할 때까지 살아 있어야 한다. |
| spinon_runtime_gpu_host_pause_timers(host, paused) | 1은 보류, 0은 재개다. 그 밖의 값과 null은 -1, 종료는 -6이다. 이미 선택한 작업을 취소하지 않는다. |
| spinon_runtime_gpu_host_refresh_document(host, timeout_ms, output, capacity) | 양의 CSS 대기 시간과 쓸 수 있는 보고 버퍼를 받는다. 현재 장면이 같은 문서·환경·스타일이면 0이다. 새 장면을 준비하면 1이다. 잘못된 인수 -1, 보고 공간 부족 -3, 레이아웃 오류·시간 초과 등은 음수다. |

```cpp
int state = spinon_runtime_gpu_host_refresh_document(host, 5000, report, sizeof(report));
if (state == 1) draw(); // 뷰포트 동기화, GPU 제출, OS 컨트롤 갱신
if (state < 0) reportFailure();
```

V8 소유 스레드에서 변경한 문서를 CSS 작업자로 넘긴 뒤 세션 잠금을 풀고 예약 함수만 부른다. [전환의 새 값](0122-gpu-frames.md#진행-중인-전환)을 요청하면 프레임 신호를 전달한 스레드에서도 부른다. 콜백은 세션에 재진입하거나 UI 완료를 기다리지 않는다. 대기 중인 알림을 합치고 렌더가 시작된 뒤 도착한 알림은 다시 예약한다. JS 작업 횟수와 표시 횟수가 일치할 필요는 없다. tap이나 edit가 이미 최신 문서를 그렸다면 다시 제출하지 않는다.

Android는 Activity의 약한 참조와 렌더 스레드를 쓴다. onPause에서 보류하고 onResume에서 재개하며 유효한 표면에서만 갱신한다. iOS는 뷰의 약한 참조와 직렬 큐를 쓴다. 활성 해제와 창 분리 때 보류하고 활성 복귀와 재배치 때 상태를 동기화한다. 새 입력과 표면 변경으로 세대가 달라지면 이전 UI 응답은 폐기한다. 종료 중에는 세션 스레드를 회수한 뒤 알림 문맥을 해제한다.

이 경로는 GPU 제출을 요청한다. 실제 디스플레이의 표시 시각, 실기기 절전과 앱 강제 종료 뒤 복원, 전역 오류 이벤트는 보증하지 않는다.
