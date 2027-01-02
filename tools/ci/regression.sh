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

# 한 번 실행할 때는 증분 캐시를 남기지 않는다. 호출자가 선택한 값은 유지한다.
export CARGO_INCREMENTAL=${CARGO_INCREMENTAL:-0}

printf '\n코어 문서 수명, 스타일, 그래프와 로컬 OTA 설치·복구 검사\n'
cargo test --locked -p spinon-core -p spinon-style -p spinon-graph -p spinon-ota \
    --features spinon-ota/local-publisher

printf '\n런타임 문서의 회수, 편집기 입력과 포커스 검사\n'
sh tools/ci/runtime-document.sh
cargo test --locked -p spinon-runtime --lib --features cli-document-style session::modules::styles::tests::
cargo test --locked -p spinon-ffi --lib --features ota-preview runtime_gpu::ffi::embedded::tests::
node tools/css-reference/verify-filtered-position.mjs
background=spec/internal/evidence/c02-background-png-2026-12-30
node tools/css-reference/compare-graph-background.mjs "$background/chrome.json" "$background/render.txt" "$background/runtime.txt" | cmp - "$background/comparison.json"

printf '\n문서, 모듈 등록, 입력, 프레임워크와 개발용 OTA 회귀 검사\n'
bun run test:js
# 브라우저 명령 모형이 여는 자식 프로세스는 OTA 전송 기한을 재는 검사와 겹치지 않게 한다.
node --test packages/cli/test/record-close.test.mjs packages/cli/test/input-close.test.mjs \
    packages/cli/test/example-close.test.mjs packages/cli/test/blank-close.test.mjs \
    packages/cli/test/local-web-close.test.mjs packages/cli/test/guard-close.test.mjs \
    packages/cli/test/rules-close.test.mjs packages/renderer/fixture/close.test.mjs \
    spikes/js-compat/browser-close.test.mjs tools/css-reference/agent-close.test.mjs \
    tools/css-reference/pinned-close.test.mjs
# 기한을 검사하는 수신 시험은 다른 도구 빌드와 겹치지 않게 한다. 나머지 OTA 검사도 한 번씩 실행한다.
node --test --test-concurrency=1 packages/cli/test/ota-download-*.test.mjs
set --
for file in packages/cli/test/ota-*.test.mjs; do
    case "$file" in
        packages/cli/test/ota-download-*.test.mjs) continue ;;
    esac
    set -- "$@" "$file"
