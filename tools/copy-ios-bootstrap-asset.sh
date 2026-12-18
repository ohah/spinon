#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
resource_dir="${1:?Xcode 리소스 디렉터리가 필요합니다}"
source="$repo_root/build/spinon/bootstrap/app.js"
root_document_source="$repo_root/build/spinon/bootstrap/index.html"
root_app_source="$repo_root/build/spinon/bootstrap/root-app.js"
fixture_source="$repo_root/build/spinon/bootstrap/s03-lifecycle-probe.js"
c111_auto_repeat_zero_minimum_fixture_source="$repo_root/tests/fixtures/css/c11/root-html-grid-auto-repeat-zero-min-runtime.html"
c111_auto_repeat_percentage_minimum_fixture_source="$repo_root/tests/fixtures/css/c11/root-html-grid-auto-repeat-percentage-min-runtime.html"
root_html_minmax_calc_minimum_fixture_source="$repo_root/build/spinon/bootstrap/root-html-grid-minmax-calc-minimum-runtime.html"
root_html_minmax_calc_subtraction_fixture_source="$repo_root/tests/fixtures/css/c11/root-html-grid-minmax-calc-subtraction-runtime.html"
if [[ ! -f "$source" || ! -f "$root_document_source" || ! -f "$root_app_source" ]]; then
  echo "Bun 번들이 없습니다. bun run bundle:bootstrap을 먼저 실행하세요." >&2
  exit 1
fi
mkdir -p "$resource_dir"
cp "$source" "$resource_dir/app.js"
cp "$root_document_source" "$resource_dir/index.html"
cp "$root_app_source" "$resource_dir/root-app.js"
if [[ -f "$fixture_source" ]]; then
  cp "$fixture_source" "$resource_dir/s03-lifecycle-probe.js"
else
  rm -f "$resource_dir/s03-lifecycle-probe.js"
fi
root_html_asset_fixture="$repo_root/build/spinon/bootstrap/c04-12-root-html-asset.html"
if [[ "${SPINON_ENABLE_C04_12_ROOT_HTML_FIXTURE_TEST:-0}" == "1" && -f "$root_html_asset_fixture" ]]; then
  cp "$root_html_asset_fixture" "$resource_dir/c04-12-root-html-asset.html"
else
  rm -f "$resource_dir/c04-12-root-html-asset.html"
fi
if [[ "${SPINON_ENABLE_C11_1_ROOT_HTML_AUTO_REPEAT_ZERO_MIN_FIXTURE_TEST:-0}" == "1" ]]; then
  if [[ ! -f "$c111_auto_repeat_zero_minimum_fixture_source" ]]; then
    echo "C11.1 Root HTML auto-repeat fixture source가 없습니다: $c111_auto_repeat_zero_minimum_fixture_source" >&2
    exit 1
  fi
  cp "$c111_auto_repeat_zero_minimum_fixture_source" \
    "$resource_dir/root-html-grid-auto-repeat-zero-min-runtime.html"
  if [[ ! -f "$c111_auto_repeat_percentage_minimum_fixture_source" ]]; then
    echo "C11.1 Root HTML percentage auto-repeat fixture source가 없습니다: $c111_auto_repeat_percentage_minimum_fixture_source" >&2
    exit 1
  fi
  cp "$c111_auto_repeat_percentage_minimum_fixture_source" \
    "$resource_dir/root-html-grid-auto-repeat-percentage-min-runtime.html"
else
  rm -f "$resource_dir/root-html-grid-auto-repeat-zero-min-runtime.html"
  rm -f "$resource_dir/root-html-grid-auto-repeat-percentage-min-runtime.html"
fi
if [[ "${SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST:-0}" == "1" \
      && -f "$root_html_minmax_calc_minimum_fixture_source" ]]; then
  cp "$root_html_minmax_calc_minimum_fixture_source" \
    "$resource_dir/root-html-grid-minmax-calc-minimum-runtime.html"
else
  rm -f "$resource_dir/root-html-grid-minmax-calc-minimum-runtime.html"
fi
if [[ "${SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST:-0}" == "1" ]]; then
  if [[ ! -f "$root_html_minmax_calc_subtraction_fixture_source" ]]; then
    echo "C11.4 minmax(calc()) 뺄셈 fixture 파일이 없습니다: $root_html_minmax_calc_subtraction_fixture_source" >&2
    exit 1
  fi
  expected_sha256="bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf"
  actual_sha256="$(shasum -a 256 "$root_html_minmax_calc_subtraction_fixture_source" | awk '{print $1}')"
  if [[ "$actual_sha256" != "$expected_sha256" ]]; then
    echo "C11.4 minmax(calc()) 뺄셈 fixture SHA-256이 다릅니다: $actual_sha256" >&2
    exit 1
  fi
  cp "$root_html_minmax_calc_subtraction_fixture_source" \
    "$resource_dir/root-html-grid-minmax-calc-subtraction-runtime.html"
else
  rm -f "$resource_dir/root-html-grid-minmax-calc-subtraction-runtime.html"
fi
