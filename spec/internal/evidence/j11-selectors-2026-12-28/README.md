# J11 · 선택자와 검색 결과

2026-12-28 · 0.1.0-draft · [계약](../../0140-selectors.md) · [검사 함수](../../../../packages/cli/scripts/dom/selectors.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

처음 [호환 모드 Chrome](quirks/chrome.json)에서 대소문자가 다른 클래스가 일치해 [표준 모드 웹](quirks/web-run1.json)과 달랐다. 기준과 앱을 모두 표준 모드로 맞췄다. [변경 전 Android](before/android-run1.json)에는 querySelector가 없었다. [첫 파서 연결](parser/android-run1.json)에서는 SyntaxError가 발생했다. Stylo 기본 설정에서는 :has가 비활성 상태였다. 문서 검색 전용 파서에서 :has와 :nth-child의 of를 허용했다. 마지막 입력에는 :nth-child(2 of .item)도 추가했다. Rust에서 전역 설정 보존·분리된 스타일 루트 거부·빈 문서의 잘못된 문법·결과 버퍼·예약과 변경 번호 보존을 검사했다.

Node 24.20.0·React 19.2.8 프로덕션 앱을 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [Vite 8.3.1 기준](vite/chrome.json)과 [Rspack 2.2.7 기준](rspack/chrome.json)은 각 실행 전 새 Chrome 페이지에서 수집했다. 두 입력의 21행이 같았으며, 앱 6개에서 각각 두 번 버튼을 눌러 행 순서와 값이 모두 일치했다. 초기 화면을 포함한 접근성 트리와 화면 18개를 보관한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" selectors
done
node packages/cli/scripts/verify-dom.mjs "$OUT" selectors
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j11-selectors-2026-12-28 selectors
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 번들·지도·HTML 해시를 대조했다. 저장본 검사에서는 원본 함수와 앱 입력의 해시, 기준값, 파일 목록과 해시 형식, 화면 파일 헤더와 접근성 기록을 확인한다. 저장본만으로 번들 재생성, 픽셀 일치와 실기기 동작을 판정하지 않는다.

앞선 [자식 목록](standards/standards-collections.json) 28행, [토큰](standards/standards-tokens.json) 27행, [텍스트](standards/standards-text.json) 23행의 기준을 Chrome 표준 모드로 다시 수집해 기존 값과 일치함을 확인했다.
