#!/bin/sh
# 깨끗한 체크아웃에서는 먼저 bun install --frozen-lockfile --ignore-scripts를 실행한다.
set -eu
cd "$(dirname "$0")/../.."

check_version() {
    expected=$(sed -n "s/^$1 = \"\\([^\"]*\\)\"$/\\1/p" mise.toml)
    if [ -z "$expected" ] || [ "$expected" != "$2" ]; then
        printf '%s 버전 오류. 기대한 값 %s, 감지한 값 %s\n' "$1" "$expected" "$2" >&2
        exit 1
    fi
    printf '%s %s\n' "$1" "$expected"
}

check_version node "$(node -p process.versions.node)"
check_version bun "$(bun --version)"
rust=$(rustc --version)
rust=${rust#rustc }
check_version rust "${rust%% *}"

printf '\n코어 문서 수명, 스타일, 그래프와 로컬 OTA 설치·복구 검사\n'
cargo test --locked -p spinon-core -p spinon-style -p spinon-graph -p spinon-ota \
    --features spinon-ota/local-publisher

printf '\n문서, 모듈 등록, 입력, 프레임워크와 개발용 OTA 회귀 검사\n'
bun run test:js
node --test packages/platform/test/*.test.mjs packages/react/test/*.test.mjs \
    packages/cli/test/module-contract.test.mjs \
    packages/cli/test/touch.test.mjs packages/cli/test/ota-*.test.mjs packages/cli/test/publisher.test.mjs

printf '\n기존 모바일·웹 기록의 재현 및 엄격 판정 비교\n'
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs
printf '\n저장소 회귀 검사를 마쳤습니다. 새 기기 실행과 출시 적합성 판정은 별도입니다.\n'
