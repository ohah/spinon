# 0144 · 제출한 문서의 버튼과 링크 활성화

2026-12-28 · 0.1.0-draft · J12 일부 · [계획](../../plan/j12-button-click.md) · [실행 기록](evidence/j12-button-click-2026-12-28/README.md) · [리스너 호출 순서](0143-dom-events.md)

## 입력 경계

[세션](../../crates/spinon-runtime/src/session/actor.rs)은 제출한 화면에서 선택한 대상을 처리할 때 현재 문서·변경 번호와 렌더러의 소유권 및 활성 여부를 검사한다. 거부한 대상에는 콜백도 이벤트도 보내지 않는다. 승인한 대상만 [V8 내부 함수](../../native/v8/src/spinon_v8.cc)로 호출한다. 기존 숫자 ID 전송, 입력 문자열, 뷰포트와 JS의 dispatchEvent는 이 함수를 호출하지 않는다. 작업을 설치한 문서 앱에서만 사용하며 V8 세션 종료 시 함수 참조를 해제한다.

[버튼·링크 확인](../../native/v8/src/spinon_dom_events.inc) 뒤 선택한 요소에 bubbles, cancelable, composed와 isTrusted가 참인 Event를 보낸다. isTrusted는 내부 경로가 승인한 입력을 뜻한다. 접근성 API와 가상 기기에서 합성한 플랫폼 입력도 포함하므로 사람의 물리 입력이나 권한 부여를 증명하지 않는다. 내부 링크도 같은 전파 경로를 사용한다.

## 콜백

[전파 함수](../../native/v8/src/spinon_abort_facade.inc)는 대상의 비캡처 리스너 뒤에 어댑터를 한 번 호출한다. 문서 캡처에서 전파를 멈추거나 대상 리스너가 즉시 중단을 요청하면 호출하지 않는다. 대상의 preventDefault는 defaultPrevented에 기록한다. 어댑터는 기존 숫자 ID와 이벤트를 받고, 어댑터 오류는 실행 결과로 전달한다. JS로 다시 보낸 이벤트는 신뢰를 잃으며 이 콜백을 실행하지 않는다.

## 스크립트로 호출한 클릭

