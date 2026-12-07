# C11.4 · parsed Root HTML `fit-content(calc(% - px))` 제한 구현 계획

**상태:** 제한 구현과 시뮬레이터 검증을 진행했다. 고정된 일곱 입력 장면의 기본 `RuntimeSession` geometry/render 검사, 같은 세션의 잘못된 revision 거부 후 복구, Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator의 opt-in 앱 경로가 통과했다. Android 기본 APK와 iOS 기본 build에서 fixture 전용 payload·진입점이 빠지는 경계도 확인 중이다. 이 slice를 전체 CSS Grid·WPT 또는 C11.4 완료로 취급하지 않는다. 공식 `78/214`, C11.4/C11 미완료 및 내부 숫자 계약 `0.1.0`을 유지한다.

- **기준 profile:** [Root HTML `fit-content(calc())` 제한 구현](./c11-4-cyclic-fit-content-calc-root-html-runtime.md), PR [#1396](https://github.com/ohah/spinon/pull/1396)
- **비교 모델:** [Chrome 158 여덟 oracle case·음수 cap·minimum floor 근거](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md) · [Stylo typed-AST 정규화 관측](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/stylo-typed-ast-observation.md)
- **계획 검토:** 이 파일의 SHA-256에 고정한 [구현 증거 반영 후 실패 관점 검토 20개](./c11-4-root-html-fit-content-calc-subtraction-plan-review-pass04-20.md)
- **구현 검토:** 소스 tree hash에 고정한 [구현·runtime 실패 관점 검토 20개](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/implementation-runtime-review-20-pass01.md)
- **후속 순서:** [C11.4 Grid 순차 계획](./c11-4-grid-track-sizing.md)

## 2026-12-08 구현 진행과 증거

- 기본 parsed `RuntimeSession`에서 일곱 accepted input scene의 canonical calc AST, root/item/content frame, paint bounds와 cascade/layout/render revision key를 Chrome 158 사전 비교값과 대조했다. Chrome의 별도 minimum-contribution floor control은 독립 layout regression으로 유지한다.
- Android API 37 ARM64 AVD의 opt-in V8 fixture route와 iPhone 17 Pro/iOS 26.2 Simulator의 opt-in V8 fixture route에서 일곱 장면, 같은 세션의 revision `1 → 2(잘못된 두-track 변경 거부) → 3(복구)`를 확인했다. Android 그래픽은 가상 장치 렌더러이며 하드웨어 GPU 측정이 아니다.
- `spinon-style` 2/2, `spinon-style-to-layout` 5/5, `spinon-layout` 9/9, fixed-minimum floor 1/1, fixture-enabled `spinon-runtime` 1/1 focused tests와 `cargo fmt --all -- --check`를 다시 실행해 통과했다. 변경 밖 기존 Clippy 경고와 허용 범위를 둔 scoped 결과는 evidence에 구분해 기록한다.
- Android 기본 APK의 DEX와 기본 native library, iOS 기본 build의 archive/app에서 fixture marker 부재를 검사하고 opt-in build를 positive control로 대조한다. 화면 캡처는 앱의 실행 결과 화면이며, iOS Metal surface pixel readback·compositor 이후 pixels·실기기 GPU 결과는 아니다.
- 실행 로그, 대상 source hash, artifact hash, 20관점 계획·구현 검토는 [실행 evidence와 검토 기록](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-runtime-2026-12-08/README.md)에 연결한다. 이 제한 작업의 PR은 아직 열지 않았다.

## 목표와 지원 모양

Chrome 158은 기존 #1396의 네 Root HTML scene과 같은 topology에서 `fit-content(calc(<percentage> - <length>))`를 처리한다. 이 계획은 기본 parsed `RuntimeSession::new_runtime_gpu_with_root_html()`에서 해당 한정 입력을 cascade, style-to-layout projection, `LayoutInput`, Taffy grid sizing과 renderer snapshot까지 연결한다. 기존 `% + px` profile을 유지하고 다른 Root HTML profile 또는 일반 DOM CSS admission을 열지 않는다.

Chrome은 같은 definite scene에서 의미상 동등한 `calc(-4px + 50%)`도 16px로 처리한다. 계획 전 cascade 관측에서 Stylo는 두 author 표기를 모두 동일한 typed AST `Sum(Percentage(0.5), Negate(LengthPx(4.0)))`로 정규화했다. 따라서 원문 항 순서로 거부할 수 없고, 해당 canonical AST로 정규화되는 두 author 표기를 모두 허용한다. 허용 여부는 source string이 아니라 typed AST shape와 finite coefficient 검증으로 결정한다.

지원할 계산식 AST는 `Sum`의 직접 자식 두 개이며 canonical 순서는 `Percentage(p)` 다음 `Negate(LengthPx(l))`다. 두 값은 유한하고 0 이상이어야 한다. Stylo가 계산한 cascade snapshot과 direct `LayoutInput` 경계에서는 이 typed AST shape를 정확히 검사한다. CSS cascade는 관측된 두 표기 `calc(<percentage> - <length>)`와 `calc(-<length> + <percentage>)`를 같은 canonical AST로 정규화하므로 둘 다 지원 입력이다. 원문 순서가 계산 결과에 남는다고 가정하거나 source 문자열을 임의로 재파싱하지 않는다. 다른 AST shape는 fail-closed한다.

음수 결과는 오류로 바꾸지 않는다. Chrome 관측에서 `20% - 4px`가 definite 10px basis에서 `0px` used track으로 계산됐다. 0 하한은 `fit-content()`의 Grid track sizing 경계에만 적용한다. 공통 `LayoutCssMath::resolve`를 clamp해 margin 등 다른 signed CSS 계산 결과를 바꾸지 않는다. 비유한 연산 결과는 Ready snapshot으로 게시하지 않아야 한다. Grid item의 minimum contribution은 cap보다 클 수 있다. Chrome의 fixed-minimum 장면에서는 16px cap에도 첫 track이 50px이고 두 번째 track 시작은 x=50px다. 새 path가 이 기존 Grid track-sizing 규칙을 우회하지 않도록 한다.

그 밖의 제품 admission은 #1396의 exact profile과 같다.

- 한 Grid container에 calc track 하나만 허용하고 한 축에만 배치한다. cyclic column의 반대 축 `auto` row, cyclic row의 반대 축 fixed 20px column, definite 10px/40px column control은 기존처럼 유지한다.
- 기존 Root HTML container style, alignment, gap, edges, overflow, positioning, direct grid item·fixed-size content child·owner/revision 조건을 그대로 유지한다.
- projection과 layout public boundary 양쪽에서 owner, `grid-template-columns|rows` property, axis, exact AST와 finite coefficient를 재검증한다.
- `+`의 기존 지원은 regression으로 확인한다. direct typed AST 경계에서 canonical order가 아닌 항 순서, 추가·중복 항, `Negate(Percentage)`, 양의 길이 항, 중첩·곱셈·나눗셈·`min()`·`max()`·`clamp()`, 미등록 track·topology·child는 거부한다. CSS source order가 Stylo에서 canonical AST로 정규화되는 경우는 그 AST shape의 허용 여부를 따른다.

## Chrome 비교 모델과 판정 기준

기준은 Google Chrome `158.0.8127.108`, 실행 파일 SHA-256 `ba5c0957218608175ae9a97f6641b9ba6228cda4c32145e79b07a4a511ba3065`, macOS `26.5.1 arm64`, viewport `1280×633`, DPR 1이다. 원본 CSS와 hash, user agent, computed track, frame은 [사전 비교 기록](../spec/internal/evidence/c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md)에 있다.

| 장면 | Root size | expected used track | Item frame (root-relative) | content/second item |
|---|---:|---:|---:|---:|
| cyclic column `50% - 4px` | `50×20px` | column `21px` | `[0,0,21,20]` | content `[0,0,50,20]` |
| cyclic row `50% - 2px` | `20×40px` | row `18px` | `[0,0,20,18]` | content `[0,0,20,40]` |
| definite column `50% - 4px` | `40×20px` | column `16px` | `[0,0,16,20]` | content `[0,0,50,20]` |
| definite small `50% - 4px` | `10×20px` | column `1px` | `[0,0,1,20]` | content `[0,0,20,20]` |
| resolved zero `40% - 4px` | `10×20px` | column `0px` | `[0,0,0,20]` | content `[0,0,20,20]` |
| resolved negative `20% - 4px` | `10×20px` | column `0px` | `[0,0,0,20]` | content `[0,0,20,20]` |
| equivalent reversed-order alias `-4px + 50%` | `40×20px` | column `16px` | `[0,0,16,20]` | content `[0,0,50,20]` · canonical AST로 정규화되어 허용 |
| minimum floor `50% - 4px` | `40×20px` | columns `50px 10px` | first `[0,0,50,20]` | second `[50,0,10,20]` |

Product RuntimeSession의 일곱 accepted input cases는 Chrome의 typed used tracks와 root-relative item/content frames에 대해 각 좌표 축 `≤0.02 CSS px`여야 한다. 여기에는 6개 기본 geometry scene과 definite geometry를 재사용하는 reversed-order alias가 포함된다. Global page offset은 비교 대상에서 빼고 fixture geometry는 그대로 유지한다. cap이 0/음수인 장면도 CSS valid success로 처리해 `Ready`여야 한다. 다른 AST shape는 거부하고 typed property 진단을 검사한다. fixed-minimum floor는 독립 layout 회귀로 기존 값 보존을 확인한다.

## 구현 및 실행 순서

1. 계획 hash와 본 계획의 20개 검토를 고정한다. 계획 또는 oracle 입력을 바꾸면 계획 검토 20개를 새 hash에서 다시 한다.
2. 변경 cascade test에서 `fit-content(calc(50% - 4px))`와 `fit-content(calc(-4px + 50%))`가 canonical `Sum(Percentage, Negate(LengthPx))`로 정규화되는지 회귀 검사한다. 구현에서 원문 항 순서를 AST가 보존한다고 추정하지 않는다.
3. Chrome fixture의 여덟 oracle case를 구분해 둔다: 기본 geometry 여섯 scene, 같은 definite geometry를 재사용하는 equivalent reversed-order alias 하나, 기존 minimum-contribution floor 회귀 하나. 기존 `% + px` 회귀와 zero/negative valid scene도 명시하고 fixture hash와 browser version을 저장한다.
4. cascade incremental update가 두 author 표기를 같은 canonical `Sum(Percentage, Negate(LengthPx))`로 보존하고 이전 revision이 섞이지 않는지 cascade test로 확인한다. Source order가 AST만으로 구별되지 않는 사실과 두 표기 지원을 regression으로 고정한다.
5. style-to-layout과 direct `LayoutInput`에서 canonical 두 AST term, owner, property, axis 및 finite magnitude를 각각 검증한다. malformed AST, wrong owner/property/axis는 우회 경로 없이 fail-closed한다.
6. percent resolution 뒤 negative finite cap을 `fit-content()` Grid track sizing에서만 0px로 사용하는지와 arithmetic overflow/non-finite 결과가 `Ready` 또는 stale layout/render snapshot을 만들지 않는지 확인한다. 공통 CSS math resolver와 signed margin regression은 clamp 없이 유지한다. fixed-minimum contribution이 cap 아래로 잘리지 않는 회귀도 실행한다.
7. 기본 parsed RuntimeSession에서 일곱 accepted input cases의 typed track, root/item/content frame, revision key와 render snapshot을 Chrome 158과 대조한다. 두 author 표기가 같은 geometry를 내는지 확인하고 다른 AST shape를 거부한다. 같은 RuntimeSession에서 거부 revision 뒤 다음 valid revision 복구를 확인한다. minimum-contribution floor는 기존 독립 layout regression에서 검사한다.
8. `% + px` four-scene support, existing cyclic calc fixtures, ordinary Root HTML rejection, Grid minimum contribution 및 failure/recovery 회귀를 실행한다. 변경 crate focused tests, `cargo fmt --all -- --check`, 변경 범위 Clippy를 실행하고 넓은 suite의 baseline failure를 구분한다.
9. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 같은 app-owned fixture route의 일곱 accepted input cases와 invalid AST 거부·복구 case를 수집한다. Minimum-contribution floor는 독립 layout regression으로 기록한다. Surface pixel, compositor parity, physical device 또는 hardware GPU를 측정하지 않으면 미측정으로 남긴다. 기본/product artifact와 fixture-test positive control도 #1396의 opt-in 경계를 유지한다.
10. 실제 구현과 실행 로그를 대상으로 계획 검토와 다른 신규 20개 implementation/runtime 실패 관점을 기록한다. PR diff는 30개 관점으로 별도 검토하고, 결함은 수정 후 영향을 받는 관점을 다시 확인한다.
11. [공개 CSS 상태표](../spec/0008-css-compatibility.md), [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md), [공식 상태](../spec/STATUS.md), parent plan과 public roadmap을 실제 증거에 맞춰 동기화한다. C11.4/C11 checkbox, 공식 `78/214`, 내부 숫자 계약 `0.1.0`은 유지한다. Tailnet 미리보기만 동기화하고 GitHub Pages는 배포하지 않는다.

## 완료 판정

Chrome 158의 여섯 기본 geometry와 reversed-order alias 포함 일곱 accepted input cases, zero/negative resolved cap behavior, fixed-minimum floor, 기본 RuntimeSession의 failure recovery, 기존 `% + px` 회귀, Android/iOS app-route evidence, artifact boundary, focused tests/lint/format, 별도 implementation/runtime 검토 20개 및 PR diff 검토 30개가 모두 기록되어야 이 제한 slice를 완료로 적는다. simulator smoke는 surface-pixel parity가 아니며, 이 slice 역시 전체 CSS Grid·WPT·C11.4 또는 C11 완료를 뜻하지 않는다.
