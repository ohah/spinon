# C11.4 `fit-content(calc(% - px))` 계획 실패 관점 검토 pass03 · 20개

**검토 대상:** [현재 계획](./c11-4-root-html-fit-content-calc-subtraction.md)
**검토 대상 SHA-256:** `312ef5ed1990aee333461f03871795507c734b0a37a306af0a922ca6d16ee7a9`
**비교 기준:** [Chrome 158 oracle](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md), [Stylo AST 관측](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/stylo-typed-ast-observation.md), [현재 실행 증거](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/README.md)
**검토 범위:** 구현 진행·플랫폼 로그를 반영한 계획, 분모, 완료 조건, 미측정 경계. 구현 코드 20관점 리뷰를 대신하지 않는다.

| # | 공격 관점과 반례 질문 | 판정 및 근거 |
|---:|---|---|
| 1 | 제한 후보의 문구가 parsed Root HTML slice를 일반 author CSS 또는 전체 Grid 지원으로 넓혀 보이게 하는가? | 통과. 계획과 evidence가 일반 CSS admission, 전체 Grid, WPT와 전체 C11.4 완료를 제외한다. |
| 2 | CSS source spelling을 typed AST와 혼동해 허용 정책이 불안정한가? | 통과. 허용 기준은 canonical `Sum(Percentage, Negate(LengthPx))`이고 source 표기는 AST 관측에 종속된다. |
| 3 | `calc(-4px + 50%)`의 원문 항 순서가 AST에 남는다고 가정하는가? | 통과. pinned Stylo cascade 관측이 두 표기를 같은 AST로 만들며 계획은 둘 다 허용한다. |
| 4 | AST 검증이 nested negate, 추가 항, 곱셈 또는 음수 literal을 실수로 허용하는가? | 통과. 허용 AST를 정확한 두 항으로 제한하고 다른 shape를 fail-closed 대상으로 둔다. |
| 5 | `%`와 `px` 계수의 NaN·무한·음수 입력을 지원 장면에 포함하는가? | 통과. 계수는 finite/nonnegative로 제한하고 direct boundary rejection을 계획에 명시한다. |
| 6 | cyclic percentage basis를 definite basis의 계산으로 잘못 대체하는가? | 통과. Chrome과 제품 검증에서 cyclic column과 cyclic row를 각각 독립 장면으로 둔다. |
| 7 | row-axis case가 column-only proof에 숨어 빠지는가? | 통과. cyclic row scene과 row property binding을 따로 고정한다. |
| 8 | definite basis의 큰 값과 작은 값이 하나의 장면으로 뭉개져 cap 경계를 놓치는가? | 통과. 40px와 10px definite column을 구분하고 기대 used track을 기록한다. |
| 9 | 0px 또는 negative resolved cap을 parse/layout rejection으로 잘못 처리하는가? | 통과. Chrome oracle는 두 경우 used track 0px를 기대하며 제품 경로도 성공 scene으로 둔다. |
| 10 | 음수 clamp가 다른 CSS math 속성의 계산까지 변경하는가? | 통과. clamp 위치를 `fit-content()` Grid track sizing 경계로 한정하고 공통 resolver 변경을 금지한다. |
| 11 | cap이 item의 minimum contribution보다 작을 때 track floor를 잘라내는가? | 통과. 16px cap/50px contribution의 Chrome floor control을 별도 layout regression으로 둔다. |
| 12 | Chrome oracle 8행을 RuntimeSession 8장면 또는 8개 성공 장면으로 잘못 세는가? | 통과. oracle은 6 geometry+1 alias+1 floor이고 RuntimeSession 입력은 7, floor는 독립 회귀라고 분리한다. |
| 13 | 허용 오차가 프레임·좌표 비교에서 모호하거나 플랫폼별로 다르게 해석되는가? | 통과. root/item/content root-relative frame의 축별 `≤0.02 CSS px`를 고정한다. |
| 14 | used track 값을 item frame으로 추론하면서 topology가 여러 track을 숨기는가? | 통과. calc 축 하나, 한 direct item, fixed-size content child 하나를 요구하고 floor control은 따로 둔다. |
| 15 | cascade에서 허용한 AST가 projection 또는 direct `LayoutInput` 경계를 우회하는가? | 통과. 각 경계에서 owner/property/axis/AST 검사를 계획한다. |
| 16 | invalid revision 뒤 이전 성공 snapshot이 새 revision으로 오인될 수 있는가? | 통과. 같은 `RuntimeSession`의 revision `1 → 2 reject → 3 restore`, layout/render/cascade key 일치를 완료 조건으로 둔다. |
| 17 | 앱 검증이 단위 테스트나 fake engine만 실행한 것을 실제 V8 app route로 표현하는가? | 통과. Android AVD와 iOS Simulator opt-in app route를 별도 근거로 요구하고 RuntimeSession 단위 테스트와 구분한다. |
| 18 | iOS log truncation이 scene 결과 누락을 감춘 채 성공 처리되는가? | 통과. 세 log chunk 순서와 전체 report 재조립·scene ID·revision 확인을 evidence에 보존했다. |
| 19 | fixture가 기본 artifact에 들어가거나 기본 scan만으로 positive-control 동작을 주장하는가? | 통과. 기본 APK DEX/native 및 iOS archive/app 부재 scan과 fixture-enabled symbol/payload/app route를 대조한다. |
| 20 | AVD 화면을 hardware GPU/pixel parity로, simulator smoke를 WPT 또는 C11.4 완료로 확대하는가? | 통과. AVD software renderer, iOS pixel readback 부재, WPT·실기기·Release·CI 미검증을 각각 명시하고 상태 `78/214`, contract `0.1.0`을 유지한다. |

## 판정

이 계획 해시에서는 입력 AST, Chrome oracle 분모, same-session recovery, 앱·artifact 증거 경계와 완료 주장이 구분되어 있다. 구현 과정에서 새 비교 기준이나 지원 topology를 추가하면 이 기록을 재사용하지 않고 수정된 plan hash로 새 20관점 검토를 작성한다. 남은 플랫폼·WPT·Release·CI 미측정은 bounded slice의 현재 근거로 완료 처리하지 않는다.
