# HTML 요소의 이름공간과 로컬 이름 비교

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/j10-namespace.md) · [동작과 오류](../../0137-dom-collections.md#이름공간과-로컬-이름) · [비교 입력](../../../../packages/cli/scripts/dom/namespaces.js)

## 무엇을 비교했나

macOS ARM64의 Chrome 159에서 같은 입력을 먼저 실행했다. [Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)은 별도의 Chrome 실행이며 처음 얻은 25개 행과 모두 같았다. 각 빌드의 JS 입력에 Chrome 결과를 넣고 앱이 첫 번째와 두 번째 탭에서 각각 새 트리를 구성해 값을 비교했다. 이름, 행 수, 값과 순서가 모두 일치해야 성공을 표시한다. [실행 절차](../../../../packages/cli/scripts/check-dom.mjs) · [판정](../../../../packages/cli/scripts/dom/compare.jsx)

- createElement에 sPaN을 주면 localName은 span이고 tagName은 SPAN이다. 일반 태그 검색은 SPAN에도 일치하지만 이름공간을 지정하면 span만 일치한다. 빈 이름공간, 대소문자가 다른 URI, 외부 이름공간에는 이 요소가 없었다.
- 검색 대상인 그룹을 분리하면 상위 목록에서 사라지고 그룹 안의 목록은 그대로 남았다. 재삽입과 ID 변경 뒤에는 이름 조회도 갱신됐다. 복제한 트리의 목록은 원본을 편집해도 유지됐다.
- 잘못된 수신자, 인수 부족, Symbol은 TypeError였다. 두 인자의 문자열 변환 순서, 중간에 구분 기호가 든 검색어, 별표, null과 빈 값, 목록 동일성도 비교했다.

| 두 번째 실행 | 웹 | Android 17 AVD | iOS 26.2 Simulator |
| --- | --- | --- | --- |
| Vite | [25개 일치](vite/web-run2.png) | [25개 일치](vite/android-run2.png) | [25개 일치](vite/ios-run2.png) |
| Rspack | [25개 일치](rspack/web-run2.png) | [25개 일치](rspack/android-run2.png) | [25개 일치](rspack/ios-run2.png) |

## 회귀와 한계

변경 전 수신자에는 getElementsByTagNameNS가 없었다. 처음 추가한 클래스 접근자는 Chrome과 달리 열거할 수 없어서 세 이름 속성을 열거 가능하게 수정했다. [깊이 12,000의 모의 문서](../../../../examples/bootstrap/editing.test.ts)에서 전체 길이를 읽고 다른 이름공간의 요소 하나에 접근한 뒤 래퍼가 두 개였고 새 노드 예약과 문서 변경은 없었다. [Rust 경계](../../../../crates/spinon-runtime/src/host/document/query_tests.rs)에서는 UTF-16 조회, 작은 버퍼를 그대로 두는지, 존재하지 않는 키와 Text·잘못된 필드 거절을 검사한다.

같은 네이티브 구현으로 [복제](clone/vite/chrome.json) 31개, [자식 편집](children/vite/chrome.json) 34개, [기존 자손 검색](descendants/vite/chrome.json) 26개도 다시 실행했다. 각각 빌드 두 종류와 플랫폼 세 곳에서 두 번씩 일치했다. 네 입력으로 앱 24개, 탭 48회, 화면 72개를 수집했다. 각 빌드에 기록한 결과 파일의 길이와 SHA-256을 실제 산출물에 대조했다.

원본의 별도 사본에서 기준 행 삭제·이름 중복·값 변경·순서 반전, 입력과 소스 지문 교체, 번들러 교체, 세 플랫폼의 두 번째 실행 횟수와 PNG 표식 변경까지 13건을 거부하고 복원 후 재검사했다. 재검사는 전체 픽셀 비교를 수행하지 않는다. HTML 이외의 요소 생성과 렌더링, 실기기는 확인하지 않았다.

```sh
d=spec/internal/evidence/j10-namespace-2026-12-29
for kind in namespaces clone children descendants; do
  input="$d/$kind"
  if test "$kind" = namespaces; then input="$d"; fi
  node packages/cli/scripts/verify-dom.mjs "$input" "$kind" || exit 1
done
```
