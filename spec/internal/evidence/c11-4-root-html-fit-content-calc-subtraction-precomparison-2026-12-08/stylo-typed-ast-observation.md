# `fit-content(calc())` Stylo typed-AST 관측

## 기준과 재현

- 제품 source 기준: `6b40dd22cd59692b1c29a5e429d98e990497ccff` (`origin/main`, 계획 PR #1397 병합 뒤)
- 확인 경로: `crates/spinon-style/src/stylo_dom/cascade/incremental/grid.rs`의 `track_length_percentage()` → `computed_grid_calc()` → `dimensions::computed_math()`
- 테스트 harness: `compute_runtime_block_flex_grid_track_sizing_cascade_with_stylesheets()`와 Root HTML `fit-content()` track
- 실행 명령: `cargo test --locked -p spinon-style --lib stylo_dom::cascade::runtime_grid_tests::fit_content_calc_subtraction::fit_content_calc_subtraction_preserves_typed_term_order`
- 명령 결과: 1 test 실행. 첫 입력 `calc(50% - 4px)`는 예상 canonical term order를 만족했다. 두 번째 입력 `calc(-4px + 50%)`는 의도적으로 넣은 “AST 순서가 달라야 한다” assertion에서 실패했다.
- 변환 코드 hash: `dimensions.rs` `ab6676750be2b1e759e5539f9f54c42e277f0762ca09f7afcaa0ce822d737ec5`; `grid.rs` `7ea03d6c0e8027d398f1cf4f7602d10149565aaa4551e628abc4a2d75a620a66`

## 실제 관측

Reversed source order 입력도 cascade snapshot에서 `ComputedCssGridTrackSize::FitContent(ComputedCssGridTrackLengthPercentage::Calc(ComputedCssMath::Sum(...)))`로 전달됐다. 실패 assertion이 출력한 실제 term은 다음과 같다.

```text
calc(-4px + 50%): unexpected computed term order [Percentage(0.5), Negate(LengthPx(4.0))]
```

따라서 이 cascade 경계에서 두 source 표현을 AST 순서로 구분할 수 없다. `Sum(Percentage(0.5), Negate(LengthPx(4.0)))`로 정규화되는 두 표기를 지원 입력으로 두고, source text를 기준으로 거부하지 않는다. 계획 수정 후 feature test에서는 두 author 표기가 모두 같은 canonical typed AST를 내는 것을 양성 assertion으로 고정한다. 이 관측은 style/cascade 결과만 다루며 Grid layout·RuntimeSession·앱 route 동작의 증거는 아니다.

## 계획과 구현 경계

직접 `LayoutInput` 경계는 canonical AST shape를 별도로 검증한다. 그 외 AST 모양, 계수 오류, 잘못된 owner/property/axis는 기존 fail-closed 경계에서 거부한다. 이 파일은 계획의 source-syntax 경계를 바로잡는 근거이며 기능 구현이나 제품 지원 선언이 아니다.
