# 0122 · 문서 앱의 OS 프레임 예약

**0.1.0-draft** · J04 · [판정 기준](../../plan/j04-gpu-frames.md) · [실행 근거](evidence/j04-gpu-frames-2026-12-28/README.md)

[프레임 요청과 취소](0091-frame-requests.md)의 시각·순서·오류·1,024건 대기 한도를 CLI 모바일 문서 세션에도 적용한다. 웹은 브라우저의 구현을 사용한다. 일반 세션과 전용 카운터에는 함수를 추가하지 않는다. [JS 호출 예제](../api/js-session.md#프레임과-시계)는 화면 갱신이 필요하면 프레임 안에서 렌더러 상태를 바꿀 수 있다.

## 예약과 수명

[소유 스레드](../../crates/spinon-runtime/src/session/actor.rs)가 작업과 마이크로태스크를 끝낸 뒤 [V8의 대기 목록](../../native/v8/src/spinon_frames.inc)을 확인한다. [스케줄러](../../crates/spinon-runtime/src/session/frames.rs)는 활성 세대에 미처리 콜백이 있고 예약하거나 접수한 신호가 없을 때 한 번 알린다. 마지막 콜백을 취소해도 이미 예약한 신호 한 번은 도착할 수 있다. 실행할 콜백이 없으면 재예약하지 않는다.

Android는 Choreographer, iOS는 한 번만 받는 CADisplayLink를 사용한다. 비활성화 또는 표면 분리 시 아직 선택하지 않은 신호를 버리고 콜백은 유지한다. 새 세대로 활성화하면 남은 요청을 알린다. 이미 실행 중인 JS를 중단하지 않는다. 이전 세대의 UI 알림과 신호는 버린다.

OS 시각부터 렌더 큐의 전달 시점까지 경과한 시간과 세션 큐 대기를 반영한다. 콜백은 V8 소유 스레드에서 실행한다. 문서가 바뀐 경우에만 [표시 예약](0121-gpu-document-wakeup.md)을 거쳐 화면과 접근성 요소를 갱신한다. OS 프레임 수와 JS 콜백 수, GPU 제출 수는 서로 다를 수 있다.

## C 호출

[헤더](../../crates/spinon-ffi/include/spinon_ffi.h)와 [구현](../../crates/spinon-ffi/src/runtime_gpu/ffi/frames.rs)의 세 함수는 렌더 큐가 소유한 유효한 호스트를 받는다. 동시에 해제하지 않는다. 성공 0, null·잘못된 인수·신호를 받지 않는 세션은 -1, 종료는 -6이다.

| 함수 | 계약 |
| --- | --- |
| spinon_runtime_gpu_host_watch_frames(host, wake, context) | 첫 활성화 전 한 번 등록한다. 중복은 -1이다. wake(context, epoch)는 V8 또는 렌더 스레드에서 호출한다. OS 예약만 하며 재진입하거나 대기하지 않는다. context와 wake는 host_free 반환까지 유효해야 한다. |
| spinon_runtime_gpu_host_frame_epoch(host, epoch) | 보류는 0, 재개는 이전보다 큰 양수다. 같은 활성 세대를 유지할 수 있다. |
| spinon_runtime_gpu_host_submit_frame(host, epoch, id, age_us) | 현재 세대의 양수 신호 번호와 경과 마이크로초를 받는다. 호스트는 OS 시각을 번호로 사용하며 같은 시각이 오거나 잠금 경합으로 -5를 받으면 다음 신호를 요청한다. 이미 처리한 번호와 이전 세대는 -1이다. |

실기기 주사율, 전력, 화면 표시 완료 시각과 브라우저의 모든 작업 출처 사이 순서까지 보장하지 않는다.
