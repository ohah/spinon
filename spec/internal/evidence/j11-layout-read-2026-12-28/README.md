# 제출 장면의 사각형과 계산 스타일

2026-12-28 · 0.1.0-draft · [계약](../../0142-layout-read.md) · [검사 함수](../../../../packages/cli/scripts/dom/layout.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

[첫 Android 실패](before/android-run1.json)는 getComputedStyle이 없었다. [두 번째 실패](empty/android-run1.json)는 그릴 면적이 없는 요소의 위치가 누락됐다. [배율이 달랐던 실패](density/android-run1.json)는 2px 테두리를 포함한 112px와 111.80952453613281px의 차이를 보여준다. 같은 Chrome을 배율별로 새로 실행하니 [Android 배율의 기준](vite/chrome-2.625.json)은 111.8095245361328px였다. 빈 상자는 (24, 66), display:none과 분리된 요소는 (0, 0)이다.

Node 24.20.0·React 19.2.8 프로덕션 앱을 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [Vite 8.3.1 기준](vite/chrome.json)과 [Rspack 2.2.7 기준](rspack/chrome.json)은 각 실행 전 새 Chrome 페이지에서 수집했다. 두 입력의 17행이 같았으며, 앱 6개에서 각각 두 번 버튼을 눌러 행 순서와 값이 모두 일치했다. 초기 화면을 포함한 접근성 트리와 화면 18개를 보관한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" layout
done
node packages/cli/scripts/verify-dom.mjs "$OUT" layout
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j11-layout-read-2026-12-28 layout
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 번들·지도·HTML 해시를 대조했다. 저장본 검사에서는 원본 함수와 앱 입력의 해시, 기준값, 파일 목록과 해시 형식, 화면 파일 헤더와 접근성 기록을 확인한다. 저장본만으로 번들 재생성, 픽셀 일치와 실기기 동작을 판정하지 않는다.

추가로 [CSS](../../../../packages/cli/scripts/dom/layout.css)와 [렌더 상태](../../../../packages/cli/scripts/dom/layout.jsx)를 고정했다. 웹·Android·iOS의 배율을 각각 1·2.625·3으로 대조한다. 각 앱 입력에는 같은 배율의 Chrome 기준만 넣는다. 수치 절대 오차 0.00001 CSS px 이내와 문자열 일치를 검사한다. 두 번들러의 배율별 기준값은 완전히 같다. 긴 목록·강제 동기 레이아웃·실기기는 확인하지 않았다.
