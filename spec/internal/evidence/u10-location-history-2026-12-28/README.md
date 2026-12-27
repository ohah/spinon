# U10 · 목록과 상세 사이의 방문 기록

[계획](../../../../plan/u10-location-history.md) · [계약](../../../api/router.md) · [실행 소스](../../../../packages/router/examples/App.jsx) · [검사 19건](tests.txt)

2026-12-28 KST, Chrome 159, Android API 37 ARM64 에뮬레이터와 iPhone 17 Pro iOS 26.2 시뮬레이터의 개발 세션을 사용했다. 새 React 예제의 App.jsx를 실행 소스로 바꾸고 번들러마다 세 세션을 실행한다. 모바일에서는 adb와 idb로 가운데를 탭했다. [CLI의 화면 확인](../../../api/cli.md)을 거쳐 다음 입력으로 진행했다.

| 번들러 | Chrome 방문 기록 | 상세 URL 진입 | 웹 세션 | Android 세션 | iOS 세션 |
| --- | --- | --- | --- | --- | --- |
| Vite 8.3.1 | [URL·키](vite/browser.jsonl) | [새로고침](vite/direct.jsonl) | [DOM](vite/web.json) | [앱](vite/android.json) | [앱](vite/ios.json) |
| Rspack 2.2.7 | [URL·키](rspack/browser.jsonl) | [새로고침](rspack/direct.jsonl) | [DOM](rspack/web.json) | [앱](rspack/android.json) | [앱](rspack/ios.json) |

1. 한 버튼으로 10 → 42 → 43 → 11 → 42 → 43 → 11을 확인했다. 42는 새 상세 항목, 43은 현재 항목의 교체다. 11은 이전 목록의 키와 q 값 1·2 및 해시가 일치할 때만 보이고 불일치하면 99를 보인다. 모바일은 7개 문서 revision과 화면 결과를 확인했다.
2. Chrome에서 앞으로 → 뒤로 → 새로고침을 실행했다. 43으로 전진한 뒤 같은 목록 키로 돌아왔다. 새로고침하면 해당 키는 남고 앱 변수가 초기화되어 10을 표시했다. 별도로 상세 URL을 직접 열고 새로고침해 42와 같은 키를 확인했다. 미등록 정적 파일 GET은 404였다.
3. `node verify.mjs`로 결과를 다시 확인한다. 구독 오류, 기록 쓰기 실패, 중첩 이동과 소유권은 [단위 검사](../../../../packages/router/test/history.test.mjs)에서 별도로 검사했다. TypeScript 5.9.3에서 DOM 없는 선언과 브라우저 창 전달을 확인했다.

화면의 숫자는 앱이 위치를 구분하는 수단이다. 목록·상세 전체 UI, OS 뒤로 가기, 모바일 딥링크, 보조 기술의 화면 제목과 스크롤 복원은 범위 밖이다.
