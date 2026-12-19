# C12.4 가시성과 C19.2 투명도 그룹의 경계

[보완 계획](../../../../plan/c12-4-opacity-profile-boundary.md)과 [구현 전 검토](../../../../plan/c12-4-opacity-profile-boundary-review.md)에 따른 로컬 검사 결과다. 실행 범위는 macOS arm64 작업 폴더다. 이 기록으로 C12.4 전체를 완료 처리하지 않는다.

## 원인과 수정

쌓임 프로필은 투명도 그룹을 거부하고, 그룹 합성은 C19.2가 맡는다. 기존 WGPU 테스트가 C19.2를 대상으로 삼으면서도 일반 쌓임 프로필을 호출했다. 숨긴 요소가 있을 때만 투명도를 거부하도록 바꾸면 WGPU 테스트는 통과하지만, 고정 행렬의 숨긴 요소 없는 정적 부모도 허용하게 된다.

계산된 값 검사에서 C12.4의 `opacity < 1`을 거부한다. WGPU 테스트가 같은 문서로 먼저 C12.4 오류를 검사하고 C19.2 전용 경로의 두 픽셀을 측정하도록 변경했다. 행렬 입력과 기대값은 바꾸지 않았다.

## 실행한 검토

| 순서 | 반례 또는 실패 경로 | 관측 |
| --- | --- | --- |
| 1 | 계산된 투명도 누락이 기본값으로 대체됨 | `missing_opacity_is_not_treated_as_opaque`에서 루트에 대한 누락 오류를 확인했다. |
| 2 | inline 값이 무시됨 | 정적 부모의 계산값을 직접 읽어 0, 0.5, 0.999, 1과 각각 대조했다. |
| 3 | 작성자 CSS 대상이 잘못됨 | 부모 ID 한 개를 지정한 규칙이 같은 네 값으로 계산되고 불투명도 오류가 그 부모를 지목했다. |
| 4 | 표시된 자식에서 그룹을 잘못 허용함 | 두 입력 경로 모두 부모 값 0, 0.5, 0.999에서 거부했다. |
| 5 | 숨긴 자식에서 다른 오류로 우연히 통과함 | 두 경로 모두 1 미만일 때 부모의 opacity 오류를 확인했다. |
| 6 | opacity 1에서 표시된 자식이 누락됨 | 40×40 프레임과 페인트 상자를 확인했다. |
| 7 | opacity 1에서 숨긴 자식의 프레임이 없어짐 | 두 경로 모두 40×40 프레임은 유지되고 페인트 상자는 제외됐다. |
| 8 | 숨긴 자식이 입력을 가로챔 | (30,30)에서 표시된 경우 자식, 숨긴 경우 부모를 선택했다. |
| 9 | 형제와 절대 위치 자식이 있는 실제 반례가 빠짐 | 고정 JSON에서 해당 장면의 스타일과 부모 관계를 읽어 정적 부모의 opacity 거부를 검증했다. 렌더러 수준의 재현이다. |
| 10 | GPU 테스트가 C12.4 입력을 우회함 | 동일 snapshot을 먼저 RuntimeBlockFlexStackingV1으로 계산하고 그룹 노드의 거부를 확인했다. |
| 11 | C19.2가 계속 다른 프로필을 호출함 | 실제 계산 결과의 프로필이 C19BoxPaintOpacityV1인지 단언한 뒤 렌더링했다. |
| 12 | 그룹 단독 픽셀이 달라짐 | WGPU (10,10)에서 기존 [16,89,165,255]와 일치했다. |
| 13 | 겹치는 자식에 투명도를 중복 적용함 | WGPU (45,10)에서 기존 [143,121,38,255]와 일치했다. |
| 14 | 중첩 그룹과 투명도 0의 입력 처리 퇴행 | runtime_opacity의 중첩 합성·알파·영 투명도 입력 검사와 클립·쌓임 순서 검사가 통과했다. |
| 15 | C13 가시성 범위 확장 | overflow, scroll gesture의 변수 거부 검사와 overflow 프로필의 hidden 거부가 통과했다. |
| 16 | C19.2에서 변수 가시성이 허용됨 | 실제 계산 경로에서 var 함수의 대소문자 8가지 모두 해당 노드의 visibility 오류를 반환했다. |
| 17 | 빈 문서 또는 다른 루트에서 실패함 | 빈 문서, 복수 루트 거부, 외부 네임스페이스 루트의 HTML div, inline 변수의 계산 경로 4건이 통과했다. |
| 18 | 깊은 트리에서 검사가 중단됨 | 별도 32 MiB 테스트 스택으로 1,024노드 검사를 실행해 통과했다. 기본 스택 보장은 제외한다. |
| 19 | 게시 도중 무효화된 프레임이 표시됨 | WGPU의 제출 이후 게이트 4건과 FFI의 무효화·복원·대기 검사가 통과했다. |
| 20 | 비교기가 과거 실패 자료를 통과시킴 | 아래 두 25/26 실행을 거부하고 두 26/26 실행을 수용했다. 잘못된 거부 진단과 숨긴 요소의 페인트 포함을 주입한 비교기 검사도 통과했다. |

