# J10 · 자식 텍스트 교체와 입력 한도

2026-12-28 · 0.1.0-draft · [계약](../../0139-text-content.md) · [검사 함수](../../../../packages/cli/scripts/dom/text.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

첫 Chrome 수집은 짝 없는 surrogate를 결과 문자열로 전달하다 시간이 초과됐다. 그 행은 문자열 동등성과 UTF-16 정수 배열로 기록했다. [초기 Android](before-text/android-run1.json)에서 과대 createTextNode 오류가 기대한 QuotaExceededError와 달랐다. 긴 이름 반복을 먼저 검사한 [수정 전 Android](before/android-run1.json)는 257번째 요청에서 QuotaExceededError로 바뀌었다. C++의 문자열 검사에서 실패하면 Rust의 생성 ID 소비까지 도달하지 않아 예약이 남았다. 구현 후에는 길이를 먼저 검사한다. 모바일에서는 257회 초과 입력, 255개 자식 교체 거부와 이전 양끝 객체, 비우기, 254개 자식을 최대 길이 Text로 바꾸는 경계를 공통 23행과 별도로 확인했다. 커밋 거부와 묶음 구성은 [Bun 모의 호스트](../../../../examples/bootstrap/app.test.ts)에서도 검사했다.

Node 24.20.0·React 19.2.8 프로덕션 앱을 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [Vite 8.3.1 기준](vite/chrome.json)과 [Rspack 2.2.7 기준](rspack/chrome.json)은 각 실행 전 새 Chrome 페이지에서 수집했다. 두 입력의 23행이 같았으며, 앱 6개에서 각각 두 번 버튼을 눌러 행 순서와 값이 모두 일치했다. 초기 화면을 포함한 접근성 트리와 화면 18개를 보관한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" text
done
node packages/cli/scripts/verify-dom.mjs "$OUT" text
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-text-content-2026-12-28 text
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 번들·지도·HTML 해시를 대조했다. 저장본 검사에서는 원본 함수와 앱 입력의 해시, 기준값, 파일 목록과 해시 형식, 화면 파일 헤더와 접근성 기록을 확인한다. 저장본만으로 번들 재생성, 픽셀 일치와 실기기 동작을 판정하지 않는다.
