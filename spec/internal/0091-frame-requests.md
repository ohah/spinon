# 내부 인터페이스 0091 · 호스트 프레임 예약

**0.1.0-draft** · J04 · [사전 판정 기준](../../plan/j04-frame-requests.md) · [실행 근거](evidence/j04-frames-2026-12-27/README.md)

[프레임 세션](../../crates/spinon-runtime/src/session/frames.rs)은 OS가 제공하는 화면 갱신 기회에 JS를 한 번 실행한다. 기본 세션에는 두 함수가 없다. 웹은 브라우저가 제공한다. 프레임 콜백의 시각은 [표시 확인 토큰](0086-confirmed-button-input.md)과 독립적이다.

```js
const token = requestAnimationFrame(() => { throw Error("실행되면 안 됨"); });
cancelAnimationFrame(token);
requestAnimationFrame(start => {
  requestAnimationFrame(next => spinon.setText(String(next - start)));
});
```

- [V8 구현](../../native/v8/src/spinon_frames.inc)은 요청마다 콜백 하나를 보존하고 재사용하지 않는 양의 32비트 부호 없는 정수를 반환한다. 호출 불가 값은 TypeError, 대기 1,024건 초과나 번호 소진은 RangeError다. 취소는 인수를 Uint32로 변환한다. 인수 누락은 TypeError이며 변환 오류도 호출자가 받는다. 존재하지 않는 번호의 취소는 무시한다. 취소 반환값은 undefined다.
- 한 신호의 작업을 시작할 때 대기 번호를 등록 순서대로 복사한다. 실행 직전에 존재 여부를 확인하고 등록을 제거한다. 같은 작업의 시각은 동일하다. 콜백마다 마이크로태스크를 처리한다. 그 사이 취소가 적용되며 새 요청은 다음 신호를 기다린다. 일반 예외는 뒤 콜백을 중단하지 않는다. 실패한 묶음 수와 마지막 실패 묶음의 첫 오류를 다음 eval 또는 동기 dispatch 응답에 frame_failures, frame_status, frame_error로 한 번만 덧붙인다. 강제 실행 중단이면 남은 콜백은 후속 신호를 기다린다. 종료 시 전부 폐기한다.
- [C 경계](../../crates/spinon-ffi/include/spinon_ffi.h)는 spinon_runtime_session_new_with_animation_frames로 보류 상태의 새 세션을 만든다. 실패하면 NULL이다. 출력 버퍼는 기존 생성 함수와 같다. spinon_runtime_session_set_frame_epoch에 증가하는 양의 세대를 전달하면 활성화된다. 같은 활성 세대는 유지된다. 0은 아직 선택하지 않은 신호만 지우고 JS 요청은 유지한다. 보류 전 세대를 재사용하지 않는다.
- UI는 spinon_runtime_session_try_submit_frame(session, epoch, id, age_us)로 해당 세대에서 증가하는 양의 ID와 OS 프레임 이후 경과한 마이크로초를 보낸다. 두 설정·접수 함수는 성공 0, 잘못된 입력·세대·일반 세션 -1, 종료 -6이다. 접수의 잠금 경합은 -5이며 UI는 다음 새 신호를 사용할 수 있다. 유효한 세션의 해제와 호출을 겹치지 않는다.
- [스케줄러](../../crates/spinon-runtime/src/session/scheduler.rs)는 대기 신호 하나를 더 최신 신호로 교체한다. [가중 순환 세션](0006-js-task-scheduler.md#가중-순환-세션)은 일반 등급의 차례에 프레임을 처리한다. 기존 세션은 입력을 우선하고 백그라운드 명령보다 프레임을 먼저 처리한다. 두 정책 모두 타이머 기한과 일반 명령의 대기 시작 시각을 프레임이 처음 대기한 시각과 비교한다. 같은 세대에서 대기 신호를 교체해도 대기 순서는 유지한다. 시각이 같으면 일반 명령, 타이머, 프레임 순이다. 이미 선택한 프레임을 보류 호출로 중단하지 않는다.
- Android 시험 앱은 Choreographer 프레임과 System.nanoTime, iOS 시험 앱은 CADisplayLink.timestamp와 CACurrentMediaTime의 차이를 전달한다. 이 값과 마지막으로 수락한 신호의 접수 이후 대기 시간을 [세션 경과 시간](0090-scheduler-clock.md)에서 빼고 0과 이전 콜백 시각을 하한으로 삼아 0.1ms 단위로 내린다. JS 실행 시각이나 GPU 제출·표시 시각과 일치한다고 보장하지 않는다. 프레임 요청만으로 화면이 제출되지 않는다.

플랫폼이 신호를 보내지 않으면 요청은 대기한다. 타이머로 대신 호출하지 않는다. [CLI 문서 앱](0122-gpu-frames.md)은 콜백에서 변경한 문서를 GPU에 제출한다. 브라우저 오류 이벤트와 공개 API 적합성은 남아 있다.

[호스트 시각 중복 처리](evidence/j04-repeat-2026-12-27/README.md)는 동일한 활성 세대에서 마지막으로 수락한 시각 이하인 양의 신호를 다시 제출하지 않고 다음 OS 신호를 기다린다. 앱 내부 결과 1은 이 경우만 나타내며 세션의 반환값은 바뀌지 않는다.
