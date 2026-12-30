# 문서 그래프의 로컬 PNG 배경

2026-12-30 · [계획과 사전 판정](../../../../plan/c02-background-png.md) · [로컬 스타일 계약](../../0134-style-import.md#로컬-png-배경) · [PNG 주소](../../0125-graph-png.md)

## 판정

macOS ARM64, Node 24.20.0, Rust 1.100.0에서 실행했다. [기준 커밋의 진단](before.txt)은 6331c77b6에 같은 2×2 PNG가 있어도 Vite와 Rspack의 웹, Android, iOS가 모두 BUILD로 거부한 결과다.

| 검사 | 입력과 결과 |
|---|---|
| [Chrome 159 화면과 모바일 그래프](chrome.json) | DPR 1에서 독립 HTML의 8×6 영역 9개를 캡처했다. 웹의 두 번들러는 각각 432픽셀 모두 일치했다. |
| [런타임 배치](runtime.txt) | 그래프의 PNG를 읽어 Stylo와 레이아웃을 거친 각 화면을 CPU로 합성했다. 위치, 반복, 한 축만 늘리기, cover 위·중앙·아래, contain, 그러데이션과 합성, 같은 그림 두 번을 검사했다. body와 html의 페이지 배경도 확인했다. |
| [장면과 GPU](render.txt) | 원본 RGBA를 같은 조건으로 장면에 넣고 CPU와 macOS wgpu 표면을 비교했다. [Chrome과 채널별 최대 차이](comparison.json)는 각 경로에서 0 또는 1이다. |
| 로컬 서명 파일 | Android 1,891바이트, iOS 1,883바이트다. 두 번들러 모두 바뀐 PNG 80바이트만 본문에 넣었다. Vite 377,316바이트, Rspack 460,308바이트를 재사용했다. 파일과 같은 한도에서 저장되고 1바이트 적은 한도에서는 Size로 거부됐다. |

화면 비교는 첫 PNG를 사용한다. 서명 파일은 왼쪽 위의 빨강 성분만 255에서 64로 바꾼 두 번째 PNG를 사용한다. 전송 파일 크기는 메타데이터 포함이며 HTTP 헤더와 재시도는 포함하지 않는다. 실제 기기의 전송 기록은 수집하지 않았다.

## 결함과 경계

- cover 위 정렬은 CPU와 GPU끼리 일치했지만 Chrome보다 아래 두 행의 16픽셀에서 채널 차이가 최대 96이었다. 원본에서 잘린 구역 밖까지 보간하던 계산을 고치고 가운데·아래 정렬도 대조했다.
- 빈 스타일 요소에 배경을 적용한 직후 배치하고 JS가 문서를 바꾸지 않으면 이미지 등록 뒤에도 첫 오류가 남았다. 내장 앱과 OTA 앱은 스타일과 그래프를 함께 제출한다. 세션 검사는 V8 실행의 성공만 대역으로 처리한다. 잘못된 스타일을 거절한 뒤의 정상 요청에서 첫 두 픽셀을 확인했다.
- [빌드 검사](../../../../packages/cli/test/graph-background.test.mjs)는 중첩한 참조와 JS 이미지 공유, 모듈과 로컬 글꼴, 개발 청크의 세대와 MIME, 링크와 파일 한도를 확인한다. 모바일 해석기는 잘못된 참조 순서, 다른 파일에 붙은 참조, 주석이나 문자열을 이용한 참조를 거절한다. 런타임 검사는 없는 원본과 손상된 원본, 원격 주소를 거절한다.
- Android·iOS 검사 범위는 번들, 그래프, 로컬 서명 파일이다. 모바일의 네이티브 V8, 앱 설치, 화면과 실제 OTA 복구는 확인하지 않았다. 다른 확대율, 매우 작은 비율로 줄인 그림, 색 프로필과 애니메이션 PNG에 대한 일치 판정도 포함하지 않는다.

## 재현

저장소 루트에서 잠긴 의존성을 준비하고 Chrome과 GPU를 사용할 수 있는 환경에서 실행한다. 로그의 빌드 경로는 저장하지 않았다.

```sh
export CARGO_INCREMENTAL=0
node tools/css-reference/script-styles.mjs --png --packet > chrome.json
cargo test --locked -p spinon-render-wgpu --lib background_png -- --nocapture --test-threads=1 > render.txt
cargo test --locked -p spinon-runtime --features cli-document-style --lib background_png -- --nocapture --test-threads=1 > runtime.txt
node tools/css-reference/compare-graph-background.mjs chrome.json render.txt runtime.txt
node --test packages/cli/test/graph-background.test.mjs
cargo test --locked -p spinon-ffi --features ota-preview --lib
```
