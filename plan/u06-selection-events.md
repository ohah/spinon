# U06 · 한 줄 입력의 선택 이벤트

2026-12-30 · 0.1.0-draft · J12, X06 · [같은 앱 입력](../packages/cli/scripts/selection-events/trace.js)

## 구현 전 기준

[HTML의 텍스트 입력 선택](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#textFieldSelection)과 [Selection API의 예약과 전송](https://www.w3.org/TR/selection-api/#selectionchange-event)을 기준으로 삼는다. Chrome 159에서 먼저 input에 범위를 설정하고 이벤트 종류, 전파, 선택과 방향을 비교했다. 범위 변경 뒤 두 이벤트의 상대 순서는 달라질 수 있다. 앱에서 값이 같은 선택을 재요청한 경우와 방향만 바꾼 경우를 구분한다.

- 여러 번 바꾸더라도 대기 중인 selectionchange는 대상마다 한 번만 보낸다. select는 실제로 달라진 선택 요청마다 보낸다. 리스너에서 새로 바꾼 범위는 다음 작업에서 다시 알려야 한다. 실행 시점의 범위를 읽는다. 동기 전송이나 같은 범위의 반복 통지는 실패다.
- 각각 Event이며 isTrusted와 bubbles는 참이고 cancelable과 composed는 거짓이다. 같은 입력을 대상으로 문서 캡처, 대상, 문서 버블 순서로 전달하고 전송 뒤 currentTarget을 지운다. 스크립트가 직접 만든 이벤트와 구분한다. 다른 입력의 변경, 해제된 리스너, 전파 중단과 타이머도 분리한다.
- 연결된 텍스트 입력에서 a💙bc의 이모지를 선택하고 같은 범위를 다시 적용한다. 한 작업의 두 요청, 시작과 끝 변경, 전체 선택, 끝 커서를 구분한다. 방향만 바뀌는 경우는 OS의 방향 보정과 분리해 분리된 입력에서 본다. 전체 선택 시 새 포커스 요청과 플랫폼별 키보드 표시는 별도의 관찰이다.
- 실제 편집기에서 커서를 왼쪽으로 이동하고 다음 글자를 넣는다. 앱은 이동 시 글자를 바꾸지 않고 selectionchange에서 위치를 읽어야 한다. 글자가 바뀌는 경우에는 input이 먼저 전달되어야 한다. 편집기에서 범위를 넓힐 때와 단순 커서 이동을 따로 검증한다. 만료된 장면, 값 불일치, 잘못된 위치, 비활성 필드와 같은 위치 응답은 새 알림을 만들지 않는다.
- 변경 전 d935e99e3의 React·Vite 앱과 변경 후 React·Vue·Svelte의 Vite·Rspack 앱을 비교한다. Chrome, Android 17 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 화면과 앱 상태, 입력 직후 반영한 문자열을 보관한다. 실행 파일과 앱의 원본·화면이 달라지거나 범위·횟수·관찰 순서가 달라진 사본은 거부한다. 실기기, 여러 줄 텍스트, 문서 전체의 Selection 객체는 이 결과로 판정하지 않는다.

## 적합성

SC-KEYBOARD-001의 기존 9개 경로와 2,201개 파일 및 12개 검사를 유지한 상태로 새 관찰을 한 경로와 한 검사로 연결한다. 나머지 13개 행과 기존 재현·엄격 모드의 종료 상태를 유지한다.
