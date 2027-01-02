# C24.2 · 전환 이벤트

[C24.1](c24-1-root-html-transitions.md)의 전환이 시작하고 끝나는 때를 앱이 알 수 없었다. 닫히는 애니메이션이 끝난 뒤 요소를 지우는 앱은 `transitionend`를 기다리다 멈춘다. 기준은 Chrome 159와 [CSS Transitions의 이벤트](https://drafts.csswg.org/css-transitions-2/#transition-events)다.

- `transitionrun`, `transitionstart`, `transitionend`, `transitioncancel`을 요소에서 문서까지 보낸다. `propertyName`은 물리적인 개별 속성의 이름이고 `pseudoElement`는 `::before`와 `::after`다.
- `elapsedTime`은 초 단위이며 지연을 빼고 센다. 음수 지연은 그만큼 지난 시각에서 시작한다.
- 문서에서 지운 요소에도 `transitioncancel`을 보낸다. 분리된 나무 밖으로는 올라가지 않는다.
- `TransitionEvent.animation`과 `pseudoTarget`, `webkitTransitionEnd`로의 대체 호출, `getAnimations()`는 이 범위에 넣지 않는다.

## 비교 방법

[사례 41가지](../tests/fixtures/css/c24/root-html-transition-events.json)를 [Chrome에서 먼저 받았다](../tests/fixtures/css/references/root-html-transition-events.json). C24.1과 달리 전환을 멈추지 않고 실제 시간으로 흘려보낸다. 멈춘 전환은 이벤트의 예정 시각이 없어 순서가 달라진다.

- `transitionend`는 사례 전체에서 순서까지 같아야 한다. 끝난 시각, 문서의 순서(요소, `::before`, `::after`, 자손), 속성 이름 순서다.
- 한 프레임에 함께 시작하거나 취소한 전환끼리의 순서는 Chrome에서 내부 해시를 따른다. 형제와 부모가 사례마다 다른 순서로 나왔다. 전환 하나가 받는 순서만 비교하고, 여기서는 명세의 합성 순서로 보낸다.
- `elapsedTime`은 0.0001초까지 같아야 한다. 실제 시각에 따라 달라지는 취소만 0.06초를 허용한다.
- 생성자와 프로퍼티는 [식 목록](../tests/fixtures/css/c24/transition-event-shapes.json)을 양쪽에서 실행한다.

## 보내는 때

- 화면에 내보낸 계산의 이벤트만 보낸다. 계산하는 동안 문서가 다시 바뀌어 버린 결과는 이벤트도 버리고 다음 계산에서 다시 정한다.
- 그 장면을 제출한 뒤의 첫 프레임에서 `requestAnimationFrame` 콜백보다 먼저 보낸다.
- 전환의 가운데 프레임에서는 지금처럼 JS를 부르지 않는다.
