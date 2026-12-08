# `fit-content(calc(px - %))` Stylo typed-AST 관측

## 입력과 경로

- 기준 source: `2723be2a83b38dc1afc0dd2978aa2c413dd75b8d` (`origin/main`, C11.4 `% - px` 구현 시점). 관측 중 제품 코드는 변경하지 않았다.
- 경로: `compute_runtime_block_flex_grid_track_sizing_cascade_with_stylesheets()` → Grid track `LengthPercentage::Calc` → `computed_grid_calc()` → `dimensions::computed_math()`.
- 두 author 표기: `calc(20px - 20%)`, `calc(-20% + 20px)`.
- raw output: [probe 로그](./stylo-typed-ast-observation.log).

## 실제 결과

두 선언은 같은 AST를 냈다.

```text
calc(20px - 20%): FitContent(Calc(Sum([Percentage(-0.2), LengthPx(20.0)])))
calc(-20% + 20px): FitContent(Calc(Sum([Percentage(-0.2), LengthPx(20.0)])))
```

따라서 source spelling에서 operand 순서를 추정하거나 다시 parse하지 않는다. 이 candidate의 typed-shape 검증은 `[Percentage(p), LengthPx(l)]`, finite `p <= 0`, finite `l >= 0`에 한정한다. `% - px` profile의 `[Percentage(p), Negate(LengthPx(l))]`과는 별도의 AST branch다.

첫 command는 잘못된 test path selector를 써 0 tests를 실행했다. 바로잡은 경로에서 정확히 1 test가 실행되어 통과했다. 임시 probe test는 확인 직후 삭제했고 해당 source는 `origin/main`과 같음을 확인했다. 이 로그는 cascade 관찰이지 layout이나 app 실행 결과가 아니다.
