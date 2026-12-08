# C11.4 · parsed Root HTML `fit-content(calc(px - %))` 제한 구현 계획

**상태:** 제한 구현 slice PR [#1401](https://github.com/ohah/spinon/pull/1401)이 `2026-12-08T03:01:54Z` Rebase and merge됐고 merge SHA는 `2889eae70440f0a36e05b142376be51868b3155f`다. Chrome 158의 8개 고정 장면과 Stylo canonical typed AST를 사전 관찰했고, 구현·runtime·PR 변경분 검토를 각각 기록했다. 병합 후 상태 계획 변경은 [별도 계획 검토](./c11-4-root-html-fit-content-calc-length-minus-percentage-plan-review-pass05-20.md)에서 다룬다. cascade부터 RuntimeSession, Android/iOS Simulator fixture route, 기본·fixture 활성 산출물 경계를 확인했다. PR checks rollup은 비어 있어 CI 통과로 세지 않는다. 이 상태는 CSS 일반 지원이나 C11.4/C11 완료가 아니다.

- **상위 순서:** [C11.4 Grid track sizing 순차 계획](./c11-4-grid-track-sizing.md)
- **직전 slice:** `% - px` 제한 구현 PR [#1399](https://github.com/ohah/spinon/pull/1399), merge SHA `0e51985153e0279f7ea1b8e405cccb9a6a7c2d18`
- **Chrome 비교:** [고정 oracle 8개·독립 기대값·환경·화면](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-precomparison-2026-12-08/README.md)
- **CSS Grid 표준:** [CSS Grid Layout Level 2 §7.2](https://www.w3.org/TR/css-grid-2/#track-sizing-functions), [§11.5](https://www.w3.org/TR/css-grid-2/#algo-track-sizing)
- **계약 기준:** [CSS 지원표](../spec/0008-css-compatibility.md), [내부 Grid 계약 0059](../spec/internal/0059-c11-grid-layout.md), 공식 [상태 대장](../spec/STATUS.md)

## 목표와 비목표

기존 C11.4 `Root HTML fit-content(calc())` 제한 입력에 `fit-content(calc(<length> - <percentage>))` canonical typed AST 한 모양을 추가한다. 기존 `% + px`와 `% - px` profile, exact Root HTML topology, cascade → style-to-layout → `LayoutInput` → Taffy → RuntimeSession 경계를 보존한다.

이 작업은 임의 `calc()` 지원, 일반 HTML/CSS admission, `minmax()`·`grid-auto-*` 계산식, 복수 calc track, 새 DOM API, 전체 CSS Grid, WPT 적합성 또는 C11.4/C11 완료가 아니다.

## 입력과 정확한 AST 계약

Stylo cascade를 실제 실행해 두 author 표기가 같은 typed value로 정규화됨을 확인했다.

```text
calc(20px - 20%)  → Sum([Percentage(-0.2), LengthPx(20.0)])
calc(-20% + 20px) → Sum([Percentage(-0.2), LengthPx(20.0)])
```

따라서 입력 허용은 source 문자열이 아니라 다음 direct `LayoutCssMath` shape로 결정한다.

```text
Sum([Percentage(p), LengthPx(l)])
```

- `p`는 유한하고 `p <= 0`; `l`은 유한하고 `l >= 0`이어야 한다. `-0.0`은 0과 같은 비율 값으로 취급한다.
- 두 author 표기가 cascade에서 같은 AST로 유지되는지 regression으로 고정한다. AST가 다르면 source spelling을 추측하거나 새 shape를 임의 허용하지 않고 계획을 수정해 두 계획 review를 다시 한다.
- `% - px`의 `Sum([Percentage(p >= 0), Negate(LengthPx(l >= 0))])`와 이 shape를 혼동하지 않는다. `Negate(Percentage)`, 음수 `LengthPx`, 추가·중첩 항, `Product`, `Invert`, `Min`, `Max`, `Clamp`는 이 slice에서 거부한다.
- 계수는 `is_finite`와 부호를 각각 확인한다. 덧셈 결과를 미리 제한된 `f32`로 만들어 overflow를 숨기지 않으며, 기존 `LayoutCssMath::resolve`의 수식 자원 한도·레이아웃 값 경계를 사용한다.

Chrome CSSOM은 `calc(20px - 20%)`를 `calc(-20% + 20px)`로 표시하며 두 입력의 used track도 같다. 구현은 source 문자열을 다시 parse하지 않는다.

## 허용되는 Root HTML shape

`% - px` 계획의 exact topology를 그대로 유지하고, 새 AST branch만 추가한다.

- Grid 축 하나에 `fit-content(calc(...))` track 하나만 둔다. calc columns + auto rows intrinsic shape 또는 calc가 한 축에 있고 반대 축이 고정 20px인 기존 definite shape만 허용한다.
- auto rows/columns, row flow, no repeat, no template areas, empty line names 등 기존 validator 조건을 그대로 적용한다.
- root의 width·height·box model·overflow·alignment·positioning, direct item 및 고정 크기 content child 조건도 바꾸지 않는다.
- 계산식은 `grid-template-columns` 또는 `grid-template-rows` 소유 node·property와 연결돼야 한다. Owner/property/axis가 바뀌거나 누락되면 projection 및 layout 경계에서 각각 fail-closed한다.
- 별도 `fixed-min-floor` control은 두 item이 있어 기본 single-item RuntimeSession profile로 admission하지 않는다. 독립 layout regression에서만 20px cap보다 큰 50px minimum contribution이 보존되는지 확인한다.

## 비교 모델과 기대값

독립 기대값은 fit-content track sizing 식 `max(minimum, min(limit, max-content))`에 fixture의 수치 기여를 넣어 계산한다. 첫 7 scene은 item minimum contribution 0이다. `fixed-min-floor`의 첫 item minimum contribution은 50px다. CSS Grid 표준은 fit-content 인자를 track의 성장 제한으로 사용하고, base size보다 작아진 growth limit는 base size까지 올리도록 규정한다.

| Chrome scene | Percentage basis | 계산된 limit | expected used track | root-relative geometry |
|---|---:|---:|---:|---|
| `cyclic-column` | intrinsic inline 50px | `20 - 0.20×50 = 10px` | column `10px` | root `50×20`; item `10×20`; child `50×20` |
| `cyclic-row` | intrinsic block 40px | `40 - 0.50×40 = 20px` | row `20px` | root `20×40`; item `20×20`; child `20×40` |
| `definite-column` | 40px | `50 - 0.25×40 = 40px` | column `40px` | root `40×20`; item `40×20`; child `50×20` |
| `definite-small` | 10px | `10 - 0.50×10 = 5px` | column `5px` | root `10×20`; item `5×20`; child `20×20` |
| `zero-cap` | 10px | `5 - 0.50×10 = 0px` | column `0px` | root `10×20`; item `0×20`; child `20×20` |
| `negative-cap` | 10px | `2 - 0.50×10 = -3px` | column `0px` | root `10×20`; item `0×20`; child `20×20` |
| `reversed-term-order` | 40px | `50 - 0.25×40 = 40px` | column `40px` | root `40×20`; item `40×20`; child `50×20` |
| `fixed-min-floor` control | 40px | `30 - 0.25×40 = 20px` | columns `50px 10px` | first item `x=0,w=50`; second `x=50,w=10` |

Chrome 158.0.8127.108 observation의 typed used track 및 root-relative item/content frame와 기본 RuntimeSession 결과를 대조한다. 각 numeric coordinate는 `0.02 CSS px` 이내다. Oracle의 8행은 기본 accepted geometry 6개, alias 1개, 독립 fixed-minimum control 1개로 나눈다. RuntimeSession accepted denominator는 7이며 floor control을 여기에 더하지 않는다.

0·음수 limit 장면은 CSS 선언 및 layout 성공으로 처리하고 used track 0px를 확인한다. 음수 보정은 해당 Grid sizing 경계에서만 일어나야 한다. 공유 CSS math resolver나 signed `margin` 같은 다른 property의 결과를 바꾸지 않는다.

## 구현과 검증 순서

1. 최초 구현 전에 이 문서와 부모 C11.4 순차 계획의 해시를 고정하고 별도의 20관점 계획 검토를 마쳤다. 계획의 범위·계약·검증 순서·상태가 바뀔 때마다 새 해시를 고정해 각 변경 계획별 20관점 검토를 남긴다. 계획·fixture·oracle 또는 지원 경계를 바꾸면 바뀐 해시부터 해당 계획 검토를 새로 한다.
2. cascade regression에서 두 author 표기가 모두 `Sum([Percentage(negative), LengthPx(nonnegative)])`로 정규화되는지 확인한다. 임시 probe는 이미 제거했으며 제품 테스트만 계획에 맞춰 추가한다.
3. Style projection과 direct `LayoutInput` 경계가 정확한 canonical AST, 유한 계수, owner/node, Grid property와 axis를 검사하는지 테스트한다. 동일 계수의 reversed term order가 canonicalize되지 않는 경우 fail-closed하고 계획을 수정한다.
4. layout test에서 definite/cyclic column·row basis, 0/음수 used limit, fixed-minimum floor를 독립적으로 확인한다. 공통 수식 resolver, CSS nonnegative property censor 및 기존 `% + px`, `% - px` 동작 회귀를 검사한다.
5. 기본 parsed `RuntimeSession`의 7 accepted scene에서 computed typed AST, used track, root/item/content frames, cascade/layout/render revision key와 paint bounds를 Chrome oracle에 대조한다. 8번째 floor control은 기존 독립 layout regression으로 유지한다.
6. 같은 RuntimeSession에서 잘못된 owner/property/axis 또는 다른 AST revision의 거부가 이전 화면·revision을 보존하고, 다음 valid revision이 복구되는지 확인한다. 일반 Root HTML 밖의 calc admission도 계속 거부한다.
7. 관련 focused Rust test, `cargo fmt --all -- --check`, 변경 범위 Clippy를 실행한다. 광범위 기존 실패와 CI check 부재를 제품 실패 또는 성공으로 바꾸어 말하지 않는다.
8. Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 opt-in V8 fixture app route의 7 scene과 invalid-revision recovery를 각각 실행하고, 설치 source hash·layout trace·draw/present를 기록한다. 기본/product artifact와 fixture-test positive control의 payload·symbol 경계도 검사한다.
9. AVD/Simulator 화면은 visual smoke로 표시한다. PixelCopy, iOS Metal surface readback, compositor 이후 exact pixel, 실기기, hardware GPU를 실제 측정하지 않으면 해당 칸을 미측정으로 둔다.
10. 구현 코드·RuntimeSession·앱 결과를 계획 review와 다른 새 20개 실패 관점으로 검토한다. 발견한 문제를 수정하면 영향받은 관점을 다시 검토한다. PR 제출 전 실제 diff에 별도 30관점 검토를 한다.
11. 구현 PR에서 [CSS 지원표](../spec/0008-css-compatibility.md), [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md), [상태 대장](../spec/STATUS.md), 부모 C11.4 계획과 Tailnet roadmap을 실행 근거에 맞춰 동기화한다. GitHub Pages는 배포하지 않는다.

## 현재 구현 상태 · 2026-12-08

- Cascade가 두 source spelling을 관찰된 `Sum([Percentage(negative), LengthPx(nonnegative)])` AST로 정규화하는 regression, projection·layout의 exact AST allowlist, 7개 신규 scene 및 직전 7개 regression scene을 확인했다.
- 기본 RuntimeSession에서 14개 scene의 typed track·root/item/content frame과 같은 세션 invalid revision 거부 후 복구를 확인했다. fixed-minimum 50px control은 single-item author admission 밖의 독립 layout regression으로 둔다.
- Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator opt-in route에서 7개 후보와 7개 선행 회귀 장면이 같은 RuntimeSession에서 통과했다. 화면은 simulator smoke이며 GPU surface readback이 아니다.
- Android DEX·JNI `.so`·Rust `.a`, iOS Simulator executable·Rust `.a`를 fixture 활성/비활성으로 각각 빌드했다. 활성 artifact에서 verifier·payload가 발견되고 비활성 artifact에서는 검사 marker가 없었다. 상세 해시와 build log는 [artifact 경계 근거](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/artifact-boundary/README.md)에 둔다.
- focused Rust tests와 rustfmt는 통과했다. strict scoped Clippy는 변경하지 않은 기존 lint에서 실패하며, 해당 lint를 명령 수준에서 제외한 scoped 실행에서는 변경 크레이트가 통과했다. 실행 로그와 정확한 예외는 [runtime evidence](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/README.md)에 기록한다.
- 코드·런타임 실패 관점 검토 기록은 구현 diff SHA-256 `ed22fb34585192f6e009ee88977d53ab620b83f4f36a08d5d21fedf6c75d1054`를 대상으로 한다([검토 기록](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/implementation-runtime-review-20.md)). 별도 PR diff 검토는 [변경분 검토와 판정](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/pr-diff-review-30.md)에 기록했다.

- PR [#1401](https://github.com/ohah/spinon/pull/1401)의 79개 경로 변경분은 별도 검토에서 blocker가 없었고 Rebase and merge됐다. [PR 변경분 검토](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/pr-diff-review-30.md)와 [병합된 실행 근거](../spec/internal/evidence/c11-4-root-html-fit-content-calc-length-minus-percentage-runtime-2026-12-08/README.md)를 참조한다.

## 완료 판정

Chrome 8-case comparison, Stylo canonical AST, RuntimeSession 7-scene frame/track/revision results, separate floor control, same-session failure/recovery, 기존 calc 회귀, Android·iOS Simulator opt-in route, artifact boundary, focused tests/lint/format 결과와 분리된 계획·구현/runtime·PR diff 검토 증거를 기록했고 PR #1401을 병합했다. 이 제한 slice는 C11.4/C11 전체 완료가 아니며 공식 `78/214`, 상위 checkbox 미완료 및 내부 계약 숫자 `0.1.0`을 유지한다.
