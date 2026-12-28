# X19 · 여러 조건이 있는 선택자와 선언의 우선순위

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x19-complex-selectors.md) · [명시도 계약](../../0117-source-locations.md#복합-선택자의-명시도) · [예제 생성과 검사](../../../../packages/cli/scripts/check-rules.mjs)

Node 24.20.0과 React 19.2.8에서 개발 서버의 --pick을 사용했다. Chrome 159에서는 실제 요소를 클릭하고 matches, getComputedStyle로 확인했다. Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터에서는 OS 트리의 ‘조사 대상’ 중앙을 탭했다. 빌드용 V8, 전용 기기와 SPINON_SIM_DEVICE_SET, idb 소켓을 지정해 새 결과 경로로 실행한다.

```sh
node --test packages/cli/test/css-rules.test.mjs
node packages/cli/scripts/check-rules.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-rules.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
```

| 빌드 | Chrome | Android | iOS |
|---|---|---|---|
| Vite 8.3.1 | [처음](vite/web-1.json) · [교체](vite/web-2.json) | [처음](vite/android-1.json) · [교체](vite/android-2.json) | [처음](vite/ios-1.json) · [교체](vite/ios-2.json) |
| Rspack 2.2.7 | [처음](rspack/web-1.json) · [교체](rspack/web-2.json) | [처음](rspack/android-1.json) · [교체](rspack/android-2.json) | [처음](rspack/ios-1.json) · [교체](rspack/ios-2.json) |

[첫 시트](vite/before.css)에서는 11행 p:not(.lead)의 중요 선언이 이긴다. [중요도를 제거](vite/after.css)하면 9행 :is(#missing, .title)이 ID의 명시도를 갖고 우선한다. [첫 화면](vite/ios-1.png)의 #0088aa가 [교체 화면](vite/ios-2.png)의 #006699로 바뀐다. 12행은 선택자가 맞지 않는다. 글자 크기에서는 13행과 15행의 명시도가 같아서 뒤의 15행 30px이 적용된다. 14행은 명시도가 낮다.

12회 모두 App.jsx의 4행 5열을 선택했다. 각 회의 선언 12개, 모두 144개에서 위치·일치와 우선순위를 대조했다. CLI와 MCP의 응답 데이터를 비교하고 노드 한 개씩 보관했다. 두 번째 조회 전에는 이전 화면 번호 거절과 선택 해제도 확인했다. 조건부 규칙, 임의의 선택자 조합과 실기기 입력은 범위 밖이다.
