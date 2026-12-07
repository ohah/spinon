#!/usr/bin/env bash
set -euo pipefail

apk="${1:?APK 경로를 지정해야 합니다}"
[[ -f "$apk" ]] || { echo "APK 파일이 없습니다: $apk" >&2; exit 2; }
temp="$(mktemp -d)"
trap 'find -P "$temp" -mindepth 1 -depth -delete; rmdir "$temp"' EXIT
strings_file="$temp/artifact-strings.txt"
: > "$strings_file"
while IFS= read -r entry; do
    case "$entry" in
        *.dex|lib/*/*.so) unzip -p "$apk" "$entry" | strings >> "$strings_file" ;;
    esac
done < <(unzip -Z1 "$apk")
markers=(
    nativeVerifyC114FitContentCalcRecovery
    spinon_c114_fit_content_calc_recovery
    C114FitContentCalcRecoveryFixture
    SPINON_C114_FIT_CONTENT_CALC_RECOVERY
    'C11.4 Root HTML fit-content(calc()) 복구'
    root_html_fit_content_calc_recovery
)
printf 'apk='; shasum -a 256 "$apk"
for marker in "${markers[@]}"; do
    if grep -F -- "$marker" "$strings_file" >/dev/null; then
        printf 'FAIL unexpected marker=%s\n' "$marker" >&2
        exit 1
    fi
    printf 'PASS absent=%s\n' "$marker"
done
printf 'result=pass\n'
printf 'boundary=Android debug product APK with C04 fixture-test disabled; this is not a release artifact claim\n'