2026-12-31 · 0.1.0-draft · J12·R01 · [사용 예](../api/html-observations.md#스크립트에서-클릭-호출) · [비교 근거](evidence/j12-script-click-2026-12-31/README.md)

[모바일 문서의 이벤트 설치](../../native/v8/src/spinon_dom_events.inc)에서 HTMLElement에 click 메서드를 추가한다. 호출 시 다음 규칙을 적용한다.

- HTML 요소의 실제 수신자를 확인한다. 다른 이름공간의 요소나 프로토타입만 같은 객체는 TypeError를 낸다. 문서의 현재 :disabled 판정을 사용한다. 비활성 컨트롤과 이미 같은 호출을 처리 중인 요소는 이벤트를 보내지 않는다. 첫 legend 예외가 적용되는 fieldset을 포함해 [폼 상태](../../crates/spinon-style/src/stylo_dom/form_controls.rs)를 따른다.
- [비공개 전파 함수](../../native/v8/src/spinon_abort_facade.inc)는 새 [PointerEvent](0152-input-events.md)를 생성한다. 이름은 click, bubbles와 cancelable, composed는 참, isTrusted는 거짓이다. view는 현재 전역이고 pointerId는 -1, pointerType은 빈 문자열이다. 앱이 공개 생성자, matches 또는 dispatchEvent를 바꿔도 같은 경로를 사용한다.
- [DOM 전파](0143-dom-events.md)는 동기적이다. preventDefault로 취소해도 반환값은 undefined다. 전파 중 다른 요소의 click 호출은 허용하고, 예외와 취소를 거친 뒤에는 같은 대상의 후속 호출도 허용한다. 분리한 요소는 현재 트리 안에서만 전파한다.
- JS로 호출한 click과 dispatchEvent 재전송은 [승인된 입력의 앱 처리기](#내부-링크와-처리기-인자)를 요청하지 않는다. 모바일의 버튼·내부 링크에 대한 기기 입력은 기존 승인 경로를 사용한다. 스크립트에서 직접 PointerEvent를 보낸 경우에만 해당하는 필드 값을 OS 입력의 측정치로 해석하지 않는다.

## 내부 링크와 처리기 인자

2026-12-29 · 0.1.0-draft · [계획](../../plan/j12-routed-click.md) · [세 어댑터 실행](evidence/j12-routed-click-2026-12-29/README.md) · [개발 앱](evidence/j12-routed-async-2026-12-29/README.md)

모바일의 [대상 검사](../../crates/spinon-runtime/src/host/document.rs)는 자손에서 올라가며 렌더러가 소유한 활성 button 또는 a를 찾는다. [문서 연결](../../native/v8/src/spinon_dom_events.inc)이 이 요소를 조회하면 [입력 함수](../../native/v8/src/spinon_abort_facade.inc)는 신뢰된 click을 한 번 전송한다. 링크의 대상도 선택한 a다. 실제로 누른 글자나 자손을 별도 target으로 노출하지 않는다.

```js
import {createMemoryRouter} from '@spinon/router'
import {routeLink} from '@spinon/router/svelte'

const router = createMemoryRouter({routes: ['/', '/news']})
const visit = routeLink(router, '/news')
document.addEventListener('click', event => {
  if (event.target === document.getElementById('visit')) event.preventDefault()
}, {capture: true, once: true})
```

마운트한 링크의 id에 visit, href에 /news, 처리기에 visit 함수를 연결한다. 첫 클릭은 문서 캡처에서 취소된다. 처리기는 호출되지만 defaultPrevented가 참이므로 위치는 /에 머문다. 다음 클릭은 처리기가 브라우저 기본 동작을 취소하고 메모리 기록에 /news를 추가한다. 취소 여부를 확인하지 않고 직접 push를 호출하는 사용자 코드까지 차단하지 않는다.

- 모바일의 [React](../../packages/react/src/document.mjs) onClick, [Vue](../../packages/vue/src/document.mjs) @click, [Svelte](../../packages/svelte/src/document.mjs) onclick은 대상 단계에서 원래 Event 한 개를 받는다. 처리기 안에서 currentTarget은 링크 또는 버튼이다. 전송 후 currentTarget은 null, eventPhase는 0, composedPath()는 빈 배열이다. 전송 중 같은 객체를 다시 보내면 InvalidStateError다. 전송 뒤 JS로 다시 보내면 isTrusted가 거짓이 되고 모바일 어댑터는 다시 호출되지 않는다.
- 처리기는 대상의 비캡처 리스너 뒤, 조상의 버블 리스너 앞에 실행된다. 문서 캡처에서 전파를 중단하거나 대상에서 즉시 중단하면 처리기에 도달하지 않는다. 처리기에서 stopPropagation을 호출하면 이후 문서 버블을 막는다. passive 리스너의 preventDefault는 취소 상태를 바꾸지 않는다. 처리기 예외가 전파돼도 진행 중인 전송 상태를 해제한다.
- 내부 onEvent는 승인된 클릭과 [한 줄 입력](0109-document-controls.md#편집-이벤트-전달)에 네 번째 인자로 각각 해당 Event를 전달한다. 기존 어댑터의 첫 세 자리인 노드 번호, 문자열 또는 스크롤 위치, 높이를 유지한다. 이전 호스트 또는 숫자 키만 전달하는 경로에서 클릭 처리기는 인자 없이 실행된다. 입력 문자열과 뷰포트에는 클릭을 합성하지 않는다. 이전 앱의 콜백이 인자 개수에 의존한다면 새 번들과 새 호스트에서 다시 확인해야 한다.
- 웹은 각 프레임워크의 기존 이벤트를 사용한다. React DOM에서는 nativeEvent로 원래 이벤트를 읽는다. 모바일은 React SyntheticEvent 전체, 포인터 좌표나 수정 키를 제공하지 않는다. 이번 취소는 JS 전파와 앱 라우터에 적용된다. 플랫폼의 [외부 주소 승인](../api/router.md#외부-링크), 권한·파일 선택, OS 기본 동작이나 표시 완료를 취소하지 않는다. 키보드와 보조 기술의 전체 경로는 미검증이다.

## 터치 중 교체

[SC-INPUT-001](evidence/s08-touch-2026-12-28/README.md)에서 일반 탭을 끝낸 위치로만 판정하면 타이머가 같은 자리에 넣은 새 버튼도 눌렸다. Android와 iOS는 터치 시작 좌표와 그때 메인 큐가 인수한 컨트롤 순번을 보관한다. 렌더 큐에서 앞선 결과가 바뀌었다면 아래의 확인을 거친다. 스크롤에는 기존 이동 판정을 사용한다. 이 순번은 두 큐 사이에서만 유효하며 OS 표시 프레임 ID와 구별한다. Chrome 159의 기본 터치는 교체된 버튼에 click을 전달했다.

## 연속 입력

2026-12-29 · `0.1.0-draft` · [E07 반복 시험](evidence/e07-lifecycle-2026-12-29/README.md) · [교체와 취소 회귀](evidence/e07-touch-2026-12-29/README.md)

1. [Android](../../packages/cli/native/SpinonActivity.java)와 [iOS](../../packages/cli/native/ios.mm)의 문서 앱은 앞 탭을 처리 중일 때 시작한 한 손가락 터치도 관찰한다. 종료까지 먼저 도착하면 [iOS](evidence/e07-ios-burst-2026-12-29/README.md)와 [Android는 각각 세 건](evidence/e07-android-burst-2026-12-29/README.md)까지 각 터치 종료부터 500 ms 동안 보관한다. [Android](evidence/e05-android-expiry-2026-12-29/README.md)와 iOS는 새 탭을 보류하기 전에 종료부터 500ms를 **초과**한 입력을 순서대로 제거한다. 정확히 500ms인 탭은 아직 유효하다. 남은 세 건이 모두 유효하면 이후 도착한 탭을 보관하지 않는다. 다음 컨트롤 전달 시 활성 화면과 새 순번을 확인한다. 여러 손가락, 터치 취소, 수명 변경, 정지, 드래그나 실패가 있으면 보류한 탭을 폐기한다. 뒤에 시작한 한 손가락 접촉이 진행 중이면 판정을 기다렸다가 먼저 끝난 탭부터 하나씩 꺼낸다. 대기 중 기한이 지나거나 같은 버튼임을 증명하지 못하면 실행하지 않는다. 무제한 연타를 보장하지 않는다.
2. [공통 호스트](../../packages/cli/native/app.h)는 렌더 큐에서 `spinon_runtime_gpu_host_touch_controls(host, revision)`에 1부터 증가하는 컨트롤 순번을 전달한다. 결과는 기존 controls와 같은 UTF-8 JSON 배열이며 호출자가 controls_free로 한 번 반납한다. 실패 시 null이다. 순번이 달라진 일반 터치만 `spinon_runtime_gpu_host_same_button(host, from, to, x, y)`로 검사한다. 예를 들어 순번 5에서 시작한 터치를 6에서 놓았으면 두 장면에서 시작 좌표가 가리키는 대상을 비교한다. 물리 픽셀을 쓰고 살아 있는 호스트의 렌더 큐에서만 호출한다. 반환값이 1일 때만 계속한다. 접근성 동작, 링크, 기기 요청, 개발 도구 선택에는 이 예외를 적용하지 않는다.
3. [최근 제출 기록](../../crates/spinon-ffi/src/runtime_gpu/tap_history.rs)은 작은 문서에서 [최근 연속 제출을 최대 16개](evidence/e07-moving-content-2026-12-29/README.md)까지 공유한다. 새 결과부터 문서의 노드 수와 장면의 상자 수를 각각 누적한다. 둘 중 하나라도 1,024를 초과하기 직전까지 유지한다. 이 한도는 바이트 수를 제한하지 않는다. 256노드나 256상자 초과, 이미지 장면, 순번 단절, 번호 없는 controls 조회에서는 이전 기록을 비운다. 밀려난 결과와 호스트 종료 시 참조를 해제한다. 각 결과에서 문서 세대·스크롤 번호·창 크기·배율, 실제 hit test가 가리킨 버튼, 그 노드와 본문, 렌더 상자가 같아야 한다. 문서와 환경이 그대로이고 스타일 번호만 다르면 [전환](0081-c04-12-root-html-default-runtime.md#값이-바뀌는-동안의-전환)이나 선택자 상태만 바뀐 것이므로, 누른 점이 같은 버튼을 가리키면 렌더 상자와 변환이 달라도 받는다. 이 조건은 2027-01-02에 더했으며 그 전의 기기 기록은 [당시 코드의 지문](../../packages/cli/scripts/burst/recorded-host.mjs)으로 대조한다. 변환·가림·교체·비활성·뒤로 가기와 특수 동작 버튼은 거절한다. 중간 결과에서만 바뀌었어도 거절한다. 같은 노드의 JS 처리기 자체를 이전 버전으로 고정하지 않는다.
4. [세션](../../crates/spinon-runtime/src/session.rs)의 `try_dispatch_presented`가 JS 호출 전 거절을 Err로 구분한다. 기존 dispatch_presented의 오류 번호는 유지한다. 렌더 큐가 탭을 보낸 뒤 V8에서 검사할 때 문서가 앞서면 [FFI](../../crates/spinon-ffi/include/spinon_ffi.h)의 `spinon_runtime_gpu_host_tap`은 이 거절만 `-13`으로 알린다. 최신 문서를 다시 제출하고, 위 결과들과 새로 그린 장면에서 계속 같은 버튼으로 확인한 일반 터치만 한 번 더 대상 검사를 받는다. 두 번째 거절에서는 화면만 갱신한다. JS 실행 후 예외, 큐 실패, 시간 초과와 그리기 실패에는 탭을 다시 보내지 않는다.

## 기록을 잃거나 누른 위치에서 벗어난 버튼

2026-12-30 · `0.1.0-draft` · [모바일 관찰](evidence/e05-tap-window-2026-12-30/README.md) · [재검사 순서와 사유](0006-js-task-scheduler.md#렌더-큐에서-거절한-단일-탭)

누르는 동안 제출이 바뀌면 이전 장면까지 비교할 수 있고 같은 위치에 동일한 일반 버튼이 있어야 한다. 문서 전체가 257노드라서 기록이 사라진 경우와 버튼이 132 CSS 픽셀 아래로 이동해 손가락 아래에 없는 경우에는 손을 뗄 때 호출하지 않았다. 이후 현재 위치에서 새로 누르면 한 번 호출했다.

## 터치 도중 한 번 교체한 버튼

[시험 앱](../../packages/cli/scripts/burst/replace/App.jsx)은 첫 버튼을 한 번 호출하고 타이머가 같은 위치에 새 키의 버튼을 만든다. [개발용 추적](../../packages/cli/native/tap_frames.h)은 재검사를 통과하지 못한 첫 여덟 건의 제출 수, 시작·현재 제어 순번과 [최초 거절 사유](0006-js-task-scheduler.md#렌더-큐에서-거절한-단일-탭)를 보관한다. [기존 세 칸 기록](evidence/s08-replaced-frame-2026-12-29/README.md)에는 사유가 없다. [네 칸 기록](evidence/e05-tap-reasons-2026-12-29/README.md)은 다른 노드와 같은 버튼의 폭·이름 변경을 구분한다. [비교기](../../packages/cli/scripts/burst/replace/verify.mjs)는 교체 전후 실제 노드 ID, 접근성 이름, 제출 순서와 JS 호출 수를 함께 비교한다. 제어 순번은 제출 없이도 증가할 수 있다. 핸들러 제거 뒤 버튼 선택과 앱의 활성화 콜백 실행을 구분한다.

## iOS에서 취소된 접촉과 중복 종료

[시험용 뷰](../../packages/cli/scripts/burst/cancel/Touch.mm)는 Simulator에서 길게 누르기 인식기로 기존 뷰의 touchesCancelled를 유발한다. 취소는 시작 시점의 제어 순번을 사용할 수 없도록 접촉 표시와 대기를 지운다. 탭 종료를 처리할 때도 유효성을 검사하기 전에 해당 접촉 표시를 소비한다. 활성 접촉 없이 다시 도착한 종료는 입력 시도와 거부 건수에 포함하되 렌더 큐로 보내지 않는다.

[비교 기록](evidence/s08-ios-cancel-2026-12-29/README.md)에서 취소된 장면의 프레임 번호, 다음 탭의 선택과 호출을 확인했다. 취소는 UIKit이 보내고 중복 종료는 시험 앱에서 주입한다. 이 결과로 시스템이 같은 종료를 반복해 보낸다는 결론을 내리지 않는다. 실제 기기와 모든 운영체제의 종료 순서는 별도다.

## iOS에서 보류한 탭과 추가 종료

0.1.0-draft · 2026-12-31 · [계획](../../plan/s08-ios-pending-taps.md) · [Simulator 검증](evidence/s08-ios-pending-taps-2026-12-31/README.md)

한 손가락의 탭을 처리해 누르기 표시를 소비한 뒤 새 접촉 없이 도착한 추가 종료는 입력 시도와 거절 건수만 늘린다. 해당 종료가 앞서 완료된 탭의 좌표나 기한을 바꾸거나 대기열을 비우지 않는다. 예를 들어 A의 응답을 기다리며 B·C·D를 보류하고 각 종료를 한 번 더 전달하면 추가 요청 세 건은 거절하고 B·C·D를 한 번씩 순서대로 검토한다. 기존 기한과 같은 버튼인지 확인하는 절차는 유지한다.

새 접촉이 실제로 취소되거나 드래그로 바뀌면 여전히 보류한 입력을 버린다. 예를 들어 A 처리 중 B를 보류하고 C의 길게 누르기 인식기가 취소를 일으키면 B를 폐기한다. 스와이프가 먼저 대기를 비운 경우 후속 취소가 같은 탭을 다시 폐기로 세지 않는다. 중복 종료는 시험에서만 추가했다. 이 실험은 Android에서 이동 이력을 판정하는 코드나 실기기의 입력 빈도에 대한 근거가 아니다.

## Android에서 취소된 접촉과 중복 종료

Android의 표면 리스너는 취소가 들어오면 대기 중인 탭을 지우고 추적을 종료한다. 정상 종료에서도 추적을 해제한다. 이후 새 접촉 없이 도착한 종료는 탭 시도 전에 소비한다. 시험에서 기기에 DOWN과 CANCEL을 보내고 [시험 전용 표면](../../packages/cli/scripts/burst/cancel/CancelTestSurface.java)이 종료 두 건을 추가로 전달한 뒤 시도와 호출은 모두 0이었다. 정상 접촉이 끝날 때 첫 종료를 한 번 더 전달해도 탭 시도와 호출은 각각 한 번이었다.

[검증 기록](evidence/s08-android-cancel-2026-12-29/README.md)은 입력 계수, 제출 프레임과 앱의 JS 호출 수를 별도로 기록한다. 개발 도구는 최신 트리를 관찰할 때마다 세션 revision을 하나씩 늘린다. GPU가 다음 프레임까지 제출한 뒤 읽으면 앞선 제출은 세션 로그에 없을 수 있다. 이 경우에도 실제 선택을 판정할 때는 GPU 제출과 당시 노드·제어 순번을 대조한다. 중복 종료는 시험에서만 보낸다. 실제 OS가 중복 종료를 보낸 빈도, 다른 손가락과 대기 중인 탭이 겹친 경우는 이 입력으로 알 수 없다.

## Android에서 중간에 이동 한계를 넘은 접촉

0.1.0-draft · 2026-12-31 · [계획](../../plan/s08-android-batched-motion.md) · [AVD 기록](evidence/s08-android-batched-motion-2026-12-31/README.md)

한 손가락의 `ACTION_MOVE`는 [Android가 모은 이전 좌표](https://developer.android.com/reference/android/view/MotionEvent#batching)도 확인한다. 시작점에서 현재 좌표 또는 이전 좌표까지의 거리가 기기의 `getScaledTouchSlop()`을 한 번이라도 넘으면 대기 탭을 비우고 남은 접촉에서 탭을 만들지 않는다. 이때 손가락이 이미 시작점으로 돌아와 이동량이 0이어도 취소는 유지한다. 이동과 속도는 원래 이벤트로 처리하며 이전 좌표마다 별도 스크롤을 합성하지 않는다. 새 `ACTION_DOWN`부터 독립적으로 판정한다.

예를 들어 한계가 21px일 때 가로 21px 이동 후 복귀하면 다른 조건을 만족하는 탭을 한 번 호출한다. 22px까지 갔다가 복귀하거나 가로와 세로로 각각 15.75px 이동한 경우는 탭 시도와 호출이 모두 0이다. 취소한 접촉 뒤 중복 종료가 들어와도 호출을 추가하지 않는다. 이 규칙은 Android 단일 문서 앱에서 시험했다. 다른 플랫폼의 이동 한계나 실제 입력의 묶음 빈도는 이 값으로 정하지 않는다.

## 웹 입력과 표시 기록

0.1.0-draft · [비교 계획](../../plan/s08-web-presentation.md) · [시나리오](../0009-conformance-scenarios.md#웹-입력과-브라우저-표시) · [관찰 자료](evidence/s08-web-presentation-2026-12-30/README.md)

[수집기](../../packages/cli/scripts/guard/presentation/capture.mjs)는 시험 문서에서만 입력 요청 전과 최종 결과에 관찰 번호를 붙인다. 이 번호는 앱의 버전이나 CLI의 장면 번호와 독립적이다. 관찰 중에만 원래 버튼의 참조를 유지한다. 시험 앱은 로컬 파일에서 읽고 브라우저의 임시 프로필과 페이지를 실행 종료 시 정리한다. 개발 도구가 보고한 자료 손실은 수집 실패다.

[프레임 비교기](../../packages/cli/scripts/guard/presentation/frames.mjs)는 한 문서와 렌더러의 기록을 사용한다. 장면 표시가 포함된 AnimationFrame 구간에서 ID와 흐름의 양 끝을 읽는다. 같은 ID의 AnimationFrame::Presentation에서 출처와 표시 순번을 읽고, 같은 순번의 DrawFrame이 해당 구간 종료와 표시 시점 사이에 한 번 있는지 검사한다. 0인 표시 번호, 입력 전 추가 그리기, 출처 차이, 필수 기록의 중복이나 누락은 오류다.

[이벤트 분석기](../../packages/cli/scripts/guard/presentation/analyze.mjs)는 요청과 처리기 진입 사이에 다른 그리기나 표시가 있으면 intervening으로 분리한다. 그 외에는 렌더 시작 순번과 표시 순번이 같으면 exact, 다르면 different로 남긴다. 이 판정은 관찰 구간에 한정한다. Chrome 내부의 입력 선택 프레임, 기기의 실제 픽셀 표시, 광학 지연은 판정하지 않는다.

EventDispatch 구간에는 앱 보호 처리기보다 앞서 등록한 관찰자가 남긴 표시가 있어야 한다. EventTiming이 있는 사건은 해당 문서의 노드 번호도 확인한다. 같은 시각과 종류의 두 손가락은 시간 기록의 수와 대상을 대조하고 포인터 번호는 전달 구간에서 확인한다. 이동에는 시간 기록이 없어 캡처 관찰로 한정한다. 클릭은 별도로 종료 시각과 해당 렌더 구간의 표시 시각을 비교한다. 카운터 값이 바뀌면 그 구간에서 DOM 변경도 관찰해야 한다. 표시 기록만으로 클릭이 처리됐다고 세지 않는다.
