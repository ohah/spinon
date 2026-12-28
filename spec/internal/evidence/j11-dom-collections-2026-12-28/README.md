# J11 · 자식 컬렉션과 ID 검색

2026-12-28 · 0.1.0-draft · [계약](../../0137-dom-collections.md) · [입력](../../../../packages/cli/scripts/dom/collections.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

[변경 전 Android](before/android-run1.json)에서 초기 27행 입력의 첫 조회가 getElementById 미구현으로 실패했다. [Chrome 기준값](before/chrome.json)과 웹 성공 및 실패 화면을 함께 남겼다. 최종 입력에는 다른 노드의 getter 호출과 큰 순번을 더했다.

Node 24.20.0과 React 19.2.8로 프로덕션 앱을 만들었다. 각 번들러에서 빈 페이지에 main#app과 div를 넣은 HeadlessChrome 159로 기준값을 수집했다. [Vite 8.3.1](vite/chrome.json)과 [Rspack 2.2.7](rspack/chrome.json)의 28행이 동일했다. 앱은 같은 함수를 실행하고 행마다 직렬화한 값을 비교한다. 헤드리스 웹과 Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 버튼을 두 번씩 눌러 초기·1회·2회 화면 18개를 기록했다. 두 번 모두 28행이 일치했다. 다음 타이머에서 읽기까지 포함하며 강제 GC와 실기기 측정은 포함하지 않는다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" collections
done
node packages/cli/scripts/verify-dom.mjs "$OUT" collections
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j11-dom-collections-2026-12-28 collections
```

전용 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 시 JS·지도·HTML의 SHA-256을 실제 파일과 대조했다. 저장본 검사는 기준값과 소스·템플릿으로 앱 입력 해시를 다시 계산하고 산출물 목록과 해시 형식, 화면 파일 헤더, 접근성 기록의 문구·버튼을 확인한다. 번들 재생성과 픽셀 비교는 하지 않는다.
