# C11.4 · one-fit mixed fallback 필요할 때만 계산

**상태:** 계획 검토 통과 · 이번 제한된 내부 최적화 구현과 검증 완료.
**공식 상태:** C11.4/C11 미완료 · `78/214` · 내부 계약 `0.1.0` 유지

## 목적

one-fit mixed-minimum 경로는 phase replay 결과가 target total 및 Taffy 최종 track과 맞는지 확인하기 전에 generic residual fallback을 계산한다. 대부분의 입력에서 선택되는 것은 phase replay다. PR #1410 뒤 고정한 현재 소스 행렬은 120,960/120,960 scene으로 통과했으나 fixture 전용 fallback 진단 192건이 모두 같은 `Nearest`, `leftover=1`, 빈 후보와 같은 raw row vector를 출력했다. 이 진단의 산술 조건과 실행 범위는 [현재 소스 재검증 근거](../spec/internal/evidence/c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09/README.md)에 고정했다.

목표는 phase replay가 이미 유효할 때 불필요한 fallback 계산을 건너뛰되, replay가 유효하지 않을 때 기존 fallback·실패·복구 동작을 그대로 유지하는 것이다. 적합성 결과, 지원 입력 또는 공개 API 범위는 넓히지 않는다.

## 구현 전 비교 모델

- 기준 소스: `origin/main`의 `a73b22094a1900af88127d4efbf1cd62e80c7385`와 현재 one-fit mixed-minimum RuntimeSession 행렬 결과.
- 독립 기준: evidence에 hash가 고정된 Chrome 157 observation. 구현은 이미 통과한 전체 one-fit matrix의 결과를 바꾸지 않아야 한다.
- 재현 경로: `crates/spinon-layout/src/grid/root_html_fit_content_auto_rows/repeated_text/track_trace/rounding.rs`의 `one_fit_mixed_minimum` branch에서 replay와 generic fallback을 선택하는 코드.
- 관찰 기준: replay match 여부와 fallback 호출 횟수, 최종 row LayoutUnit·Taffy track match, fixture trace 값, 기존 진단 발생 여부를 분리해 확인한다.
- 192개 기존 메시지는 fixture feature에서만 출력된다. `Nearest`의 row 후보 조건은 per-row 반올림 증가량 `0.0104167px`가 기존 `0.01px` 허용치보다 커 후보가 비는 것이다. 전체합은 1 LayoutUnit을 요구한다. 이 산술 설명만으로 최종 선택 경로를 단정하지 않고, 코드 선택 흐름과 회귀 검증을 확인한다.

## 범위와 불변 조건

1. replay가 target total 및 final track 조건을 만족하고 fixture capture가 꺼진 경우 generic fallback closure를 호출하지 않는다.
2. replay가 조건을 만족하지 않으면 기존처럼 fallback을 한 번 계산하고 같은 match 기준으로만 채택한다. fallback이 없거나 맞지 않으면 기존 fail-closed 결과를 유지한다.
3. fixture capture가 켜진 경우 replay가 맞더라도 fallback trace를 보존하기 위해 기존 진단 계산을 수행한다. 따라서 선택 경로에 영향을 주지 않는 관측 가능성을 유지한다.
4. `fallback_units` trace는 실제 계산을 수행한 경우에만 결과를 담는다. capture가 꺼진 성공 replay에서는 `None`이 정상이며 이를 “fallback 실패”로 해석하지 않는다.
5. `Nearest` 허용치, LayoutUnit 합산·정렬, fit-content 상한, phase replay 및 fallback 선택 우선순위는 변경하지 않는다. fixture 진단을 단순히 숨기거나 완화하지 않는다.
6. 변경 파일은 track-trace fallback 선택 책임과 그 단위 검증으로 한정한다. 공개 CSS/DOM/JS API, FFI, 문서 버전 및 제품 지원 표는 바꾸지 않는다.

## 검증 계획

- 작은 순수 helper 또는 동등한 격리 경계로 다음을 검사한다: replay 성공/capture off는 closure 0회, replay 실패는 closure 1회, replay 성공/capture on은 closure 1회. closure 반환값이 `Some`과 `None`인 경계도 확인한다.
- fixture feature on/off에서 변경 모듈이 컴파일되는지 확인한다. fixture 진단·trace가 capture 요청 시 유지되는지 확인한다.
- one-fit mixed 선택자와 해당 192개 진단이 발생한 기준 matrix를 재실행할 수 있으면 같은 Chrome 분모·toolchain·test profile로 비교한다. 재실행이 현실적으로 불가하면 선택 경계 단위 검증, 저장된 baseline matrix, 변경의 정확한 영향 한계를 분리 기록한다.
- one-fit legacy, mixed positive, atomic rejection·same-session recovery와 인접 RuntimeSession 회귀를 선택자별로 실행한다. 필터 선택 건수와 실제 test 실행 건수를 기록한다.
- 변경 crate의 Clippy, `cargo fmt --all -- --check`를 실행하고 baseline 실패와 변경 실패를 분리한다.
- 최종 main 반영 전 구현/runtime 실패 관점 20개와 PR diff 관점 30개를 이 계획 검토와 별도로 수행한다. C11.4 체크와 공식 완료 수를 바꾸지 않는다.

## 미포함

Residual rounding 알고리즘의 수치 정책 변경, GridSet 동률 순서 판정, 다른 fit-count profile, Android/iOS app·GPU pixel·WPT·실기기 검증 및 전체 CSS Grid 완료 선언은 이 작업에서 다루지 않는다.
