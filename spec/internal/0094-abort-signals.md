# 내부 인터페이스 0094 · 작업 취소와 파생 신호

**0.1.0-draft** · J05 · [비교 계획](../../plan/j05-abort.md) · [실행 근거](evidence/j05-abort-2026-12-27/README.md)

모바일의 [V8 작업 세션](../../native/v8/src/spinon_tasks.inc)에 [신호와 단일 대상 이벤트](../../native/v8/src/spinon_abort_facade.inc)를 설치한다. 웹에서는 브라우저가 제공한다.

```js
const controller = new AbortController();
const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(500)]);
const reason = new Error("화면 종료");
signal.addEventListener("abort", () => console.log(signal.reason === reason), {once:true});
controller.abort(reason); // 같은 작업 안에서 true
controller.abort("재시도"); // 기존 사유 유지
```

- JS 소유 스레드에서 최초 사유를 확정한다. reason을 생략하거나 undefined이면 AbortError, 만료 시 TimeoutError를 쓴다. throwIfAborted는 저장된 값 자체를 던진다. any는 전체 입력 타입을 먼저 검사한다. 이미 취소된 입력 중 첫 사유를 선택하거나 원본 신호에 직접 연결한다.
- 전파할 모든 파생 신호를 먼저 취소 상태로 바꾸고 원본과 파생 신호의 순서로 동기 이벤트를 보낸다. 리스너 제거 예약은 이벤트보다 먼저 실행한다. 이벤트마다 등록 순서를 복사하고 중간 삭제·once·stopImmediatePropagation을 반영한다. 리스너 예외는 콘솔 진단에 남기며 다음 리스너를 실행한다.
- 파생 신호에 리스너나 제거 예약이 있으면 원본이 파생 신호를 유지한다. 그 외 연결은 약한 참조와 정리 콜백으로 관리한다. 취소되면 연결을 끊는다. 타임아웃 자체는 만료 또는 세션 종료까지 내부 예약이 유지한다.
- 지연은 부호 없는 64비트 범위의 밀리초다. 변환 불가·범위 초과는 TypeError, 세션 타이머 총 1,024개 한도 초과는 RangeError다. JS에서 일반 번호로 지울 수 없고 긴 지연은 2,147,483,647ms 이하로 분할한다. J02 보류 중에는 만료 작업 실행을 미룬다. 웹의 활성 시간과 정확히 같은 시계는 보장하지 않는다.
- Event와 EventTarget은 단일 대상 전용이다. 노드 트리 캡처·버블·이벤트 위임, 실제 입력, 네트워크 작업 중단, GC 시점과 DOM 예외 전체 목록은 검증 범위 밖이다.
