# C02 · 가져오는 스타일의 로컬 주소

2026-12-30 · [계획](../../../../plan/c02-import-addresses.md) · [허용하는 경로](../../0134-style-import.md#입력)

macOS arm64, Node 24.20.0, Chrome 159.0.8154.113에서 같은 디렉터리 안의 문자열과 URL 참조를 비교했다. [수집기](../../../../tools/css-reference/import-addresses.mjs)는 앱과 별도의 HTML을 만들고 HTTP 요청과 최종 크기·색을 읽는다.

- [변경 전](before.json)은 1c393b275에 수집기를 놓고 `node tools/css-reference/import-addresses.mjs --baseline`을 실행했다. 여섯 빌드가 모두 App.css 1행 1열에서 BUILD로 끝났다. 독립 HTML은 성공했다.
- [변경 후](after.json)는 `node tools/css-reference/import-addresses.mjs`로 수집했다. Chrome에서 독립 HTML과 Vite·Rspack 웹 앱은 app.css, first.css, size.css, last.css를 각각 한 번 요청했다. 크기는 118 × 44px, 색은 rgb(0, 128, 0)이었다. 첫 번째 자식의 너비, 부모의 높이와 마지막 형제의 색을 따로 확인했다.
- 같은 수집기가 각 번들러에서 Android용과 iOS용 그래프를 만들었다. 입력 표기를 바꿔 다시 만든 그래프와 비교했을 때 네 CSS 파일 각각의 모바일 바이트, 객체 해시와 자식 순서는 같았다. 웹 출력의 네 파일도 입력과 한 바이트씩 대조했다. 모바일 기기에서 다시 실행하거나 OTA를 설치하는 검사는 포함하지 않았다.

빌드 거부 조건과 글꼴·이미지 위치는 `node --test packages/cli/test/graph-import.test.mjs packages/cli/test/graph-font.test.mjs`로 확인한다.
