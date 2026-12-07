#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../../../../.." && pwd)"
out="$(cd "$(dirname "$0")" && pwd)/source-manifest.txt"
cd "$root"

paths=(
  crates/spinon-ffi/include/spinon_ffi.h
  crates/spinon-ffi/src/runtime_gpu.rs
  crates/spinon-ffi/src/runtime_gpu/ffi/fixtures/c11_4.rs
  crates/spinon-ffi/src/runtime_gpu/fixtures/c11_4.rs
  crates/spinon-ffi/src/runtime_gpu/fixtures/c11_4/trace_report.rs
  crates/spinon-ffi/src/runtime_gpu/fixtures/c11_4/root_html_fit_content_calc_recovery.rs
  crates/spinon-layout/src/grid.rs
  crates/spinon-layout/src/grid/root_html_fit_content_calc.rs
  crates/spinon-layout/src/grid/root_html_fit_content_calc_tests.rs
  crates/spinon-layout/src/grid_placement/root_html_one_axis_placement.rs
  crates/spinon-layout/src/grid_placement/root_html_one_axis_placement/item.rs
  crates/spinon-layout/src/grid_placement/root_html_one_axis_placement_tests.rs
  crates/spinon-runtime/src/session/tests.rs
  crates/spinon-runtime/src/session/tests/root_html_grid_cyclic_fit_content_calc.rs
  crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/c11_grid_tests.rs
  crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/c11_grid_tests/fit_content_calc_profile_scope.rs
  crates/spinon-style-to-layout/src/projection.rs
  crates/spinon-style-to-layout/src/projection/style_values.rs
  crates/spinon-style-to-layout/src/projection/style_values/root_html_fit_content_calc.rs
  crates/spinon-style-to-layout/src/projection/style_values/grid_values.rs
  crates/spinon-style-to-layout/src/projection/style_values/grid_values/root_html_fit_content_calc_tests.rs
  crates/spinon-style/src/stylo_dom/cascade/incremental/grid.rs
  crates/spinon-style/src/stylo_dom/cascade/snapshot.rs
  crates/spinon-style/src/stylo_dom/cascade/snapshot/computed_css_math.rs
  platforms/android/app/build.gradle.kts
  platforms/android/app/src/main/cpp/spinon_jni.cc
  platforms/android/app/src/main/java/dev/spinon/bootstrap/MainActivity.java
  platforms/android/app/src/c11_4_fit_content_calc_fixture_test/java/dev/spinon/bootstrap/C114FitContentCalcRecoveryFixture.java
  platforms/ios/Sources/AppDelegate.swift
  platforms/ios/Sources/SpinonRunner.h
  platforms/ios/Sources/SpinonRunner.mm
  tests/fixtures/css/c11/root-html-cyclic-fit-content-calc-runtime.html
)

{
  printf 'base_head=%s\n' "$(git rev-parse HEAD)"
  printf 'source_tree=working tree source before documentation-only synchronization\n'
  for path in "${paths[@]}"; do
    [[ -f "$path" ]] || { echo "source manifest 경로가 없습니다: $path" >&2; exit 2; }
    shasum -a 256 "$path"
  done
} > "$out"
