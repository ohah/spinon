# J10 · HTML 요소의 이름과 이름공간 조회

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/j10-create-element-ns.md) · [계약](../../0137-dom-collections.md#html-이름공간에서-요소-만들기) · [비교 입력](../../../../packages/cli/scripts/dom/htmlns.js)

변경 전 c6e6589b7에서 [호스트 모형과 Rust 검사](before.txt)가 실패했다. 대소문자가 섞인 sPan까지 span 선택자에 일치했고 대문자 LINK가 외부 스타일시트로 분류됐다. 선택자에 넘기는 이름과 특수 요소 판정을 저장된 로컬 이름 기준으로 수정했다. 일반 태그 검색은 HTML 검색어만 ASCII 소문자로 바꾼다.

[Chrome 159의 Vite 기준](vite/chrome.json)과 [Rspack 기준](rspack/chrome.json)을 구현 전 별도 표준 모드 문서의 30행과 대조했다. 웹과 Android 17 API 37 AVD, iOS 26.2 Simulator에서 각 앱의 시작 상태와 두 번의 버튼 입력 후 접근성 트리 및 화면을 기록했다. 번들러별로 각 플랫폼의 앱 입력 파일 3개의 길이와 SHA-256도 빌드 기록과 대조했다.

| 입력 | Chrome 항목 | 앱 수 | 화면 수 |
| --- | ---: | ---: | ---: |
| HTML 요소 생성과 이름공간 조회 | 30 | 6 | 18 |
| [이름공간 검색](namespaces/vite/chrome.json) | 25 | 6 | 18 |
| [복제](clone/vite/chrome.json) | 31 | 6 | 18 |
| [선택자](selectors/vite/chrome.json) | 21 | 6 | 18 |

```sh
d=spec/internal/evidence/j10-create-element-ns-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" htmlns
for kind in namespaces clone selectors
do
  node packages/cli/scripts/verify-dom.mjs "$d/$kind" "$kind"
done
bun run test:js
cargo test --locked -p spinon-style -p spinon-runtime --lib namespace_creation
```

재검사는 저장된 입력과 결과, 버튼 상태와 PNG 헤더를 확인한다. [적합성 묶음](../x16-create-element-ns-2026-12-29/README.md)에서 원본 파일의 변경과 누락을 별도로 확인한다. 사용자 정의 요소, 접두사가 있는 요소, HTML 이외의 이름공간과 호스트 저장 한도 초과 거절은 모형에서 확인한 모바일의 제한이다. 실기기나 전체 DOM 적합성은 판정하지 않는다.
