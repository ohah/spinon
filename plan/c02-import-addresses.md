# C02 · 로컬 CSS 가져오기의 주소 표기

2026-12-30 · [기준과 비교 입력](../tools/css-reference/import-addresses.mjs) · [기존 가져오기](../spec/internal/0134-style-import.md)

## 구현 전 비교

macOS arm64, Node 24.20.0에서 App.css에 `@import url(first.css);`와 `@import './last.css';`를 둔다. first.css에서도 `@import URL( "./size.css" );`로 크기를 가져온다. 소문자 파일명, 같은 폴더의 실제 파일, 선두의 조건 없는 가져오기만 대상으로 한다.

- Chrome 159의 독립 HTML은 네 파일을 한 번씩 받았다. size.css가 너비 118px, first.css가 높이 44px, last.css가 녹색을 정했다. Spinon 1c393b275의 Vite와 Rspack은 웹·Android·iOS에서 모두 App.css의 1행 1열을 BUILD로 거부했다.
- 웹 출력은 입력 CSS 바이트를 보존하고 같은 화면과 요청 수를 보여야 한다. 모바일은 기존 해석기가 검사하는 큰따옴표와 ./ 표기로 변환한다. [해석기](../crates/spinon-ffi/src/runtime_gpu/ffi/embedded/style.rs)의 입력을 바꾸지 않도록 기존 표기로 쓴 네 파일과 각각의 객체 해시, 자식 순서와 내용을 대조한다.
- 대소문자 구분을 완화하는 곳은 URL 함수 이름이다. 이스케이프, 짝이 안 맞는 따옴표, 주석을 끼운 주소, 원격 파일, 상위 폴더, 조건, 중복과 순환은 계속 거부한다. 원문과 변환본의 크기를 따로 제한한다. 앞에서 표기를 바꿔도 뒤의 잘못된 속성이나 PNG에 대해 원래 행·열을 보고해야 한다.

## 구현 뒤 대조

[관찰 기록](../spec/internal/evidence/c02-import-addresses-2026-12-30/README.md)에서 기준 HTML과 Vite·Rspack의 웹 페이지는 같은 파일을 받아 크기와 색이 일치했다. Android·iOS용 두 번들러가 네 스타일에 대해 같은 객체와 순서를 생성했다. 운영 서버나 설치한 앱의 관찰은 포함하지 않는다.

- [주소 조합](../packages/cli/test/graph-import.test.mjs)에서는 문자열 4종과 URL 함수 54종, 원본과 변환본의 총량 초과, 잘못된 경로와 중복·재귀, 개발 서버에서 App.css의 명시적인 순서를 검사했다.
- [글꼴과 배경](../packages/cli/test/graph-font.test.mjs)에서는 변환할 주소 길이가 늘거나 줄어도 이어지는 글꼴과 그림의 내용 및 자원 참조가 유지됐다. 잘못된 배경 파일의 오류는 바꾸기 전 원문 위치와 일치했다.
