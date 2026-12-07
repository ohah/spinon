# C11.4 `fit-content(calc(% - px))` 계획 실패 관점 검토 pass04 · 20개

**검토 대상:** [현재 구현 계획](./c11-4-root-html-fit-content-calc-subtraction.md)
**검토 대상 SHA-256:** `59cfe43f712a632dc1772f44ed6a02c6c4f88b939b9c9506bc0ae4953878614d`
**비교 근거:** [Chrome 158 사전 비교](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md), [Stylo AST 관측](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/stylo-typed-ast-observation.md), [현재 implementation/runtime 검토](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/implementation-runtime-review-20-pass01.md)
**검토 경계:** 이번 계획 해시의 목표·입력·완료 기준을 검토한다. pass03 계획 검토 및 구현/runtime 20관점을 대신하지 않는다.

| # | 실패 관점과 반례 질문 | 판정 및 근거 |
|---:|---|---|
| 1 | 계획의 제목과 상태가 bounded slice를 전체 CSS Grid 또는 C11.4 완료로 오해하게 하는가? | 통과. 계획 첫 문단과 완료 판정은 상위 C11.4/C11, 전체 CSS, WPT를 명시적으로 제외한다. |
| 2 | 기준 구현, 브라우저 버전과 fixture가 고정되어 결과를 재현할 수 없는가? | 통과. Chrome `158.0.8127.108`, 실행 파일 SHA-256, macOS·viewport·DPR 및 원본 fixture를 명시한다. |
| 3 | 계획이 CSS source text를 파싱해 AST term order를 추정하는가? | 통과. Stylo cascade 관측으로 두 author 표기가 동일 canonical AST가 됐음을 근거로 삼는다. |
| 4 | reversed-order alias를 제품에서 지원할지와 검사할 경계가 모호한가? | 통과. 두 표기 모두 지원하며 cascade와 RuntimeSession에서 동일 AST·geometry를 확인하는 순서를 적었다. |
| 5 | 지원 수학식이 임의 `calc()`로 과도하게 넓거나 의미상 음수 길이를 허용하는가? | 통과. `Sum(Percentage(p), Negate(LengthPx(l)))`의 두 항·finite nonnegative coefficient만 허용하고 다른 AST는 fail-closed한다. |
| 6 | 큰 유한 coefficient나 계산 결과 포화가 숨겨진 산술 요구가 되는가? | 제한과 한계가 드러난다. 후보 resolver의 CSS layout ceiling 보조 관측은 pinned oracle·제품 장면에 포함하지 않고, 현재 fixed content child 50px profile의 used track과 구분한다. |
| 7 | cyclic percentage와 definite percentage가 같은 basis라고 잘못 모델링되는가? | 통과. cyclic column/row와 definite width 40px/10px을 별도 Chrome oracle 장면으로 둔다. |
| 8 | row axis가 column-only 성공에 묻혀 검증되지 않는가? | 통과. cyclic row의 독립 expected track과 row property binding을 둔다. |
| 9 | 반대 축의 크기·auto track·template topology가 관측 범위 밖에서 늘어나는가? | 통과. calc track 하나와 auto 또는 fixed 20px opposite-axis shape만 허용하고 임의 track·repeat·area·line name을 거부한다. |
| 10 | item minimum contribution이 fit-content cap으로 잘려 웹과 다른 결과가 되는가? | 통과. 16px cap과 50px fixed minimum floor를 독립 oracle control 및 layout regression으로 분리했다. |
| 11 | 음수 cap 보정이 다른 signed CSS property 계산까지 바꾸는가? | 통과. 0 하한을 fit-content Grid track sizing 경계에 두고 공통 math resolver 변경을 제한한다. |
| 12 | 기존 `% + px` support나 Root HTML 밖 거부가 회귀하는가? | 통과. 기존 addition regression을 유지하고 일반 DOM/CSS admission은 범위 밖으로 고정한다. |
| 13 | oracle 행 수와 RuntimeSession 성공 장면 수가 혼합돼 coverage가 부풀려지는가? | 통과. 여덟 oracle row는 geometry 6 + alias 1 + floor 1이고 제품 RuntimeSession은 7 scenes, floor는 별도 regression이다. |
| 14 | frame 비교가 page offset, pixel rounding 또는 tolerance 때문에 다른 결과를 허용하는가? | 통과. root-relative typed track/frame 비교와 축별 `≤0.02 CSS px`를 명시한다. |
| 15 | computed track만 맞고 cascade·layout·render revision이 서로 다른 결과를 내는가? | 통과. 같은 key와 render snapshot을 확인하고 state/revision을 실행 계획에 포함한다. |
| 16 | invalid mutation 뒤 recovery 검사가 새로운 session에서 시작되어 stale state를 놓치는가? | 통과. 동일 `RuntimeSession`에서 invalid revision을 거부한 후 다음 valid revision으로 복구한다. |
| 17 | Android/iOS smoke가 화면 캡처만으로 기능 성공 또는 hardware GPU 증거로 해석되는가? | 통과. opt-in V8 app route와 revision evidence를 요구하고 AVD, simulator, surface pixel, 실기기 한계를 구별한다. |
| 18 | fixture-test 코드가 기본 제품 artifact에 실리거나 기본 scan만으로 positive control을 대신하는가? | 통과. Cargo/native/header/Gradle opt-in 일치를 유지하며 기본 artifact scan과 opt-in positive control을 양쪽 모두 요구한다. |
| 19 | focused test·linter 결과를 전체 workspace/CI 성공으로 넓히는가? | 통과. scoped command를 기록하고 기존 lint 경고·미실행 suite·CI를 별도 상태로 다룬다. |
| 20 | 계획 문서, 내부 명세, CSS 상태표, 로드맵과 PR 단계가 서로 충돌하는가? | 통과. 이번 bounded slice를 각 자료에 동기화하되 official `78/214`, checkbox 미완료, contract `0.1.0`을 유지하고 Tailnet/PR 검토를 별도 완료 gate로 둔다. |

## 판정

검토 대상 hash에서 구현 입력과 Chrome oracle 분모, axis별 basis, minimum floor, same-session recovery, fixture artifact 경계 및 완료 주장이 분리되어 있다. 코드 변경, oracle 입력, 지원 topology 또는 완료 기준을 바꾸면 이 표를 재사용하지 않고 새 hash로 다시 검토한다. 이 계획은 전체 C11.4, 전체 CSS, WPT, 실기기 GPU 또는 Release 완료를 뜻하지 않는다.
