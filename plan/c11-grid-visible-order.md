# C11.1 Grid 항목의 보이는 순서와 크기 제약

## 관측과 대조 방법

2026-12-20에 `spinon-style-to-layout`의 호스트 검사에서 암시적 행 10,000개를 사용하는 두 사례가 오래 걸렸다. 첫 번째 사례 실행 중 macOS `sample`에서 [Grid 검사](../crates/spinon-layout/src/grid.rs)의 형제 순회와 숨김 여부 조회를 확인했다. 이 지점에서는 각 항목의 최소·최대 너비와 높이를 검사할 때마다 전체 형제 중 보이는 개수와 현재 순번을 다시 찾는다. 부모마다 이미 같은 필터를 적용해 만든 목록이 있다.

- [입력 HTML](../tests/fixtures/css/c11/grid-visible-order.html)을 Chrome 159에서 360×260 CSS px, DPR 1로 열었다. [Chrome 관측](../spec/internal/evidence/c11-grid-visible-order-2026-12-20/chrome.json)은 숨긴 형제를 제거하기 전후 세 행의 높이가 10, 28, 6이며 마지막 항목의 상단이 38임을 보여 준다. `getComputedStyle`의 `gridTemplateRows`와 `getBoundingClientRect`의 세로 위치 및 높이를 비교한다. 숨긴 형제를 DOM에서 제거한 후 두 프레임을 기다려 다시 측정하며, 보이는 항목의 정수 좌표는 정확히 같아야 한다. 검증 대상은 Grid 자식의 순서다. 호스트에는 `display:contents`를 거치지 않고 동등한 직접 자식 목록을 전달한다.
- 기존 검사에 숨긴 형제를 맨 앞·중간·끝에 추가한다. 보이는 항목이 세 개일 때 가운데 항목에 허용한 `min-height:28px`를 마지막 항목에 지정하면 기존의 제한된 계약대로 거부해야 한다. 이 거부 조건은 Chrome의 지원 범위와 별개다.
- 숨김 여부를 적용한 목록에서의 순번을 사용한다. 배치에서 별도로 제외하는 절대 위치 항목을 건너뛴 이후의 카운터와 혼동하지 않는다. 없는 자식과 중복 자식이 Grid 검사보다 먼저 거부되는지 확인한다.
- 동일한 호스트의 Rust 디버그 테스트를 한 스레드에서 순차 실행한다. 기본 10,000행 검사에서 마지막 상단은 10,060, 내용에 맞춰 크기를 정한 열과 결합하면 10,109다. 10,001행은 두 경우 모두 `grid-auto-rows` 오류여야 한다. 방향 고정 검증 기능을 켠 상태에서 같은 501개 레이아웃 검사의 실행 시간을 비교한다. 빌드 시간과 모바일 성능은 포함하지 않는다.

## 진행

- [x] Chrome에서 형제를 숨긴 상태와 제거한 상태를 비교했다.
- [x] [기존 입력과 새 회귀 검사](../crates/spinon-layout/src/grid_root_html_fit_content_auto_rows_tests.rs)의 결과를 유지하면서 항목별 형제 탐색을 제거했다.

## 구현과 확인 결과

[Grid 검사](../crates/spinon-layout/src/grid.rs)는 부모가 이미 만든 보이는 자식 목록에서 순번과 길이를 읽는다. 각 항목의 크기 속성 네 개를 검사할 때마다 형제 목록을 처음부터 다시 읽던 부분을 없앴다. 절대 위치 항목은 기존과 같이 순번에 포함하며, 실제 배치에 참여하는 항목 수는 따로 센다. [트리 검증](../crates/spinon-layout/src/lib.rs)에서 없는 자식과 중복 자식은 먼저 거부한다.

숨긴 형제 셋을 추가해도 보이는 항목의 상단과 높이는 Chrome과 일치했다. 마지막 항목에 최소 높이 28px를 지정하면 개별 제약을 검사하기 전에 컨테이너가 `UnsupportedGridContainerStyle`을 반환했다. 기존 구현에서도 이 오류가 발생하는 것을 확인했다. [기본 행 경계](../crates/spinon-style-to-layout/src/c11_1_root_html_intrinsic_auto_rows_text_tests/track_limit.rs)와 [열 크기를 함께 계산하는 경우](../crates/spinon-style-to-layout/src/c11_1_root_html_intrinsic_auto_rows_text_tests/combined_multiple_text.rs) 모두 10,000행의 마지막 좌표와 10,001행의 거부 조건을 유지했다. [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md)의 지원 범위는 그대로다.

### 호스트 실행 시간

Apple M4 Max, macOS 26.5.1, Rust 1.100.0의 디버그 빌드에서 측정했다. 변경 전 기준은 `c6cfe0ec0`이며 변경 후에는 `e1e783f9e`에 이 문서와 함께 반영한 수정을 적용했다. 두 기준 커밋에서 측정에 쓰인 Rust 크레이트의 코드는 같다.

| spinon-style-to-layout | 통과 | 테스트 실행 시간 |
| --- | ---: | ---: |
| 변경 전 | 501 | 344.12초 |
| 변경 후 | 501 | 14.81초 |
| 변경 후 재실행 | 501 | 14.72초 |

[실행 로그와 호출 경로 발췌](../spec/internal/evidence/c11-grid-visible-order-2026-12-20/host.log)에 각 실행에서 같은 순서로 통과한 501개 검사 결과의 지문을 남겼다. 시간은 Rust 테스트 도구가 기록한 이 크레이트 전체의 경과 시간이다. 변경 전 한 번, 변경 후 두 번 실행했으며 변경 전에는 실행 중 일부 구간의 호출 경로도 수집했다. 빌드 시간은 제외했다. 이 결과로 개별 레이아웃 호출의 지연이나 모바일 프레임 속도를 추정할 수 없다.

```sh
export CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 RUST_MIN_STACK=33554432
mise exec -- cargo test --locked -p spinon-style-to-layout -p spinon-style-to-render -p spinon-render --features c12-5-sticky-fixture-test --lib -- --include-ignored
mise exec -- cargo test --locked -p spinon-layout --lib -- --include-ignored
mise exec -- cargo test --locked -p spinon-layout --features c11-4-grid-track-sizing-fixture-test --lib -- --include-ignored
```
