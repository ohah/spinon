# 비동기 오류 이벤트와 콘솔

**0.1.0-draft** · J02 · 첫 공개 버전 미정 · [사전 비교](../../plan/j02-events.md) · [실행 기록](../internal/evidence/j02-events-2026-12-28/README.md)

[세션 작업](../internal/0084-runtime-tasks.md)을 설치한 내부 Android·iOS V8에서 사용한다. 웹은 브라우저 구현을 사용한다. 새 배포판으로의 이전 절차는 없다.

```js
const reason = {}
globalThis.addEventListener("unhandledrejection", event => {
  if (event.reason !== reason) return
  event.preventDefault()
  setTimeout(() => event.promise.catch(() => {}), 20)
})
globalThis.addEventListener("rejectionhandled", event => {
  if (event.reason === reason) console.info("처리 완료")
})
Promise.reject(reason)
```

## 앱의 리스너

전역 addEventListener, removeEventListener와 dispatchEvent는 [단일 대상 이벤트](../internal/0094-abort-signals.md)를 쓴다. 같은 함수를 중복 등록하면 한 번만 부른다. once, passive, signal 옵션을 받는다. 실제 통지는 isTrusted가 true다. 직접 만든 이벤트를 보내면 false다. 전송 중에만 currentTarget이 전역 객체다.

- 타이머, queueMicrotask, [프레임](../internal/0122-gpu-frames.md) 콜백이 던지면 즉시 error를 보낸다. ErrorEvent의 error는 던진 값이다. message, filename, lineno와 colno는 V8이 제공하는 정보다. 위치가 없으면 빈 문자열과 0이다. 브라우저와 문구와 파일명이 다를 수 있다. onerror에는 이 순서로 네 값과 원본 오류를 넘긴다. true 반환 또는 preventDefault()로 기본 오류 보고를 막을 수 있다.
- 같은 작업의 마이크로태스크까지 처리되지 않은 거절은 이후 별도 작업에서 처리기 유무를 다시 확인하고 unhandledrejection으로 보낸다. PromiseRejectionEvent의 promise와 reason은 원본이다. 통지 도중 catch를 붙이면 후속 통지는 없다. 통지가 끝난 뒤 처리하면 rejectionhandled를 한 번 예약한다. 앞 이벤트만 취소할 수 있다. 속성 처리기 onunhandledrejection의 false 반환도 취소다. 취소해도 처리기가 생기거나 거절 집계가 바뀌지 않는다.
- 최초 속성 처리기는 null이다. 함수 대입은 같은 자리에서 교체하며 함수 이외의 대입은 제거한다. 수동 생성은 new ErrorEvent(type, init?)와 new PromiseRejectionEvent(type, {promise, reason})이다. 실제 Promise가 아니면 TypeError다. Web IDL의 전체 속성 기술자와 사전 변환 순서는 보장하지 않는다.
- 전송 중 리스너 자체가 던진 오류는 콘솔 진단으로 넘긴다. 다른 리스너와 이후 작업은 계속한다. 동기 eval, 모듈 로드, 네이티브 명령의 실패와 강제 중단은 호출자에게 전달한다. 종료한 세션에 알림을 보내지 않는다.

## 집계와 보류

[콘솔 집계](../internal/0088-runtime-diagnostics.md)는 debug, log, info, warn, error의 메서드와 인수 개수만 회수당 16건까지 기록한다. 나머지는 console_dropped로 센다. 각 메서드는 undefined를 반환한다. 모바일은 인수를 열거나 서식을 적용해 본문을 출력하지 않는다. 웹에서는 브라우저 콘솔이 작동한다. CLI 개발 중 [위치 진단](../../packages/cli/src/runtime.mjs)은 별도다. 처리하지 않은 예외가 호출자에게 돌려주는 기존 오류 메시지와도 구분한다.

[소유 스레드](../../native/v8/src/spinon_diagnostics.inc)는 한 작업에서 거절 후보를 64개까지 받는다. 후보 초과분과 강제 종료로 판정하지 못한 수는 untracked다. 통지 대기는 최대 128개로 타이머 1,024개와 독립적이다. 전송 대기가 가득 차면 새 알림을 버린다. 전송 후에는 최대 128개를 약한 참조로 추적한다. 빈 참조를 정리해도 가득 차면 가장 오래된 추적을 종료한다. 이 두 손실의 합계가 양수일 때만 event_dropped가 보고서에 붙는다. 거절 사유와 Promise 본문을 복사하지 않는다.

[실행기](../../native/v8/src/spinon_tasks.inc)는 타이머와 알림의 준비 시각을 비교하며 같으면 타이머를 먼저 처리한다. 알림 한 건 뒤에 마이크로태스크를 처리한다. 비활성 상태에서는 [보류 규칙](../internal/0089-timer-lifecycle.md)을 적용한다. 다른 종류의 작업끼리 순서는 브라우저와 다를 수 있다. 실제 장치, 브라우저 전체 Window 객체와 개발자 도구는 검증 범위 밖이다.
