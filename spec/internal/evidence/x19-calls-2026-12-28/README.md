# React 호출로 만든 요소 직접 선택

2026-12-28 · X19 · [비교 계획](../../../../plan/x19-create-element.md) · [계약](../../0117-source-locations.md)

[기존 예제](../../../../packages/cli/examples/components/App.jsx)를 복사한 뒤 [App.jsx](App.jsx), parts 아래 [Counter.js](Counter.js)와 [Label.ts](Label.ts)를 두고 저장소 루트에서 다음 명령으로 각 조합을 시작했다. Chrome 159, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 Vite 8.3.1과 Rspack 2.2.7을 각각 실행했다.

```sh
node packages/cli/src/main.mjs dev --pick --project "$PROJECT" --platform "$TARGET" --device "$ID" --bundler "$TOOL" --json
```

- 최초 선택 전과 Add, Guest · 0 문단을 순서대로 누른 뒤 [조회기](read.mjs)로 CLI와 MCP의 트리와 선택 결과를 저장했다. 조회기는 같은 프로젝트 사본 세 개를 web, android, ios로 둔 디렉터리를 H로 받고 인자는 before, button, p 순서다. 두 번째 실행에서는 번들러를 바꿨다.
- [웹 Vite](web-vite/web-button.data)와 [Rspack](web-rspack/web-button.data), [Android Vite](android-vite/android-button.data)와 [Rspack](android-rspack/android-button.data), [iOS Vite](ios-vite/ios-button.data)와 [Rspack](ios-rspack/ios-button.data) 모두 버튼은 Counter.js 8행 5열, 문단은 Label.ts 4행 10열이다. 선택 전과 이전 화면 번호의 조회는 STALE이었다. 18개 트리와 12개 선택에서 두 인터페이스가 일치했다.
- 각 디렉터리의 screens.txt는 최초 화면, 문단, 버튼 순의 PNG 해시다. 동일한 파일은 screen.png 하나로 보존했다. [Android Rspack의 문단](android-rspack/p.png)만 전체 PNG가 달랐고 시스템 표시줄을 제외한 영역은 픽셀 단위로 같았다. 카운터는 0을 유지했다.

```sh
d=spec/internal/evidence/x19-calls-2026-12-28
python3 -I -S "$d/verify.py"
swift "$d/compare.swift"
node --test packages/cli/test/source-locations.test.mjs
```

[회귀 검사](../../../../packages/cli/test/source-locations.test.mjs)의 중첩 호출과 번들러 두 경우는 구현 전에 위치를 찾지 못했다. Babel 7.29.20에서 일반 가져오기도 라이브 바인딩이므로 constant만 보면 기본·이름 가져오기를 빠뜨린다. 현재 범위의 가져오기와 실제 재할당 기록을 확인한다. 동적 재정의, 다른 파일의 별칭을 통한 변경은 추적하지 않는다.
