# J17 · 앱 소스와 실행 위치

[사전 기준](../../../../plan/j17-host-boundary.md) · [도구 명세](../../../api/host-diagnostics.md) · [테스트](../../../../packages/cli/test/boundary.test.mjs)

2026-12-28 KST에 [S12](../s12-preview-2026-12-28/README.md)와 같은 기기에서 Vite 8.3.1로 개발 세션을 열었다. 변경 전 [Chrome](before-web.json)·[Android](before-android.json)·[iOS](before-ios.json)의 마지막 두 이벤트와 변경 후 [Chrome](web.json)·[Android](android.json)·[iOS](ios.json)의 logs 결과를 `node verify.mjs`로 검사한다. 개별 입력은 App.jsx를 교체해 사용한다.

| 세대 | 소스 | Chrome 159 | API 37 ARM64 에뮬레이터와 iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| 1 | [전역 window](globals.jsx.txt) | 42 | 경고 및 예외 2행 17열 |
| 1 유지 | [Node 파일 모듈](fs-fail.jsx.txt) | 1행 28열에서 빌드 거부 | 동일 |
| 2 | [전역 Buffer](process-fail.jsx.txt) | 경고 및 예외 2행 17열 | 동일 |
| 3 | [같은 이름의 지역 변수](ok-globals.jsx.txt) | 경고 없이 40 → 42 | 동일 |
| 4 | [존재 검사](feature.jsx.txt) | 15 | 0 |
| 5 | [Canvas 2D](canvas.jsx.txt) | 9 | 경고 2행 15열, 예외 2행 48열 |
| 6 | [서비스 워커](service.jsx.txt) | 3 | 경고 및 예외 2행 17열 |
| 7 | CLI가 생성하는 예제 | 0 → 1 | 동일 |

4세대는 Worker 1, SharedWorker 2, OffscreenCanvas 4, window 8, Node 전역 세 가지 중 하나 이상 16의 합이다. 값의 존재만 확인했다. 3·7세대는 브라우저 클릭, adb와 idb 좌표 탭을 썼다. [12건의 검사](tests.txt)에는 마지막 세대의 CLI·MCP 결과 대조가 있다. 개발 중 Vite가 throw된 오류의 code를 바꾸는 현상을 확인하고 원본과 플러그인 예외를 분리했다. 실제 실기기와 일반 웹 라이브러리 전체는 검사하지 않았다.