## 범위와 재현

Rust 1.100.0과 Node 24.20.0을 사용했다. Rust는 `cargo test --frozen -j 1`과 `RUST_TEST_THREADS=1`로 순차 실행했다. 중복된 단일 테스트 재실행은 합산하지 않았다.

- `-p spinon-style-to-render -p spinon-render-wgpu`에서 142개 통과. 기본 제외 1건은 `RUST_MIN_STACK=33554432`로 `-p spinon-style-to-render --lib stacking::deep_graph_tests::host_document_to_paint_snapshot_handles_a_1024_node_stacking_graph -- --exact --ignored`를 실행해 통과했다.
- `-p spinon-runtime --lib c124_` 4개와 `-p spinon-runtime --features c19-2-box-paint-opacity-fixture-test --lib c19_runtime_profile_rejects_inline_visibility_variables_at_calculation_route` 1개 통과.
- `-p spinon-style --lib visibility` 10개, `-p spinon-ffi --features c04-runtime-gpu-fixture-test runtime_gpu::tests:: --lib` 13개 통과. FFI에서 V8 앱이 필요한 3개는 제외됐다. 별도 C11.4 계측 함수에 미사용 경고 4개가 있었다.
- `cargo fmt --all -- --check`와 두 렌더링 패키지에 대한 `cargo clippy --frozen -j 1 -p spinon-style-to-render -p spinon-render-wgpu --all-targets --no-deps -- -D warnings`가 통과했다. 전체 워크스페이스 Clippy 판정은 포함하지 않는다.
- `node --test --test-concurrency=1 tools/css-reference/c12-4-{android-surface-pixels,ios-metal-surface-pixels,runtime-matrix,runtime-matrix-comparator}.test.mjs` 20개 통과.

기존 자료의 재검사는 `tools/css-reference/compare-c12-4-runtime-matrix.mjs`로 수행했다. Android `20261218T190044Z`와 iOS `20261218T095427816Z-720bf7b6`는 기대대로 실패했다. Android `20261219T071100Z-pass12`와 iOS `20261219T071155800Z-09ce15ee`는 각각 지원 22·거부 4·프레임 66개·최대 오차 0 CSS px를 기록했다. 이 네 자료는 모두 수정 전 실행이다.

이 검토 이후의 Android와 iOS 빌드, 26장면 행렬, 표면 표본과 동일 호스트 복구는 [모바일 실행 기록](mobile-verification-2026-12-20.md)에 분리했다. FFI의 제외된 3건과 배포는 이 검토의 통과 범위에 포함하지 않는다.

## 변경한 소스의 SHA-256

| 파일 | SHA-256 |
| --- | --- |
| `crates/spinon-style-to-render/src/stacking.rs` | `e1334f8247b01a58a3c3a5b43cee5a478ee3e0db478e689c1af7618526aa6ebb` |
| `crates/spinon-style-to-render/src/stacking/tests/c12_4_visibility_hidden_profiles.rs` | `05b22a23e9102e2ebbc0e2af7f838607fe25ba94aedb0444ff601e10cd94c79a` |
| `crates/spinon-render-wgpu/tests/runtime_stacking.rs` | `674a89fc4d4e46326dda8ca34f689d430258aabbbebf602e185319ad74181897` |
