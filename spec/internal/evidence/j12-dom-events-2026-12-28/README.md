# 문서 노드의 이벤트 전파와 리스너 수명

2026-12-28 · 0.1.0-draft · [계약](../../0143-dom-events.md) · [검사 함수](../../../../packages/cli/scripts/dom/events.js) · [수집](../../../../packages/cli/scripts/check-dom.mjs) · [재검사](../../../../packages/cli/scripts/verify-dom.mjs)

[기존 Android 앱](before/android-run1.json)은 문서 노드의 addEventListener가 없어 첫 등록에서 중단됐다. 이동 전후의 경로와 리스너 변경·취소·중복·재진입을 비교했다. 버튼은 검사를 시작하고, 전파 검사의 입력은 JS에서 만든 Event다.

Node 24.20.0·React 19.2.8 프로덕션 앱을 HeadlessChrome 159, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [Vite 8.3.1 기준](vite/chrome.json)과 [Rspack 2.2.7 기준](rspack/chrome.json)은 각 실행 전 새 Chrome 페이지에서 수집했다. 두 입력의 18행이 같았으며, 앱 6개에서 각각 두 번 버튼을 눌러 행 순서와 값이 모두 일치했다. 초기 화면을 포함한 접근성 트리와 화면 18개를 보관한다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-dom.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler" events
done
node packages/cli/scripts/verify-dom.mjs "$OUT" events
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-dom-events-2026-12-28 events
```

전용 가상 기기와 SPINON_SIM_DEVICE_SET, idb_companion, agent-browser가 필요하다. 수집 때 실제 번들·지도·HTML 해시를 대조했다. 저장본 검사에서는 원본 함수와 앱 입력의 해시, 기준값, 파일 목록과 해시 형식, 화면 파일 헤더와 접근성 기록을 확인한다. 저장본만으로 번들 재생성, 픽셀 일치와 실기기 동작을 판정하지 않는다.

## 메모리 압력과 강제 회수

첫 Android 세션에서 압력만 전하고 평가했을 때 노드와 살아 있는 래퍼가 각각 3개 남았다. 이후 리스너가 없는 대조용 객체도 같은 조건에서 남는 것을 확인했다. 일반 압력 신호는 GC 시점을 보장하지 않는다. 전용 빌드로만 강제 회수를 요청했다. [Android](android-gc.log)와 [iOS](ios-gc.log)에서 각각 24회씩 연결 상태와 분리 후 형제 하나만 보관한 상태에서 리스너가 살아 있었다. 형제까지 놓은 뒤 자체 순환 참조가 있던 노드·문자열·래퍼는 매번 0개였다. 렌더러 노드에서 다른 소유자의 삭제는 거부하고 기존 리스너를 유지한 뒤 렌더러가 제거하면 회수했다.

[검사 입력](../../../../spikes/js-compat/listener-checks.inc)과 [세션 검사기](../../../../spikes/js-compat/check-listeners.mjs)를 사용한다. OUT 아래에는 두 번들러의 앱 수집 결과가 있고 TARGET 아래에는 두 플랫폼의 기본 release libspinon_ffi.a가 있다. LLVM_NM은 NDK llvm-nm 경로다.

```sh
bash spikes/js-compat/build-engine.sh "$OUT/base" "$TARGET"
bash spikes/js-compat/build-engine.sh "$OUT/gc" "$TARGET" --listener-gc
mkdir "$OUT/cycles"
node spikes/js-compat/check-listeners.mjs "$OUT/cycles" "$OUT/base" "$OUT/gc" "$OUT/vite" "$OUT/rspack" "$AVD" "$UDID"
node spikes/js-compat/check-listeners.mjs spec/internal/evidence/j12-dom-events-2026-12-28
```

[바이너리 8개](binary-checks.json)의 SHA-256과 검사 문자열·심볼을 보관했다. 강제 회수 조회와 전용 실행 인수·결과 문자열은 검사 빌드 2개에만 있었다. APK 안의 libcounter.so는 심볼이 제거되어 두 Android 앱에서는 문자열만으로 구별했다. iOS 앱은 Spinon 실행 파일을 검사했다. 저장본 검사는 기록의 형식·결과만 대조한다. 일반적인 회수 시기, 외부 루트 수명, 장시간 메모리 상한은 이 실험으로 판단할 수 없다.
