# J12 · 합성 키보드·마우스·포인터 이벤트 대조

2026-12-29 · [계획과 판정 기준](../../../../plan/j12-input-events.md) · [0152 계약](../../0152-input-events.md) · [공통 입력](../../../../packages/cli/scripts/dom/inputs.js) · [모바일 구현](../../../../native/v8/src/spinon_input_events.inc)

macOS ARM64에서 Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. 브라우저는 HeadlessChrome 159, 모바일은 Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator다. 고정 V8의 두 모바일 세션에서도 이전 취소·오류·콜백 교체·실패 뒤 복구 입력을 실행했다.

## 결과

[Vite의 Chrome 원본](vite/chrome.json)과 [Rspack의 Chrome 원본](rspack/chrome.json)이 같다. 각 번들러에서 앱을 싣지 않은 루프백 페이지를 열어 37개 행을 수집했다. 생성자 네 개의 상속·사전 읽기 순서와 오류, 키 위치와 한글 조합 표시, 좌표·버튼 변환, 펜 압력과 기울기, 예측·묶음 배열의 복사, 대상 전파와 취소, 다음 타이머에서 재전송한 결과를 비교했다. 두 각도는 라디안 소수점 아홉 자리로 맞췄다. 실행 화면의 버튼으로 두 차례 시작했다. 매회 모든 행이 일치해야 성공 문구를 표시한다.

| 빌드 | 첫 실행 | 두 번째 실행 | 화면 |
| --- | --- | --- | --- |
| [vite web](vite/web-build.json) | [결과](vite/web-run1.json) | [결과](vite/web-run2.json) | [캡처](vite/web-run2.png) |
| [vite android](vite/android-build.json) | [결과](vite/android-run1.json) | [결과](vite/android-run2.json) | [캡처](vite/android-run2.png) |
| [vite ios](vite/ios-build.json) | [결과](vite/ios-run1.json) | [결과](vite/ios-run2.json) | [캡처](vite/ios-run2.png) |
| [rspack web](rspack/web-build.json) | [결과](rspack/web-run1.json) | [결과](rspack/web-run2.json) | [캡처](rspack/web-run2.png) |
| [rspack android](rspack/android-build.json) | [결과](rspack/android-run1.json) | [결과](rspack/android-run2.json) | [캡처](rspack/android-run2.png) |
| [rspack ios](rspack/ios-build.json) | [결과](rspack/ios-run1.json) | [결과](rspack/ios-run2.json) | [캡처](rspack/ios-run2.png) |

## 실패 경계와 재현

빈 탭에서 Chrome이 getCoalescedEvents를 제공하지 않았다. 최초 35행을 대조한 뒤 기준 페이지를 127.0.0.1의 빈 표준 문서로 바꾸고 보안 컨텍스트 여부를 검사했다. 묶음과 초기화 속성 덮어쓰기를 추가해 처음부터 다시 수집했다. [단일 대상 회귀 검사](../../../../spikes/js-compat/input-events.test.mjs)는 위조 프로토타입, 잘못된 수신자, 순회 종료, 변환 예외와 리스너 해제도 검사한다.

실제 앱에서 OS가 전달한 입력은 검사 시작 버튼의 클릭이다. 펜이나 하드웨어 키보드에서 동작을 수집하거나 실제 한글 조합을 시작한 결과가 아니다. OS 입력과 편집의 별도 실험은 [E03](../e03-editing-2026-12-29/README.md)에 있다.

[수집기](../../../../packages/cli/scripts/check-dom.mjs)는 전용 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser를 쓴다. 빌드 직후 실제 산출물 해시를 대조한다. [재검사](../../../../packages/cli/scripts/verify-dom.mjs)는 원본·조립 입력의 해시, 브라우저 비교 행, 기기 보고와 화면 18개의 PNG 헤더를 읽는다.

```sh
node packages/cli/scripts/check-dom.mjs "$out/vite" "$avd" "$sim" "$IDB_SOCKET" vite inputs
node packages/cli/scripts/check-dom.mjs "$out/rspack" "$avd" "$sim" "$IDB_SOCKET" rspack inputs
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-input-events-2026-12-29 inputs
node --test spikes/js-compat/input-events.test.mjs
```
