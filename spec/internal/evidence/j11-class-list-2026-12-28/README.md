# J11 · class 속성의 원문과 토큰

2026-12-28 · 0.1.0-draft · [계약](../../0138-class-list.md) · [검사 함수](../../../../packages/cli/scripts/dom/tokens.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

[변경 전 Android](before/android-run1.json)는 classList가 없어 value 조회에서 TypeError가 발생했다. [구현 전 Chrome](before/chrome.json)과 동일한 입력으로 수정 뒤 속성 부재, 중복, ASCII 공백, 인수 오류와 재진입 시점의 값을 확인했다. 커밋 거부와 외부 변경 주입은 [별도 Bun 모의 검사](../../../../examples/bootstrap/app.test.ts)에서만 수행했다.

Node 24.20.0·React 19.2.8 프로덕션 앱을 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [Vite 8.3.1 기준](vite/chrome.json)과 [Rspack 2.2.7 기준](rspack/chrome.json)은 각 실행 전 새 Chrome 페이지에서 수집했다. 두 입력의 27행이 같았으며, 앱 6개에서 각각 두 번 버튼을 눌러 행 순서와 값이 모두 일치했다. 초기 화면을 포함한 접근성 트리와 화면 18개를 보관한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" tokens
done
node packages/cli/scripts/verify-dom.mjs "$OUT" tokens
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j11-class-list-2026-12-28 tokens
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 번들·지도·HTML 해시를 대조했다. 저장본 검사에서는 원본 함수와 앱 입력의 해시, 기준값, 파일 목록과 해시 형식, 화면 파일 헤더와 접근성 기록을 확인한다. 저장본만으로 번들 재생성, 픽셀 일치와 실기기 동작을 판정하지 않는다.
