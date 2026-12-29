# J10 · 접근성 문자열 속성 44개와 버튼 이름

2026-12-29 · [비교 기준](../../../../plan/j10-aria-reflection.md) · [내부 계약](../../0159-dom-aria.md) · [DOM 입력](../../../../packages/cli/scripts/dom/aria.js) · [버튼을 바꾸는 앱](../../../../packages/cli/scripts/dom/aria.jsx)

macOS의 Chrome 159 표준 모드에서 얻은 [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)을 대조했다. 문자열 속성별 44행과 복제, 수신자, 예외, 변환 및 다음 작업 9행을 각 앱에서 두 번 모두 대조했다. 앱에서 항목 수와 모든 행의 순서·값이 같아야 일치 문구를 표시한다. 변경 전에는 호스트가 aria-label에 기존을 보관해도 ariaLabel을 읽으면 undefined가 됐다. 호스트에서 변경을 거부한 뒤에도 임의의 값을 남기지 않는지 [예제 시험](../../../../examples/bootstrap/editing.test.ts)에서 확인한다.

| 번들러 | 웹에서 한 번 누른 뒤 | Android 17 AVD | iOS 26.2 Simulator |
| --- | --- | --- | --- |
| Vite | [버튼 이름과 본문](vite/web-run1.png.txt) | [이름](vite/android-run1.json) · [화면](vite/android-run1.png) | [이름](vite/ios-run1.json) · [화면](vite/ios-run1.png) |
| Rspack | [버튼 이름과 본문](rspack/web-run1.png.txt) | [이름](rspack/android-run1.json) · [화면](rspack/android-run1.png) | [이름](rspack/ios-run1.json) · [화면](rspack/ios-run1.png) |

초기, 첫 탭, 둘째 탭에서 버튼 이름은 확인 시작 → 다시 검사 → 확인 시작이었다. 두 탭에서 렌더러가 소유한 버튼의 ariaLabel을 읽은 후 분리한 요소에서도 DOM 변경을 대조했다. [검사기](../../../../packages/cli/scripts/verify-dom.mjs)는 총 18단계의 앱 기록과 웹의 버튼 이름·본문, 입력 해시와 두 Chrome 기준을 읽는다. 별도 사본에서 Android 이름, 웹 버튼 이름, 웹 본문, iOS 행 수, Chrome 접근자 이름, 빌드 원본 해시를 하나씩 바꾼 6건이 각각 거부됐다. 실기기·발화·모든 OS 역할은 확인하지 않았다.

## 호스트 실행 중 관찰한 한계

Bun 1.4.2에서 41건 통과를 출력한 뒤 [검색 캐시 정리 중 예외](bun-termination.log)가 한 번 있었다. [동시 상한 두 개의 별도 반복](bun-runs.json)에서 기존 방식 100회는 정상 종료했고 파일별 격리 100회 중 [53번 실행](bun-paused.log)은 마지막 개별 통과 뒤에도 33초 이상 끝나지 않아 작업자가 종료했다. 행에는 회차·추가 인수와 종료값·개별 통과 수·410개 검사 완료 표시·cache.get 오류 표시를 저장했다.

[문서 시험 실행 환경 변경](../d06-bootstrap-v8-2026-12-29/README.md) 후의 [Node 24.20.0 실행](node-run.log)은 [같은 동시 상한에서 100회](node-runs.json) 모두 원래 41개 시험 이름, 통과 41과 실패 0, 종료값 0을 확인했다. 두 환경에서 같은 원인으로 발생했다는 판정이나 Bun 내부 문제의 수정 근거로 쓰지 않는다. 모바일 앱은 별도로 실행했다.