done
node --test packages/platform/test/*.test.mjs packages/react/test/*.test.mjs packages/router/test/*.test.mjs \
    packages/vue/test/document.test.mjs packages/svelte/test/document.test.mjs \
    packages/cli/test/transition-events.test.mjs \
    packages/cli/test/web-touch.test.mjs packages/cli/test/refresh.test.mjs packages/cli/test/hot-close.test.mjs packages/cli/test/dev-interrupt.test.mjs \
    packages/cli/test/graph-import.test.mjs packages/cli/test/graph-font.test.mjs \
    packages/cli/test/graph-background.test.mjs packages/cli/test/graph-style-assets.test.mjs \
    packages/cli/test/graph-style-folders.test.mjs packages/cli/test/graph-feature-entries.test.mjs \
    packages/cli/test/graph-project-imports.test.mjs packages/cli/test/graph-png-address.test.mjs \
    packages/cli/test/css-classes.test.mjs packages/cli/test/css-compose-files.test.mjs \
    packages/cli/test/script-styles.test.mjs packages/cli/test/deferred-styles.test.mjs packages/cli/test/plugins.test.mjs \
    packages/cli/test/module-contract.test.mjs packages/cli/test/volume-paths.test.mjs \
    packages/cli/test/touch.test.mjs packages/cli/test/custom-event.test.mjs packages/cli/test/resize-batches.test.mjs "$@" packages/cli/test/publisher.test.mjs

printf '\n기존 모바일·웹 기록의 재현 및 엄격 판정 비교\n'
node --test packages/docs/rust-inventory.test.mjs packages/cli/test/recorded-host.test.mjs
node --test packages/cli/test/rspack.test.mjs packages/cli/test/rspack-vue-order.test.mjs
node packages/cli/scripts/vue-order/verify.mjs spec/internal/evidence/x03-vue-module-order-2026-12-30
node --test tools/ci/devices.test.mjs tools/ci/recovery.test.mjs tools/ci/runtime-document.test.mjs tools/conformance/check.test.mjs packages/cli/test/presentation.test.mjs
node tools/conformance/check.mjs
node tools/css-reference/s08/font-default.mjs --verify spec/internal/evidence/s08-font-default-2026-12-29/observation.json
node tools/css-reference/s08/standard-font.mjs spec/internal/evidence/s08-standard-font-2026-12-29 --verify
node spikes/js-compat/check-ota-commit.mjs spec/internal/evidence/d04-state-commit-2026-12-30
node packages/cli/scripts/verify-mobile-styles.mjs spec/internal/evidence/c02-mobile-lazy-css-2026-12-30
node packages/cli/scripts/verify-mobile-styles.mjs spec/internal/evidence/c02-feature-entries-2026-12-30 features
node packages/cli/scripts/project-graph/verify.mjs spec/internal/evidence/c02-project-graph-2026-12-30
node packages/cli/scripts/png-address/verify.mjs spec/internal/evidence/c02-png-address-2026-12-30
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-asset-paths-2026-12-30
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-style-folders-2026-12-30 folders
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-feature-entries-2026-12-30 features
node packages/cli/scripts/verify-ota-limit.mjs spec/internal/evidence/d04-preview-limit-2026-12-29
node packages/cli/scripts/verify-ota-staging.mjs spec/internal/evidence/d04-staging-limit-2026-12-30
node tools/ci/devices.mjs --verify-recovery spec/internal/evidence/d06-recovery-run-2026-12-31
node packages/cli/scripts/keyboard/verify.mjs spec/internal/evidence/u06-keyboard-2026-12-29
node packages/cli/scripts/keyboard/verify.mjs --enter spec/internal/evidence/u06-enter-key-2026-12-29
node packages/cli/scripts/keyboard/verify.mjs --field spec/internal/evidence/u06-keyboard-screen-2026-12-29
node packages/cli/scripts/keyboard/screen.mjs spec/internal/evidence/u06-keyboard-screen-2026-12-29
node packages/cli/scripts/keyboard/screen-controls.mjs spec/internal/evidence/u06-keyboard-screen-2026-12-29
node packages/cli/scripts/composition/verify.mjs spec/internal/evidence/u06-composition-end-2026-12-29
node packages/cli/scripts/selection/verify.mjs spec/internal/evidence/u06-selection-2026-12-29
node packages/cli/scripts/composition/verify.mjs spec/internal/evidence/u06-selection-2026-12-29/composition
node packages/cli/scripts/readonly/verify.mjs spec/internal/evidence/u06-readonly-2026-12-30
node packages/cli/scripts/input-range/verify.mjs spec/internal/evidence/u06-input-range-2026-12-30
node packages/cli/scripts/selection-read/verify.mjs spec/internal/evidence/u06-selection-read-2026-12-30
node packages/cli/scripts/editor-input/verify.mjs spec/internal/evidence/j12-editor-input-2026-12-30
node packages/cli/scripts/selection-events/verify.mjs spec/internal/evidence/u06-selection-events-2026-12-30
node packages/cli/scripts/composition/verify.mjs spec/internal/evidence/u06-readonly-2026-12-30/composition --current
node packages/cli/scripts/verify-import-font.mjs spec/internal/evidence/c02-import-font-2026-12-29
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c29-computed-display-2026-12-29 displays
node packages/cli/scripts/burst/motion/verify.mjs spec/internal/evidence/s08-android-batched-motion-2026-12-31
node packages/cli/scripts/burst/ios-pending/verify.mjs spec/internal/evidence/s08-ios-pending-taps-2026-12-31
node packages/cli/scripts/burst/cancel/verify.mjs spec/internal/evidence/s08-ios-cancel-2026-12-29
node packages/cli/scripts/burst/cancel/verify.mjs --android spec/internal/evidence/s08-android-cancel-2026-12-29
node packages/cli/scripts/burst/cancel/verify.mjs --android spec/internal/evidence/s08-android-cancel-2026-12-29/repeat
node packages/cli/scripts/burst/replace/verify.mjs spec/internal/evidence/s08-replaced-frame-2026-12-29
node packages/cli/scripts/burst/replace/verify.mjs spec/internal/evidence/e05-tap-reasons-2026-12-29 --reasons
node packages/cli/scripts/burst/replace/verify.mjs spec/internal/evidence/e05-tap-reasons-2026-12-29 --gap-test
node packages/cli/scripts/burst/replace/window.mjs spec/internal/evidence/e05-tap-window-2026-12-30
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-document-nodes-2026-12-29 owners
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-document-names-2026-12-29 names
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-aria-reflection-2026-12-29 aria
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-namespace-2026-12-29 namespaces
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-element-names-2026-12-29 localnames
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-create-element-ns-2026-12-29 htmlns
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j10-attribute-namespace-2026-12-29 attrspace
image_size_dir=spec/internal/evidence/r01-image-dimensions-2026-12-31
node packages/cli/scripts/check-html.mjs "$image_size_dir/record" --verify
image_box_dir=spec/internal/evidence/r01-image-boxes-2026-12-31
node packages/cli/scripts/dom/verify-image-boxes.mjs "$image_box_dir"
node packages/cli/scripts/verify-dom.mjs "$image_box_dir" imageboxes
for kind in imagedimensions layout; do
  node packages/cli/scripts/verify-dom.mjs "$image_box_dir/$kind" "$kind"
done
node packages/cli/scripts/verify-dom.mjs "$image_size_dir" imagedimensions
node packages/cli/scripts/dom/verify-image-dimensions.mjs "$image_size_dir"
for kind in layout clone groupfields; do
  node packages/cli/scripts/verify-dom.mjs "$image_size_dir/$kind" "$kind"
done
group_fields_dir=spec/internal/evidence/c29-group-fields-2026-12-31
node packages/cli/scripts/verify-dom.mjs "$group_fields_dir" groupfields
node tools/css-reference/cssom-sheets/verify-group-fields.mjs "$group_fields_dir"
for kind in elementmedia constructed nestedrules rulestyle inline; do
  node packages/cli/scripts/verify-dom.mjs "$group_fields_dir/$kind" "$kind"
done
element_media_dir=spec/internal/evidence/c29-element-media-2026-12-31
node packages/cli/scripts/verify-dom.mjs "$element_media_dir" elementmedia
node tools/css-reference/cssom-sheets/verify-element-media.mjs "$element_media_dir"
for kind in constructed nestedrules rulestyle ruleedit sheets inline clone; do
  node packages/cli/scripts/verify-dom.mjs "$element_media_dir/$kind" "$kind"
done
constructed_dir=spec/internal/evidence/c29-constructed-sheets-2026-12-31
node packages/cli/scripts/verify-dom.mjs "$constructed_dir" constructed
node tools/css-reference/cssom-sheets/verify-constructed.mjs "$constructed_dir"
for kind in nestedrules rulestyle ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$constructed_dir/$kind" "$kind"
done
nested_dir=spec/internal/evidence/c29-nested-rules-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$nested_dir" nestedrules
node tools/css-reference/cssom-sheets/verify-nested.mjs "$nested_dir"
for kind in rulestyle ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$nested_dir/$kind" "$kind"
done
declaration_dir=spec/internal/evidence/c29-rule-declaration-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$declaration_dir" rulestyle
node tools/css-reference/cssom-sheets/verify-declaration.mjs "$declaration_dir"
for kind in ruleedit sheets inline indices; do
  node packages/cli/scripts/verify-dom.mjs "$declaration_dir/$kind" "$kind"
done
edit_dir=spec/internal/evidence/c29-rule-edit-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$edit_dir" ruleedit
node tools/css-reference/cssom-sheets/verify-edit.mjs "$edit_dir"
for kind in sheets inline indices clone; do
  node packages/cli/scripts/verify-dom.mjs "$edit_dir/$kind" "$kind"
done
sheets_dir=spec/internal/evidence/c29-stylesheet-list-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$sheets_dir" sheets
node tools/css-reference/cssom-sheets/verify.mjs "$sheets_dir"
for kind in inline indices clone; do
  node packages/cli/scripts/verify-dom.mjs "$sheets_dir/$kind" "$kind"
done
family_dir=spec/internal/evidence/c29-font-family-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$family_dir" families
node packages/cli/scripts/dom/verify-families.mjs "$family_dir"
for kind in inline indices keywords; do
  node packages/cli/scripts/verify-dom.mjs "$family_dir/$kind" "$kind"
done
attr_dir=spec/internal/evidence/j10-attribute-names-2026-12-30
node packages/cli/scripts/verify-dom.mjs "$attr_dir" attrnames
node packages/cli/scripts/dom/verify-attribute-names.mjs "$attr_dir"
for kind in attributes attrspace dataset clone; do
  node packages/cli/scripts/verify-dom.mjs "$attr_dir/$kind" "$kind"
done
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c21-grid-lines-2026-12-29 containerline
node packages/cli/scripts/dom/verify-grid-lines.mjs --verify spec/internal/evidence/c21-grid-lines-2026-12-29/lines.json
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c21-grid-repeat-2026-12-29 containerrepeat
node packages/cli/scripts/dom/verify-grid-repeat.mjs --verify spec/internal/evidence/c21-grid-repeat-2026-12-29/repeated.json
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c21-grid-auto-tracks-2026-12-29 containerimplicit
node packages/cli/scripts/dom/verify-grid-implicit.mjs --verify spec/internal/evidence/c21-grid-auto-tracks-2026-12-29/implicit.json
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-observer-options-2026-12-29 precision
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-custom-event-2026-12-29 custom
node packages/cli/scripts/labelled-by/verify.mjs spec/internal/evidence/u08-labelled-by-2026-12-30
node packages/cli/scripts/check-frameworks.mjs spec/internal/evidence/x16-frameworks-2026-12-28 --verify
node packages/cli/scripts/check-frameworks.mjs spec/internal/evidence/x03-frameworks-2026-12-28 --verify rspack
node packages/cli/scripts/check-html.mjs spec/internal/evidence/j18-frameworks-2026-12-28/react --verify
node packages/cli/scripts/check-frameworks.mjs spec/internal/evidence/j18-frameworks-2026-12-28/vite --verify
node packages/cli/scripts/check-frameworks.mjs spec/internal/evidence/j18-frameworks-2026-12-28/rspack --verify rspack
node packages/cli/scripts/routed-click/verify.mjs spec/internal/evidence/j12-routed-click-2026-12-29
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-routed-click-2026-12-29/buttons --verify
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-observers-2026-12-28 --verify observers
node tools/conformance/dom.mjs --verify spec/internal/evidence/x16-dom-grid-2026-12-29
node tools/conformance/dom.mjs --verify-options spec/internal/evidence/x16-dom-observer-options-2026-12-29
node tools/conformance/dom.mjs --verify-delivery spec/internal/evidence/x16-dom-observer-delivery-2026-12-29
proof=spec/internal/evidence/d06-devices-2026-12-29
node tools/ci/devices.mjs --verify "$proof"
node "$proof/verify.mjs"
node packages/cli/scripts/lifecycle/check.mjs \
    "$proof/interrupted/continued" "$proof/interrupted/continued-loop" >/dev/null
status=0
node tools/ci/devices.mjs --verify-soak "$proof/soak" || status=$?
if [ "$status" -ne 2 ]; then
    printf '장시간 보관본의 예상 종료값은 2, 실제 값은 %s\n' "$status" >&2
    exit 1
fi
node -e '
    const assert = require("node:assert/strict")
    const rows = require("./" + process.argv[1]).measurements
    assert.equal(rows.find(row => row.platform === "ios").leaks, "unavailable")
' "$proof/soak/summary.json"
printf '보관한 iOS 누수 판정 불가 상태를 확인했습니다.\n'
node packages/cli/scripts/lifecycle/verify-threads.mjs
node packages/cli/scripts/lifecycle/attach/verify.mjs spec/internal/evidence/s11-android-attach-2026-12-31
node --test packages/cli/test/tree.test.mjs
node spec/internal/evidence/e05-frame-pressure-2026-12-31/replay.mjs
node packages/cli/scripts/transition/check.mjs --verify spec/internal/evidence/c24-transitions-2027-01-02
node packages/cli/scripts/transition/events.mjs --verify spec/internal/evidence/c24-transition-events-2027-01-02
node packages/cli/scripts/burst/verify-pressure.mjs spec/internal/evidence/e05-android-inputs-2026-12-29
node packages/cli/scripts/burst/verify-taps.mjs spec/internal/evidence/e05-android-tap-counters-2026-12-29
node packages/cli/scripts/burst/verify-taps.mjs spec/internal/evidence/e05-ios-tap-counters-2026-12-29 ios
node packages/cli/scripts/burst/verify-frames.mjs spec/internal/evidence/s08-tap-frames-2026-12-29
node packages/cli/scripts/button-name/transitions/verify.mjs spec/internal/evidence/s08-android-accessibility-transitions-2026-12-29
node packages/cli/scripts/verify-resolved-style.mjs spec/internal/evidence/x13-inspect-keywords-2026-12-29 --extended
printf '\n저장소 회귀 검사를 마쳤습니다. 새 기기 실행과 출시 적합성 판정은 별도입니다.\n'
