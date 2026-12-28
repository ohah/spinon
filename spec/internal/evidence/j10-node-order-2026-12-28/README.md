# J10 · 노드 순서와 예외 번호 실행 기록

2026-12-28 · [0146](../../0146-node-order.md) · [판정 기준](../../../../plan/j10-node-order.md) · [입력](../../../../packages/cli/scripts/dom/order.js)

Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7을 사용했다. Android 17 ARM64 AVD와 iOS 26.2 Simulator는 모바일 V8, 웹은 HeadlessChrome 159다.

1. [변경 전 Android](before/android-run1.json)에서 DOMException.prototype에 code 서술자가 없어 enumerable을 읽다가 TypeError가 발생했다. [Chrome](before/chrome.json)에서는 상수와 예외 번호를 관찰할 수 있었다.
2. 각 번들러에서 별도 Chrome 문서의 25행을 앱에 넣었다. [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json)의 기준값이 같았다. 세 플랫폼에서 초기 화면과 두 번의 검사 탭을 각각 기록했다. 여섯 앱 모두 두 번 일치했다. 분리한 두 트리의 방향은 양쪽 비트와 반복 일관성만 대조했다. 실행기에서 원본 테스트와 비교 앱 해시, 표시 문구, 버튼 상태, PNG 헤더를 재검사한다.
3. Bun 11건 중 깊이 16,384의 모의 호스트는 루트·순서를 읽은 뒤 끝 요소의 wrapper 하나만 등록했다. 모바일 V8의 최대 트리 깊이를 측정한 결과는 아니다.
4. 별도 시간 검사에서 이름만 구현한 모의 예외로 두 건이 실패해 Node의 DOMException을 사용하도록 수정했다. js-compat의 node --test 51건을 재검사했다. GPU용 라이브러리의 Metal 의존성으로 지속 세션 도구 최초 링크가 실패해 기본 spinon-ffi로 다시 빌드했다. run-session.mjs로 웹과 두 모바일을 실행했다. [Android](android.txt)·[iOS](ios.txt)는 취소·난수·스트림 등을 포함한 출력 발췌다. [시간 측정](timing.txt) 34행은 세 환경에서 세 번씩 대조했다. OS 실기기와 앱 스토어 빌드는 실행하지 않았다.

```sh
node packages/cli/scripts/check-dom.mjs "$OUT/vite" "$AVD" "$SIM" "$IDB_SOCKET" vite order
node packages/cli/scripts/check-dom.mjs "$OUT/rspack" "$AVD" "$SIM" "$IDB_SOCKET" rspack order
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-node-order-2026-12-28 order
bun run test:js
```
