# 0152 · JS로 보내는 키보드와 포인터 이벤트

2026-12-29 · 0.1.0-draft · J12 일부 · [계획](../../plan/j12-input-events.md) · [실행 기록](evidence/j12-input-events-2026-12-29/README.md) · [전파 규칙](0143-dom-events.md) · [모바일 구현](../../native/v8/src/spinon_input_events.inc)

앱 코드가 이벤트를 만들고 dispatchEvent로 동기 전달할 때 사용한다. 웹은 브라우저의 구현을 사용한다. 모바일은 작업 기능을 설치한 V8 문서 세션에서만 아래 생성자를 제공한다. 초기화 객체를 읽을 때의 값을 복사한다. 직접 보낸 이벤트의 isTrusted는 항상 false이고 [렌더러의 버튼 활성화](0144-button-click.md)를 요청할 수 없다.

```js
const target = document.createElement('button')
target.addEventListener('keydown', e => {
  if (e.key === 'Enter' && !e.isComposing) e.preventDefault()
})
const event = new KeyboardEvent('keydown', {
  key: 'Enter', code: 'Enter', cancelable: true
})
console.log(target.dispatchEvent(event), event.defaultPrevented)
const pen = new PointerEvent('pointermove', {
  pointerType: 'pen', pointerId: 7, clientX: 1.25, pressure: 0.5
})
console.log(pen.clientX, pen.getPredictedEvents().length)
```

첫 출력은 false와 true다. 다음은 1.25와 0이다. 전파가 끝나면 currentTarget과 경로를 지우며, 키와 포인터 값·대상·취소 상태는 유지한다. AbortSignal로 등록을 해제한 뒤 재전송해도 취소 상태는 남는다.

한 줄 입력의 [InputEvent와 OS 편집 경로](0109-document-controls.md#편집-이벤트-전달)는 조합 여부와 전파를 구분한다. 이 문서에서 다루는 KeyboardEvent나 PointerEvent를 편집에서 생성하지 않는다.

## 생성과 조회

- 공통 입력은 이벤트 이름과 선택적 초기화 객체다. UIEvent는 Event를 상속한다. detail은 부호 있는 32비트 정수, view는 기본 null이고 현재 전역도 허용한다. sourceCapabilities는 null만 다룬다.
- KeyboardEvent는 UIEvent를 상속한다. key·code는 문자열, location·keyCode·charCode는 부호 없는 32비트 정수다. which는 keyCode로 읽는다. 위치 상수 STANDARD·LEFT·RIGHT·NUMPAD의 접두사는 DOM_KEY_LOCATION_이고 값은 0부터 3이다. isComposing과 repeat는 입력 그대로의 불리언 값이다. 코드로부터 키나 한글 조합 상태를 추정하지 않는다.
- KeyboardEvent와 MouseEvent는 altKey·ctrlKey·metaKey·shiftKey와 getModifierState를 제공한다. 조회 이름은 Alt, Control, Meta, Shift, AltGraph, CapsLock, Fn, NumLock, ScrollLock, Symbol이다. 대소문자를 구별하고 목록 밖은 false다. 운영체제에 따라 달라지는 Accel 별칭은 제공하지 않는다.
- MouseEvent는 UIEvent를 상속한다. relatedTarget은 null 또는 이벤트 대상이다. button은 부호 있는 16비트 입력이고 이동·진입·이탈이나 입력 -1에서는 0으로 읽는다. buttons는 부호 없는 16비트다. which는 입력 버튼에 1을 더한 부호 없는 32비트 값이다. movementX·Y는 부호 있는 32비트다. 화면·클라이언트 좌표의 소수점 아래를 내리고 offset 좌표는 가장 가까운 정수로 반올림한다.
- PointerEvent는 MouseEvent를 상속한다. button은 입력을 유지한다. click·auxclick·contextmenu를 제외한 포인터 좌표는 소수점을 유지한다. pointerId·persistentDeviceId·pointerType·isPrimary와 width·height, 단정도 pressure·tangentialPressure, twist를 읽는다. 너비·높이 기본값은 1이다. tiltX·tiltY는 도, altitudeAngle·azimuthAngle은 라디안이다. 한 표현만 주면 다른 표현을 계산한다. 둘 다 주면 둘을 유지한다. 두 표현이 모두 없으면 기울기 0, 고도각 π/2, 방위각 0이다.
- coalescedEvents·predictedEvents의 원소는 같은 세션에서 생성한 PointerEvent여야 한다. getCoalescedEvents와 getPredictedEvents는 매번 새 배열로 원래 원소 참조를 반환한다. 장치 측정이나 이동 예측을 실행하지 않는다. Chrome은 보안 컨텍스트에서만 getCoalescedEvents를 제공했다. 모바일은 문서 세션에 설치하며 웹 origin의 보안 판정에는 쓰지 않는다.

## 오류와 한계

이름 누락, 유효하지 않은 사전·수신자·참조 대상, 잘못된 이벤트 목록과 유한수가 필요한 필드의 NaN·Infinity는 TypeError다. 초기화 프로퍼티를 읽던 중 발생한 예외는 호출자에게 전파한다. 전달 중 같은 객체의 재전송은 InvalidStateError다.

확인한 좌표는 스크롤·변환이 없는 경우다. 모바일은 page·offset 계산에 실제 배치 좌표나 확대 배율을 반영하지 않는다. Shadow DOM, relatedTarget에 따른 경로 조정, 장치의 키·펜·터치 콜백, OS 포인터 캡처와 IME 조합, 기본 키 동작과 접근성 활성화는 이 내부 계약에서 제공하지 않는다.
