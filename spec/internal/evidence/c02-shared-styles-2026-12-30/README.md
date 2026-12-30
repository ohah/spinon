# 지연 JS에서 이미 적용한 스타일 재사용

2026-12-30 · macOS arm64 · Node 24.20.0 · Chrome 159.0.8154.113 · [비교 기준](../../../../plan/c02-shared-styles.md)

## 빌드와 오류 위치

[두 번들러와 세 대상의 비교](comparison.json)에서 src/labels.js의 첫 줄은 base.css, 둘째 줄은 box.module.css의 btn을 가져온다. App.jsx에서 직접 두 파일을 가져오거나 box를 row의 조합으로 가져오는 두 입력은 통과했다. 3cfe1089f에서는 모든 입력을 labels.js의 1행 8열에서 거부했다.

| 첫 화면의 명시적인 가져오기 | 입력 이름 | 변경 뒤 결과 | 조합 수 |
| --- | --- | --- | ---: |
| base와 box | both | 두 파일 재사용 | 6 |
| base와 row | compose | base, box, row 순서 유지 | 6 |
| base만 | partial | BUILD 2행 19열 | 6 |
| 없음 | only | BUILD 1행 8열 | 6 |

## 독립 HTML과 실제 청크

[Chrome의 세 상태와 모바일 참조](chrome.json)에서 처음에 빨강 96px, 버튼을 누르면 녹색 72px, 다시 누르면 빨강 96px였다. Chrome에 마우스 누름과 뗌을 전송하고 변경된 글자도 대조했다. 기준 HTML과 두 웹 앱의 높이는 32px였다. 웹 앱에는 스타일시트 한 개와 같은 순서의 가져오기 세 개가 매번 있었다. Android와 iOS에서 동적 JS 연결이 있고 app.css를 직접 소유하는 청크는 entry 하나였다. 모바일 실행과 실제 전송 횟수는 관찰하지 않았다.

[이름을 다시 내보내는 세 방법](sources.json)에서 최초 구현은 btn을 바로 내보내면 Vite의 48바이트 JS에 대응하는 맵을 얻지 못했고 Rspack은 다른 유형의 참조로 거절했다. 수정 후 두 번들러 모두 원본 바인딩을 포함하는 맵을 제공했다. JS 바인딩의 소스맵은 CSS 선택자 위치를 나타내지 않는다.

```sh
node --test packages/cli/test/script-styles.test.mjs packages/cli/test/css-classes.test.mjs packages/cli/test/css-compose-files.test.mjs packages/cli/test/plugins.test.mjs packages/cli/test/graph-background.test.mjs
node tools/css-reference/script-styles.mjs --shared
```
