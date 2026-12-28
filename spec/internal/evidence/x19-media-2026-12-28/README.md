# X19 · 미디어 조건과 선택자 불일치 구분

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x19-media.md) · [계약](../../0117-source-locations.md#화면-조건) · [예제와 검사기](../../../../packages/cli/scripts/check-rules.mjs)

Node 24.20.0과 React 19.2.8에서 같은 App.jsx의 4행 5열을 선택했다. Chrome 159는 브라우저 요소를 클릭했고 Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터는 OS 트리의 문단 중앙을 탭했다. 새 결과 경로와 전용 기기의 SPINON_SIM_DEVICE_SET, idb 소켓, 빌드용 V8을 사용한다.

```sh
node --test packages/cli/test/css-rules.test.mjs
node packages/cli/scripts/check-rules.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite --media
node packages/cli/scripts/check-rules.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack --media
```

| 대상과 CSS 너비 | Vite 8.3.1 | Rspack 2.2.7 | 글자 크기 |
|---|---|---|---|
| Chrome 1280 | [처음](vite/web-1.json) · [교체](vite/web-2.json) | [처음](rspack/web-1.json) · [교체](rspack/web-2.json) | 30 → 30 |
| Android 약 411.43 | [처음](vite/android-1.json) · [교체](vite/android-2.json) | [처음](rspack/android-1.json) · [교체](rspack/android-2.json) | 26 → 30 |
| iOS 402 | [처음](vite/ios-1.json) · [교체](vite/ios-2.json) | [처음](rspack/ios-1.json) · [교체](rspack/ios-2.json) | 26 → 30 |

- [첫 규칙](vite/before.css)에서 너비가 700px 이상이면 5·7행의 색 #006699와 크기 30px, 699px 이하면 10·12행의 색 #0088aa와 크기 26px이 적용됐다. [교체](vite/after.css) 후에는 100px 이상인 세 환경에서 5·7행이 우선했다. 크기는 폭과 높이 조건 두 단계에 걸려 있다. [모바일의 첫 화면](rspack/ios-1.png)과 [변경 후](rspack/ios-2.png)를 비교할 수 있다.
- 조건이 참인 그룹의 .lead만 unmatched였다. 다른 그룹은 inactive로 표시했다. 14행의 중요 선언은 모든 환경에서 높이 조건이 거짓이었다. 각 선택의 선언 9개씩 모두 108개에서 상태와 원본 위치를 대조했다. 각 회의 CLI와 MCP 데이터가 같았고 이전 revision을 거절했다.
- [패킷 검사](../../../../packages/cli/test/css-rules.test.mjs)는 범위 밖 비트와 같은 규칙의 중복 상태, 조건 깊이 초과, 상속 중 조건 불일치도 다룬다. 창 크기 자체를 바꾸지 않았다. 조건식 문법 전체, 실기기와 운영 앱은 이 근거에서 제외한다.
