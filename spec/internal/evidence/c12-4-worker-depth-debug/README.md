# 개발 빌드에서 CSS 작업 스레드의 깊이 확인

2026-12-20 · macOS 26.5.1 arm64 · rustc 1.100.0 · Taffy 0.15.0 · [비교 조건](../../../../plan/c12-4-worker-depth-debug.md) · [실행 기록 발췌](host.log)

## 재현과 변경

`5c0b906f5`에서 개발 빌드가 제외하던 깊이 1,024의 블록 검사를 별도로 실행하자 `spinon-css-cascade`가 스택 초과로 프로세스를 종료했다. 테스트 진입 스레드에 `RUST_MIN_STACK=33554432`를 주어도 [CSS 작업 스레드](../../../../crates/spinon-runtime/src/session/ua_cascade.rs)는 8 MiB를 직접 요청한다. 같은 입력은 릴리스 빌드에서 통과했다.

기준 소스에 `cargo --config 'profile.dev.package.spinon-layout.opt-level=1' test --locked -p spinon-runtime --lib -- --include-ignored runtime_layout_tests::depth_tests`를 적용하자 기존 두 검사가 통과했다. 이 설정을 [워크스페이스](../../../../Cargo.toml)에 반영했다. Cargo의 테스트 빌드 기록에서 `spinon-layout`은 최적화 수준 1, `taffy`와 `spinon-runtime`은 0이다. 세 패키지 모두 디버그 단언과 산술 오버플로 검사가 켜져 있다. 최적화된 코드에서는 디버거의 한 줄씩 실행과 지역 변수 관찰이 달라질 수 있다.

macOS arm64 테스트 실행 파일에서 `nm -n`으로 `CalcLayoutTree`용 함수를 찾고 `xcrun llvm-objdump --disassemble`로 진입부의 스택 포인터 감소량을 대조했다. `compute_inner`는 4,496바이트에서 1,936바이트로, `compute_block_layout`은 1,552바이트에서 576바이트로 줄었다. `perform_final_layout_on_in_flow_children`은 변경 뒤 별도 심벌을 찾지 못해 비교에서 뺐다. 함수 진입부 수치만으로 스레드의 최대 사용량이나 잔여 스택을 계산할 수 없다.

## 확인한 동작

[런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/depth_tests.rs)는 `HostDocument`에서 시작한다. 깊이 1,024의 블록·Flex·고정 트랙 Grid 각각에서 스타일 수, 배치와 그리기 상자 전체의 순서·ID·좌표·크기가 일치했다. 블록의 1,025번째 노드를 거부한 뒤 이전 성공 결과가 남지 않았다. 초과한 하위 트리를 떼면 같은 스레드가 변경된 문서와 렌더 트리의 리비전으로 남은 두 노드를 처리했다. [직접 배치 검사](../../../../crates/spinon-layout/src/depth_tests.rs)에서는 1,025개를 얕게 둔 트리가 통과했다.

다음 명령은 저장소 루트에서 한 번에 하나씩 실행한다. 깊이 검사는 기본 테스트에 포함된다.

```sh
unset RUST_MIN_STACK
export CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 RAYON_NUM_THREADS=1
cargo test --locked -p spinon-runtime --lib -- runtime_layout_tests::depth_tests
cargo test --locked --release -p spinon-runtime --lib -- runtime_layout_tests::depth_tests root_html_block_borders
cargo test --locked -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test --lib -- runtime_layout_tests::depth_tests
cargo test --locked -p spinon-layout --lib
cargo test --locked -p spinon-style-to-render --lib
RUST_MIN_STACK=33554432 cargo test --locked -p spinon-style-to-render --lib -- --ignored host_document_to_paint_snapshot_handles_a_1024_node_stacking_graph
cargo test --locked -p spinon-runtime --lib --message-format=json -- --skip root_html_grid_fit_content_auto_rows::
```

개발 빌드의 런타임 검사 361개를 통과했다. 이 수에는 깊이 검사 4개가 포함된다. Grid 자동 행의 조합 검사 73개와 별도 릴리스 벤치마크 2개는 제외했다. 릴리스의 깊이·테두리 검사 11개, Grid 검증 기능을 켠 개발 빌드의 깊이 검사 4개, 배치 검사 613개가 통과했다. 그리기 변환은 기본 118개와 별도 32 MiB 테스트 스레드의 직접 호출 1개가 통과했다.

## 적용 범위

이 결과는 워크스페이스 기본 설정의 호스트 표본에 한정한다. [초기 HTML 파서](../../../../crates/spinon-runtime/src/root_html.rs)의 깊이 제한 256은 유지한다. Android와 iOS의 앱 빌드 스크립트는 Rust 라이브러리를 `--release`로 빌드하며 이번에 앱을 재실행하지 않았다. 다른 컴파일러·프로필, 임의의 CSS 조합, 기기별 최대 스택 사용량과 동시 세션 메모리 비용은 추가 확인이 필요하다.
