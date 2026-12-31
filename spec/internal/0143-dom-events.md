# 0143 · 문서 노드의 JS 이벤트와 리스너 수명

2026-12-28 · 0.1.0-draft · J12 일부 · [계획](../../plan/j12-dom-events.md) · [앱과 세션 실행 기록](evidence/j12-dom-events-2026-12-28/README.md) · [수명 계약](0021-s03-dom-node-lifecycle.md)

웹은 브라우저의 [DOM 이벤트](https://dom.spec.whatwg.org/#concept-event-dispatch)를 사용한다. 모바일은 작업을 활성화한 V8 문서 세션에서 Node, Document, Element, Text에 [EventTarget](../../native/v8/src/spinon_abort_facade.inc)을 연결한다. 내부 생산자만 사용하는 오류·취소 알림과 JS의 dispatchEvent 호출을 구분한다.

```js
const pane = document.createElement('div')
const row = document.createTextNode('항목')
pane.appendChild(row)
const scope = new AbortController()
pane.addEventListener('choose', e => e.preventDefault(), {
  capture: true, signal: scope.signal
})
const choose = () => row.dispatchEvent(new Event('choose', {
  bubbles: true, cancelable: true
}))
console.log(choose())
scope.abort()
console.log(choose())
```

첫 호출은 false, 리스너를 제거한 뒤에는 true다. DOM 변경 없이 JS가 동기 전송하며 isTrusted는 false다. 실제 버튼을 누른 것처럼 기본 동작을 실행하지 않는다.

## 전송 순서

- 시작할 때 현재 트리에서 경로를 정한다. 문서에 연결한 대상은 globalThis와 document를 거쳐 내려오고 분리된 트리는 그 트리의 최상위에서 시작한다. 캡처 단계 1, 대상 단계 2에서 캡처·비캡처 순서, bubbles가 참이면 버블 단계 3을 거친다. 전송 중 이동은 다음 전송부터 반영한다. composedPath는 대상부터 담은 사본을 돌려준다.
- 대상·단계마다 리스너 목록을 복사한다. 복사 뒤 제거한 항목도 건너뛴다. 이름·함수 또는 객체·capture가 같으면 중복 등록하지 않는다. once는 호출 전에 해제하고 signal 취소는 해당 항목을 제거한다. 함수의 this는 현재 대상, handleEvent의 this는 등록한 객체다.
- stopPropagation은 현재 단계의 남은 같은 대상 리스너까지 실행하고 stopImmediatePropagation은 그 자리에서 멈춘다. 취소할 수 있는 이벤트만 preventDefault로 취소한다. passive 안에서는 취소되지 않는다. 전송이 끝나면 currentTarget은 null, 단계는 0, 경로는 빈 배열이다. target과 취소 상태는 남는다.
- 같은 Event를 전송 중 다시 보내면 InvalidStateError다. 잘못된 수신자·이벤트와 인수가 빠진 호출은 TypeError다. 리스너 예외는 기존 단일 대상처럼 콘솔에 보고하고 다음 항목을 실행한다. 브라우저의 전역 오류 보고 전체, shadow tree, 신뢰된 입력, 키보드·접근성, 기본 동작, 관찰자는 이 계약에 포함하지 않는다.

## 이벤트 처리기 프로퍼티

2026-12-31 · 0.1.0-draft · [계획](../../plan/j12-event-handlers.md) · [호출과 회수 기록](evidence/j12-event-handlers-2026-12-31/README.md)

모바일의 지속 세션에서 [접근자](../../native/v8/src/spinon_dom_events.inc)는 HTML 요소 103개, 문서 118개, 전역 객체와 HTML 요소에 공통인 100개 이름을 지원한다. 전체 이름과 전송할 때의 대소문자는 [Chrome 비교표](evidence/j12-event-handlers-2026-12-31/chrome.json)의 fields에 있다. 전역 onerror는 [기존 오류 처리](../../native/v8/src/spinon_error_events.inc)를 유지한다. 프로퍼티가 존재해도 OS가 같은 이름의 이벤트를 보내거나 해당 장치·기능을 제공한다는 뜻은 아니다.

- 일반 처리기의 초기값은 null이다. 함수를 대입하면 해당 대상의 비캡처 목록에 한 번 등록한다. 교체하면 현재 전송에서도 아직 방문하지 않은 항목에 새 함수가 보인다. null 또는 원시 값을 대입하면 제거한다. 다시 등록하면 그때의 순서로 들어간다. 호출할 수 없는 객체는 값과 순서만 보관한다. 잘못된 수신자로 읽거나 쓰면 TypeError가 발생한다.
- addEventListener에 같은 함수를 등록해도 별개다. 전송 중단·예외·수명은 기존 리스너와 같다. 전역 객체 자체에 직접 dispatchEvent를 호출한 경우에는 캡처 플래그와 무관하게 등록 순서로 한 번 순회한다.
- 처리기는 현재 대상을 this로, 이벤트를 인수 하나로 받는다. 정확히 false를 반환할 때만 취소할 수 있는 이벤트를 취소한다. 문서와 전역의 wheel과 mousewheel은 수동 리스너로 취급하므로 취소되지 않는다. 전파 중단과 앱 호출 여부는 [클릭 계약](0144-button-click.md)을 따른다.
- cloneNode로 프로퍼티 처리기를 복사하지 않는다. 모바일에서 문자열을 코드로 컴파일하지 않는다. 웹의 인라인 속성, 창 전용 처리기 전체와 기본 동작은 이 계약에 포함하지 않는다.

[사용 예제와 해제](../api/html-observations.md#이벤트-처리기-대입)

## 참조와 회수

[초기화](../../native/v8/src/spinon_tasks.inc) 시 앱에 설치 함수를 공개하지 않고 기존 이벤트 저장소와 [노드](../../native/v8/src/spinon_dom_events.inc)를 연결한다. 리스너 테이블은 JS WeakMap이다. 연결한 대상은 문서로부터 유지한다. 분리된 트리에 리스너가 있으면 트리 구성원 각각을 약한 키로 묶어 한 구성원으로부터 리스너 대상에 도달할 수 있게 한다. 어느 구성원에도 도달할 수 없으면 대상과 자신의 콜백 순환도 회수 대상이 된다. C++ 노드별 강한 핸들을 만들지 않는다.

숫자 ID 목록은 정리 표식만 보유한다. 등록·해제와 문서 또는 렌더러의 성공한 변경 뒤 관계를 갱신한다. 거부된 변경은 기존 연결을 보존한다. 리스너가 있는 경우 대상별 조상 탐색과 분리된 해당 트리별 순회 및 객체 생성 비용이 든다. 큰 트리의 처리 시간, 외부 C 루트로만 살아 있는 트리, 장기 체류와 일반 실행의 GC 시점은 검증하지 않았다. [세션 검사](../../spikes/js-compat/listener-checks.inc)는 별도 빌드의 강제 회수에서만 기준선 복귀를 판정한다.

## 사용자 정의 이벤트

모바일 문서 앱에서 [이벤트 생성자](../../native/v8/src/spinon_abort_facade.inc)는 하나의 JS 실행 환경 안에서 값을 전달한다.

```js
const selection = { index: 2 }
const change = new CustomEvent('choose', {
  detail: selection, bubbles: true, cancelable: true
})
parent.addEventListener('choose', event => {
  if (event.detail.index < 0) event.preventDefault()
})
const accepted = child.dispatchEvent(change)
```

- 이름은 필수다. 이름을 먼저 문자열로 바꾼 뒤 bubbles, cancelable, composed, detail을 차례로 읽는다. 객체와 심벌 등 detail의 원본을 유지한다. 생략과 undefined는 null이다. UIEvent의 숫자 detail과 별개다. 잘못된 수신자와 옵션 사전은 TypeError로 거부한다.
- Event의 srcElement는 target과 같다. cancelBubble에 참을 대입하면 현재 대상의 남은 리스너가 끝난 후 전파를 멈춘다. 거짓을 써도 취소한 전파가 재개되지 않는다. returnValue는 defaultPrevented의 반대다. 거짓을 대입하면 preventDefault와 같은 조건으로 취소한다. 참을 대입해도 이미 취소한 결과는 유지한다.
- initEvent와 initCustomEvent는 이름과 두 불리언 값으로 초기화한다. initCustomEvent의 네 번째 인수는 새 detail이다. initEvent는 기존 detail을 유지한다. 전송 중에는 인수를 변환한 뒤 상태를 바꾸지 않는다. 그 외에는 취소, 전파 중단과 신뢰 표지를 지운다. Chrome 159와 같이 마지막 target, composed, timeStamp를 유지한다.
- [두 번들러에서 확인한 26개 항목](evidence/j12-custom-event-2026-12-29/README.md)은 앱이 직접 생성한 이벤트를 다룬다. 다른 스레드로의 복사, 다른 세션과의 전달과 브라우저 기본 동작은 포함하지 않는다.

## 터치로 활성화한 경로

0.1.0-draft · C20, S08, X16 · [사용 예](../api/html-observations.md#터치와-활성-표시) · [비교 조건](../../plan/c20-tap-state.md) · [실행 기록](evidence/c20-tap-state-2026-12-30/README.md)

1. Android와 iOS의 [문서 호스트](../../packages/cli/native/app.h)는 승인된 단일 터치에는 spinon_runtime_gpu_host_tap, 접근성 실행에는 spinon_runtime_gpu_host_activate를 쓴다. 두 함수의 [C 선언](../../crates/spinon-ffi/include/spinon_ffi.h)은 같은 인수를 받는다. draw와 같은 큐에서 유효한 host와 물리 좌표, 0보다 큰 대기 시간, 호출 동안 쓸 수 있는 출력 버퍼와 크기를 전달한다. 성공은 0이다. 접근성 동작은 다시 보내지 않는다. JS 호출 전 대상 불일치인 -13에서만 화면을 갱신한 뒤 같은 버튼임을 확인한 터치를 한 번 다시 시도한다. 다른 오류와 JS 예외에서는 재전송하지 않는다.
2. [문서 세션](../../crates/spinon-runtime/src/session.rs)의 try_dispatch_touch는 제출 장면의 세대·문서 번호·렌더 트리 번호, 연결과 소유권을 기존 활성화 경로에서 검사한다. try_dispatch_presented와 마찬가지로 대상 거절만 Err다. Ok에서는 응답의 status로 성공 여부를 구분한다. 접근성·뒤로 가기와 일반 JS 호출은 새 활성 경로를 만들지 않는다.
3. [문서 브리지](../../crates/spinon-runtime/src/host/document/tap.rs)는 클릭을 호출하기 전에 적중 요소와 조상 경로 및 해제 시각 한 개를 기록한다. [문서 사본](../../crates/spinon-core/src/document/snapshot.rs)의 with_tap_activation은 연결된 요소에만 Active를 붙인다. 클릭 대상인 가장 가까운 버튼이나 링크와 적중 요소는 다를 수 있다. 비활성 버튼에는 클릭을 전달하지 않는다. 선택자 조회와 스타일 계산에 같은 상태를 사용한다. 새 탭은 앞선 탭을 대체한다. 성공한 커밋에서 분리나 경로 변경을 확인하면 폐기한다. 하나의 원자적 커밋 안에서 원래 경로로 돌아온 경우에는 최종 경로를 사용한다.
4. [스케줄러](../../crates/spinon-runtime/src/session/scheduler.rs)는 JS 타이머 정지와 독립적으로 대기한다. 현재 해제 기한은 처리 시작 후 150ms다. 기한이 지나면 실행 중인 JS 작업이 끝난 뒤 다음 작업 선택 전에 해제한다. 새 스레드나 JS 타이머를 만들지 않는다. 표시 시작과 해제 시 문서 내용의 변경과 별도로 스타일 번호를 올리고 배치를 다시 계산한다. 해제를 제출하면 호스트를 깨운다. 오래 걸리는 처리기는 중간 화면을 건너뛸 수 있다. 이 값은 내부 표본에 따른 초기값이며 공개 시간 계약은 미정이다.
