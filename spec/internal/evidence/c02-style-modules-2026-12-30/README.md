# C02 · 같은 이름의 클래스 두 개

2026-12-30 · [계획](../../../../plan/c02-style-modules.md) · [구현 계약](../../0134-style-import.md#css-modules의-로컬-클래스) · [입력과 비교](../../../../tools/css-reference/class-modules.mjs)

macOS ARM64, Node 24.20.0, Vite 8.3.1, Rspack 2.2.7, Lightning CSS 1.33.0을 사용했다. [변경 전](baseline.log) 93375c8d8에서 두 모듈을 함께 가져온 JSX는 여섯 빌드에서 모두 App.jsx 첫 줄의 바인딩을 거절했다.

## 웹과 모바일

첫 요소는 card.module.css의 기본 객체에서 card를 읽고 같은 파일의 featured를 이름으로 가져온다. 두 번째는 row.module.css의 card를 row라는 이름으로 가져온다. Chrome 159의 320×480 화면에서 ID로 직접 스타일을 지정한 기준 페이지와 각 웹 앱을 비교했다. [원본 관측값](observation.json)에 화면별 좌표·크기·색상·텍스트와 내보내기 목록을 보관한다.

| 왼쪽 여백 | 첫 요소 x | 첫 요소 너비 × 높이 | 두 번째 x | 두 번째 너비 × 높이 |
| --- | ---: | ---: | ---: | ---: |
| 9px | 17 | 295 × 32 | 8 | 78 × 21 |
| 27px | 35 | 277 × 32 | 8 | 78 × 21 |

기준 페이지와 두 웹 앱 모두 첫 요소는 초록, 두 번째는 파랑이었다. Vite와 Rspack의 Android·iOS 그래프에서 JS의 클래스와 CSS의 선택자가 연결되고, 같은 입력에서 두 웹 산출물과 같은 CSS를 사용했다. 모바일은 내장용 그래프를 확인했다. 기기 화면은 이번 측정에서 제외했다.

## 변경과 서명

두 번째 스냅샷에서 바뀐 자원은 spm-card.css 하나였다. [OTA 파일을 생성](../../../../tools/css-reference/script-style-packet.mjs)해 pack-local 예상 길이와 대조했다. 압축 절감량은 0바이트였고, 전체 길이보다 1바이트 작은 한도에서 네 경우 모두 Size로 거절됐다.

| 대상 | 변경한 CSS | 재사용한 원본 바이트 | 서명 등 포함 전체 바이트 |
| --- | ---: | ---: | ---: |
| Vite Android | 92 | 375,583 | 2,068 |
| Vite iOS | 92 | 375,583 | 2,060 |
| Rspack Android | 92 | 458,744 | 2,068 |
| Rspack iOS | 92 | 458,744 | 2,060 |

## 재현

```sh
node tools/css-reference/script-styles.mjs --classes --packet
node --test --test-concurrency=2 packages/cli/test/css-classes.test.mjs packages/cli/test/script-styles.test.mjs packages/cli/test/graph-*.test.mjs packages/cli/test/plugins.test.mjs
```
