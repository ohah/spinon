# 내부 인터페이스 0088 · 세션의 콘솔과 Promise 거절 진단

**0.1.0-draft** · J02 · [계획](../../plan/j02-runtime-diagnostics.md) · [구현](../../native/v8/src/spinon_diagnostics.inc) · [세 환경 실행 결과](evidence/j02-diagnostics-2026-12-27/README.md)

[0084의 세션](0084-runtime-tasks.md)에서만 활성화한다. 앱의 값, 객체나 거절 사유를 로그에 복제하지 않고 오류와 작업 순서를 조사하기 위한 내부 진단이다.

```js
console.warn("잠시 뒤 처리", 1);
const p = Promise.reject(1);
queueMicrotask(() => p.catch(() => {}));
Promise.reject(2);
```

이 입력의 세션 응답에는 `task_console=warn:2 rejected=1 untracked=0 console_dropped=0`가 추가된다.

1. console의 debug, log, info, warn, error는 undefined를 반환한다. 수신 객체에 의존하지 않는다. 인수를 읽거나 문자열로 변환하지 않고 호출 순서·메서드·인수 수를 보존한다. 회수 사이에 처음 16건을 기록하고 나머지 건수는 console_dropped에 더한다. 브라우저의 서식 지정, 콘솔 UI와 로그 본문은 제공하지 않는다.
2. V8이 처리기가 없다고 통지한 Promise를 작업당 최대 64개까지 일시 보관한다. 작업을 마칠 때까지 처리기가 붙지 않은 후보 수를 rejected에 더한다. 같은 작업에서 처리한 경우와 마이크로태스크가 처리기를 붙인 경우는 제외한다. 다음 작업에서 붙인 처리기는 이전 집계를 취소하지 않는다. 후보 한도 초과분과 실행 강제 중단으로 판정하지 못한 후보는 untracked에 더한다. 처리되지 않았다고 단정하지 않는다.
3. JS 예외·타이머·이벤트 처리 상태와 이 집계는 독립적이다. V8 소유 스레드에서 `spinon_v8_runtime_take_diagnostics`를 호출하면 누적 내용을 한 번 돌려준다. 내용이 없거나 런타임이 NULL이면 NULL을 반환한다. 유효한 런타임의 반환 포인터는 다음 회수나 런타임 해제 전까지만 유효하다. 세션의 eval 또는 동기 dispatch 보고서를 작성할 때 복사한다. 호출자가 출력 버퍼를 작게 주면 기존 보고서처럼 잘릴 수 있다.
4. 타이머와 [0087의 비동기 버튼](0087-button-queue.md)에서 생긴 진단은 다음 보고서에 포함한다. 세션 종료 시 읽지 않은 진단과 대기 중인 핸들을 버린다. 세션 사이에 승계하지 않는다.

후속 [앱 오류 이벤트](../api/task-errors.md)에서는 비동기 통지·취소와 event_dropped를 추가했다. 이 문서의 최초 집계 실험에서 모바일 두 대상의 호스트는 같은 집계 규칙을 사용했다. 브라우저에서 발생하는 unhandledrejection과 rejectionhandled 이벤트, 기본 동작 취소, 이벤트 루프의 서로 다른 작업 출처 사이 순서와 개발 도구 출력을 지원한다고 판정하지 않는다.
