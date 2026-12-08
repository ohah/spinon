# C11.4 `px - %` 계획 상태 pass04 재검토 · 20개 실패 관점

**검토 대상 SHA-256:** `a662abcb9350bf1e886b968bbe1d9a92ff80e5efd20bc274df915e7ed5bc9ba3`  
**범위:** 계획 상태 변경과 계획 계약 자체의 실패 경로. 제품 구현/runtime 증거를 대체하지 않는다.

| # | 실패 관점 | 결과 |
|---:|---|---|
| 1 | 제한 구현·runtime 완료 상태가 CSS 일반 지원 완료로 읽히는가? | 통과. CSS Grid 전체·공개 admission·C11.4/C11 완료를 배제한다. |
| 2 | 새 계획 상태가 구현/runtime review 20개를 실제 diff와 결합하는가? | 통과. 구현/runtime 검토는 별도 증거로 유지하고 대상 hash는 코드 diff다. |
| 3 | Tailnet 동기화 주장이 실제 동기화 전 또는 Pages 배포를 포함하는가? | 통과. 선택 미리보기 동기화만 완료로 기록하고 Pages는 배포하지 않았다. |
| 4 | Tailnet pass01 결과가 GitHub merge나 전체 docs build 증거로 쓰이는가? | 통과. Tailnet sync는 route/hash 미리보기 근거이며 PR/merge와 분리한다. |
| 5 | 별도 PR diff review 30 gate가 implementation/runtime review로 대체되는가? | 통과. 실제 PR patch를 대상으로 하는 독립 merge gate를 명시한다. |
| 6 | Chrome oracle 장면 8개와 accepted denominator 7개가 섞이는가? | 통과. alias와 independent floor control을 분리한 7 accepted 기준이다. |
| 7 | 기존 `% - px` regression 장면을 신규 `px - %` accepted로 중복 계산하는가? | 통과. 선행 회귀 행렬은 별도로 표시한다. |
| 8 | AST 비교가 author 문자열 재파싱을 요구하는가? | 통과. cascade의 typed AST shape를 정확히 검사한다. |
| 9 | term order, extra terms, nested math가 계획 범위에 포함되는가? | 통과. 직접 두 항과 정해진 순서만 허용한다. |
| 10 | 계수의 부호·finite 조건이 빠져 invalid 값이 허용되는가? | 통과. percentage/length 각각의 유한성과 부호를 계약한다. |
| 11 | negative cap correction이 공통 math resolver로 번지는가? | 통과. fit-content Grid used-track boundary로만 제한한다. |
| 12 | Root owner/property/axis 또는 topology 변경을 허용하는가? | 통과. 기존 exact topology와 fail-closed 조건을 유지한다. |
| 13 | fixed-minimum control이 accepted single-item matrix를 오염시키는가? | 통과. 독립 layout regression으로 두며 denominator에 넣지 않는다. |
| 14 | revision rejection/recovery가 frame, surface pixel, compositor proof로 확장되는가? | 통과. RuntimeSession revision/frame 근거만 주장한다. |
| 15 | Android AVD가 실기기/hardware GPU이고 iOS screenshot이 surface readback인가? | 통과. 둘 다 simulator smoke로 제한한다. |
| 16 | fixture-positive artifact가 product/release artifact를 뜻하는가? | 통과. positive/negative opt-in fixture artifact 경계로 한정한다. |
| 17 | strict Clippy baseline failure가 숨거나 scoped lint pass가 전체 pass로 불리는가? | 통과. 두 결과를 분리하고 baseline lint를 소스에서 무시하지 않았다. |
| 18 | focused tests가 full workspace/CSS WPT 적합성으로 오인되는가? | 통과. focused test 범위와 미실행 WPT를 구분한다. |
| 19 | Tailnet preview와 official `78/214`, contract `0.1.0`, parent checkbox가 함께 바뀌는가? | 통과. 미리보기는 문서 전달 경계이며 공식 완료 집계·버전·상위 체크를 유지한다. |
| 20 | 두 plan의 새 해시와 pass04 review가 정확히 묶이는가? | 통과. 각 계획을 별도 SHA-256으로 고정하고 각자 20개 행을 갖는다. |

**판정:** 이 계획 변경의 상태·범위·근거 연결에서 새 결함을 찾지 못했다. 실제 PR diff는 별도의 30관점 검토 대상이다.
