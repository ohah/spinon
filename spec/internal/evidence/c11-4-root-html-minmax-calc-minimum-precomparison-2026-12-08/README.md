# C11.4 기본 Root HTML `minmax(calc(), max-content)` 최소 함수 사전 비교

## 범위

기존 [C11.4 cyclic `minmax(calc())` 최소값 opt-in 계획](../../../../plan/c11-4-cyclic-minmax-calc-minimum.md)은 전용 Style/Layout fixture 경로를 검증했고 PR #491로 병합됐다. 이 자료는 그 결과를 기본 Root HTML 경로의 지원 근거로 재사용하지 않는다. 새 입력은 `RuntimeSession::new_runtime_gpu_with_root_html`에서 읽을 별도 HTML fixture다.

입력은 [고정 HTML](../../../../tests/fixtures/css/c11/root-html-grid-minmax-calc-minimum-runtime.html) 한 개다. 10×10 CSS px payload를 둔 Grid 네 개가 열·행, cyclic `max-content` 크기·definite 10px 크기를 각각 교차한다. 외부 자원이나 글꼴 로딩은 사용하지 않는다.

## 기준 구현과 환경

- 기준 구현: HeadlessChrome `158.0.0.0`, `agent-browser 0.31.1`
- 사용자 에이전트: `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/158.0.0.0 Safari/537.36`
- viewport: `1280×633` CSS px, DPR 1
- 입력 SHA-256: `b6f5d6e18d5f051acd44fd46dc991292f4348fe69ab7b1d489aadef4e868a34b`
- 화면 SHA-256: `4b58d3a1e5058feccc629934a9f27ab44207d1f85e3fbaa7d83782966cd13ab3`
- 브라우저 관측 원본: [chrome-158-observation.json](./chrome-158-observation.json)
- 규범 기반 독립 기대값: [spec-derived-expectations.json](./spec-derived-expectations.json)
- 화면: [chrome-158.png](./chrome-158.png)

2026-12-08에 현재 fixture 해시를 다시 고정하고 같은 Chrome 158 환경에서 재실행했다. 이번 재실행의 DOMRect·computed `grid-template-columns/rows`·scroll 크기는 아래 JSON에 기록했다. 이전 fixture ID 추가 전 화면과 현재 화면의 PNG SHA-256은 모두 `4b58d3a1e5058feccc629934a9f27ab44207d1f85e3fbaa7d83782966cd13ab3`로 같으며, 현재 fixture를 연 새 캡처도 [chrome-158.png](./chrome-158.png)로 보존했다. 브라우저 화면 캡처는 시각 확인 자료이며 CSSOM/DOM 측정값은 JSON에 따로 보존했다.

## 독립 계산

[CSS Grid Layout Module Level 1, 2025-03-26 CRD §7.2.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#track-sizes)은 열 percentage를 grid의 inner inline size, 행 percentage를 inner block size에 상대적으로 정의하고, `minmax(min,max)`에서 `max < min`이면 최대를 최소까지 올린다. [§11.1 Grid Sizing Algorithm](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#algo-grid-sizing)은 cyclic percentage track size를 intrinsic container sizing 단계에서 `auto`처럼 계산한 다음 결과 container 크기를 기준으로 실제 track sizing 단계에서 resolve한다.

payload의 max-content 기여는 두 축에서 10px이다. cyclic 장면의 intrinsic root 크기와 definite control 크기도 기준 축에서 10px이다. final sizing 때 열의 minimum은 `200% × 10px + 4px = 24px`, 행의 minimum은 `200% × 10px + 2px = 22px`이다. `max-content` maximum은 10px이므로 규범의 floor 규칙에 따라 used track은 각각 24px·22px이다. root는 10×10px로 남고 visible overflow를 허용한 item은 해당 track까지 늘어난다.

## Chrome 관측

네 장면 모두 기대값과 정확히 일치했다. cyclic·definite 열은 root width 10px, column 24px, item width 24px, `scrollWidth=24px`이다. cyclic·definite 행은 root height 10px, row 22px, item height 22px, `scrollHeight=22px`이다. 나머지 축과 payload 크기는 10px이다. 상세 좌표는 두 JSON을 참조한다.

## 판정 한계

이 비교는 Chrome 동작과 독립 산술만 고정한다. Spinon 기본 Root HTML 동작, Stylo의 실제 typed AST, Taffy 결과, 모바일 앱 경로, GPU surface 픽셀, WPT 적합성은 검증하지 않았다. 이 자료만으로 CSS 지원 또는 C11.4 완료를 선언하지 않는다.
