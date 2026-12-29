# J12 · 사용자 정의 이벤트와 취소 상태

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/j12-custom-event.md) · [계약](../../0143-dom-events.md) · [비교 입력](../../../../packages/cli/scripts/dom/custom.js)

## 확인한 동작

- [Chrome 159 표준 모드](vite/chrome.json)에서 이름을 문자열로 바꾸고 나서 bubbles, cancelable, composed, detail을 읽었다. 잘못된 사전을 함께 넘겨도 이름 변환에서 발생한 예외를 우선 전달했다. 모바일의 공통 Event 생성자에서도 변환 순서를 맞췄다.
- 부모와 자식이 동일한 detail 객체를 받았고 다음 작업에서도 객체의 변경 내용이 유지됐다. 객체를 전달하는 CustomEvent와 숫자 detail을 받는 UIEvent를 구분했다. 전송 도중과 종료 후의 재초기화, 수신자 오류, 수동 리스너와 취소할 수 없는 이벤트, 같은 단계에서 등록한 리스너의 실행 순서를 대조했다.
- [Node 기반 검사](../../../../packages/cli/test/custom-event.test.mjs)는 변경 전 세 건이 실패했고, 생성자 인수 처리 순서를 추가로 검사했을 때 한 건이 더 실패했다. 변경 뒤 네 건이 통과했다. 이 환경은 버튼과 예약을 시험용으로 대체한다. OS 신뢰 입력을 증명하지 않는다.

## 수집과 재검사

첫 25행은 두 조건의 이름을 세 번씩 사용해 서로 다른 이름이 21개였다. 이름 개수 검사에서 거부했다. 이름 변환 순서를 더한 중간 26행도 22개여서 거부했다. 빌드 전 같은 문제를 검출하도록 보강했다. 조건과 대상에 따라 이름을 구분한 뒤 26행의 나머지 값이 모두 이전과 같음을 확인했다. 두 중간 기록은 보관본에 섞지 않았다.

macOS ARM64, Node 24.20.0, Bun 1.4.2와 React 19.2.8에서 Vite 8.3.1, Rspack 2.2.7로 각각 새 앱을 만들었다. [웹](vite/web-run2.json), [Android 17 API 37.1 ARM64 AVD](rspack/android-run2.json), [iOS 26.2 iPhone 17 Pro Simulator](vite/ios-run2.json)에서 26행을 두 번씩 확인했다. 최초 화면과 두 번 입력한 화면 총 18장 및 각 단계의 트리를 보관했다.

```sh
node --test packages/cli/test/custom-event.test.mjs
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-custom-event-2026-12-29 custom
```

브라우저의 기본 동작, 다른 스레드나 문서에 대한 전달, 실기기에서의 결과는 확인하지 않았다.
