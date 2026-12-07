#!/usr/bin/env bash
set -euo pipefail

app="${1:?iOS app bundle 경로를 지정해야 합니다}"
mode="${2:?검사 모드 positive 또는 negative를 지정해야 합니다}"
[[ -d "$app" ]] || { echo "앱 번들이 없습니다: $app" >&2; exit 2; }
[[ "$mode" == positive || "$mode" == negative ]] || {
  echo "검사 모드는 positive 또는 negative여야 합니다" >&2
  exit 2
}

temp="$(mktemp -d)"
trap 'find -P "$temp" -mindepth 1 -depth -delete; rmdir "$temp"' EXIT
strings_file="$temp/artifact-strings.txt"
: > "$strings_file"
while IFS= read -r -d '' file; do
  strings -a "$file" >> "$strings_file" 2>/dev/null || true
done < <(find -P "$app" -type f -print0)

markers=(
  root_html_fit_content_calc_recovery=pass
  --spinon-c114-fit-content-calc-recovery
  SPINON_C114_FIT_CONTENT_CALC_RECOVERY
  same_runtime_session=1
)

printf 'bundle=%s\n' "$app"
printf 'executable='; shasum -a 256 "$app/SpinonBootstrap"
for marker in "${markers[@]}"; do
  if grep -F -- "$marker" "$strings_file" >/dev/null; then
    if [[ "$mode" == positive ]]; then
      printf 'PASS present=%s\n' "$marker"
    else
      printf 'FAIL unexpected=%s\n' "$marker" >&2
      exit 1
    fi
  elif [[ "$mode" == negative ]]; then
    printf 'PASS absent=%s\n' "$marker"
  else
    printf 'FAIL missing=%s\n' "$marker" >&2
    exit 1
  fi
done
printf 'result=pass\n'
printf 'boundary=Debug iOS Simulator app bundle only; this is not a Release IPA claim\n'
