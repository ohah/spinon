#!/bin/sh
# 일치하는 테스트가 없어도 Cargo는 성공하므로 핵심 조회의 실행 결과를 확인한다.
set -eu

if output=$(cargo test --locked -p spinon-runtime --lib -- --format pretty host::document::); then
    printf '%s\n' "$output"
else
    status=$?
    printf '%s\n' "$output" >&2
    exit "$status"
fi

probe=host::document::selection_tests::active_input_query_follows_validated_focus_even_without_selection_motion
if ! printf '%s\n' "$output" | grep -Fx "test $probe ... ok" >/dev/null; then
    printf '%s\n' '활성 입력 조회 테스트의 성공 기록이 없습니다.' >&2
    exit 1
fi
