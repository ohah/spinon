# X13 · 형제의 순번으로 선택한 CSS 선언

2026-12-29 · 0.1.0-draft · [검사 계획](../../../../plan/x13-structural-selectors.md) · [지원 문법](../../0117-source-locations.md#형제의-순번) · [검사기](../../../../packages/cli/scripts/structural-rules.mjs)

## 적용 전후

[첫 스타일시트](vite/before.css)와 [저장 뒤 스타일시트](vite/after.css)를 Chrome 159 표준 모드의 별도 문서에 적용했다. div.panel의 자식을 p, p.title, span 순서로 두고 두 번째 문단에서 각 selectorText의 matches 결과와 getComputedStyle을 [대조](chrome.json)했다.

| 장면 | 일치한 줄 | 색과 결정한 줄 | 글자 크기와 결정한 줄 |
| --- | --- | --- | --- |
| 처음 | 3, 4, 5, 7, 8, 10, 12, 13, 14, 15 | #007799, 8행 | 31px, 14행 |
| 저장 뒤 | 3, 4, 7, 10, 12, 13, 14, 15 | #225511, 7행 | 22px, 15행 |

첫 장면은 마지막 문단이므로 8행이 7행과 같은 명시도로 나중에 적용됐다. 뒤에는 8행 조건과 맞지 않는다. 글자 크기는 14행의 important를 제거한 뒤 같은 명시도의 15행이 이긴다. 수정 전 [개발 도구 검사](../../../../packages/cli/test/css-rules.test.mjs)에서 first-of-type을 만나면 설명을 만들지 못했다. 수정 후 단순 의사 클래스와 An+B, 잘못된 계수·띄어쓰기와 범위 밖 조건을 확인했다.

## 개발 세션

macOS ARM64, Rust 1.100.0, Node 24.20.0, React 19.2.8에서 Vite 8.3.1 및 Rspack 2.2.7로 실행했다. 각 앱에서 두 장면, 장면당 선언 12건을 조사했다. CLI와 MCP가 응답한 선택 노드가 같고, 저장 전의 revision으로 다시 요청했을 때 두 경로가 모두 STALE을 반환했다.

| 번들러 | 웹 Chrome 159 | Android 17 API 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 Simulator |
| --- | --- | --- | --- |
| Vite | [전](vite/web-1.json) · [후](vite/web-2.json) | [전](vite/android-1.json) · [후](vite/android-2.json) | [전](vite/ios-1.json) · [후](vite/ios-2.json) |
| Rspack | [전](rspack/web-1.json) · [후](rspack/web-2.json) | [전](rspack/android-1.json) · [후](rspack/android-2.json) | [전](rspack/ios-1.json) · [후](rspack/ios-2.json) |

```sh
for b in vite rspack
do
  node packages/cli/scripts/check-rules.mjs "$OUT/$b" "$ANDROID" "$IOS" "$IDB_SOCKET" "$b" --structural
done
node packages/cli/scripts/structural-rules.mjs "$OUT"
```

새 실행에는 전용 가상 기기와 SPINON_SIM_DEVICE_SET 및 빈 출력 폴더를 사용한다. 보관 기록은 마지막 명령에 이 문서가 있는 폴더를 지정해 검사한다. 이미지 파일은 PNG 서명을 확인한다. 픽셀 일치, 하위 목록 of, 동적으로 바뀌는 형제와 실기기는 이번 대조에 포함하지 않았다.
