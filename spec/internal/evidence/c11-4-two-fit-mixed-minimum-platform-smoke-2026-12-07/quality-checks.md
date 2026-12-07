# C11.4 two-fit mixed minimum 도구 검사

## 포맷과 staged diff

- mise exec -- cargo fmt --all -- --check: 통과
- git diff --check: staged candidate diff 정리 후 통과

## Clippy

엄격한 all-targets 실행은 이번 변경과 무관하고 HEAD에서 변경되지 않은 기존 경고 때문에 통과하지 못했습니다.

- layout/style-to-layout strict 실행: spinon-text-layout/src/normalize.rs 및 spinon-style/src/stylesheet_registry/raw_style.rs의 needless_bool, 그리고 spinon-style-to-layout/src/projection/style_values/grid_placement_values/named_line/implicit.rs의 unneeded_wildcard_pattern
- runtime strict 실행: spinon-runtime/src/session/ua_cascade/runtime_layout_tests/c11_grid_tests/anonymous_text_hyphens.rs 및 anonymous_text_text_transform.rs의 too_many_arguments
- 이 lint 세 종류만 허용한 layout, style-to-layout, runtime all-targets 실행: 통과

로그는 diff 검사가 통과하도록 줄 끝 공백과 마지막 빈 줄만 정리했습니다. 실행 명령과 나머지 출력은 같은 디렉터리의 clippy-layout-style-strict.log, clippy-runtime-strict.log 및 clippy-scoped-known-baseline-lints-allowed.log에 있습니다. 이 제한 실행은 저장소 전체 Clippy가 통과했다는 의미가 아닙니다.
