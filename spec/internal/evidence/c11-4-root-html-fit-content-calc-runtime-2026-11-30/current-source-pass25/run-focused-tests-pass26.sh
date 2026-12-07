#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../../../../.." && pwd)"
out="$(cd "$(dirname "$0")" && pwd)"
cd "$root"
run() {
  local name="$1"
  local expected_test="$2"
  shift 2
  local log="$out/pass26-$name.log"
  if "$@" >"$log" 2>&1; then
    if [[ "$expected_test" != "-" ]] && ! grep -Fq "$expected_test ... ok" "$log"; then
      echo "FAIL $name (the required test did not appear as passed: $expected_test)"
      cat "$log"
      exit 1
    fi
    echo "PASS $name"
    tail -n 4 "$log"
  else
    local status=$?
    echo "FAIL $name (exit $status)"
    cat "$log"
    exit "$status"
  fi
}
run layout-fit-content-calc 'grid::root_html_fit_content_calc::tests::rejects_negative_nested_nonfinite_and_extra_calc_terms' cargo test -p spinon-layout fit_content_calc -- --nocapture
run layout-intrinsic-calc-item 'grid_placement::root_html_one_axis_placement::tests::intrinsic_calc_item_rejects_nonblock_and_positioned_content' cargo test -p spinon-layout intrinsic_calc_item -- --nocapture
run projection-fit-content-calc 'projection::style_values::grid_values::root_html_fit_content_calc_tests::rejects_negative_calc_and_grid_neighbors' cargo test -p spinon-style-to-layout root_html_fit_content_calc -- --nocapture
run projection-axis-property 'projection::style_values::grid_values::root_html_fit_content_calc_tests::reports_the_axis_that_contains_fit_content_calc' cargo test -p spinon-style-to-layout reports_the_axis_that_contains_fit_content_calc -- --nocapture
run style-fit-content-calc 'stylo_dom::cascade::snapshot::computed_css_math::tests::root_html_fit_content_calc_requires_two_direct_nonnegative_terms' cargo test -p spinon-style root_html_fit_content_calc -- --nocapture
run runtime-chrome-geometry 'session::tests::root_html_grid_cyclic_fit_content_calc::parsed_root_html_cyclic_fit_content_calc_matches_chrome_geometry' cargo test -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test parsed_root_html_cyclic_fit_content_calc_matches_chrome_geometry -- --nocapture
run runtime-profile-negative 'session::ua_cascade::tests::runtime_layout_tests::c11_grid_tests::fit_content_calc_profile_scope::fit_content_calc_remains_rejected_outside_root_html_profile' cargo test -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test fit_content_calc_remains_rejected_outside_root_html_profile -- --nocapture
run fmt - cargo fmt --all -- --check
run diff-check - git diff --check
