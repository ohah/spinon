# J13·X01 모듈 실행 기록

2026-12-28 KST에 [사전 계획](../../../../plan/j13-v8-modules.md)과 [실행 계약](../../0106-v8-modules.md)을 기준으로 확인했다. V8은 `7b50b62cb18f28617959e8452e2cd18195b38bcf`에서 빌드했다. [iOS 설정](ios.gn), [Android 설정](android.gn)과 [실행 파일 해시](runner-sha256.txt)를 보관한다. iPhone 17 Pro iOS 26.2 시뮬레이터와 API 37 arm64-v8a 에뮬레이터에서 각각 simctl spawn과 adb shell로 세션을 실행했다.

## 재현

Apple Silicon, Node 24.20.0, Bun 1.4.2, Vite 8.3.1, Rspack 2.2.7, agent-browser, Chrome 159를 사용했다. [네이티브 빌드 준비](../../../../spikes/js-compat/README.md)를 마치고 전용 시뮬레이터 집합과 기기 식별자를 지정한다. `OUT`과 `CARGO_TARGET_DIR`은 각각 쓰기 가능한 절대 경로다.

```sh
set -eu
bun install --frozen-lockfile --ignore-scripts
(cd spikes/css-bundler && bun install --frozen-lockfile --ignore-scripts)
cargo build --locked --release -p spinon-ffi --target aarch64-apple-ios-sim --target aarch64-linux-android
cargo build --locked --release -p spinon-graph --bin spinon-graph
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-module-web.mjs > "$OUT/chrome.txt"
node spikes/js-compat/verify-modules.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" > "$OUT/mobile.txt"
grep '^sha256=' "$OUT/chrome.txt" > "$OUT/web-sha"
grep '^sha256=' "$OUT/mobile.txt" > "$OUT/mobile-sha"
cmp "$OUT/web-sha" "$OUT/mobile-sha"
node --test packages/cli/test/*.test.mjs packages/router/test/*.test.mjs packages/react/test/*.test.mjs
(cd spikes/css-bundler && SPINON_GRAPH_BIN="$CARGO_TARGET_DIR/release/spinon-graph" node --test)
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --release -p spinon-runtime -p spinon-ffi -p spinon-graph --no-fail-fast
cargo test --locked --release -p spinon-runtime --lib -- --ignored --test-threads=1
```

## 관찰과 한계

- [웹](chrome.txt)과 [모바일](mobile.txt)에서 네 조합의 JS 파일 ID와 SHA-256 목록을 비교했다. 번들러별로 두 청크의 바이트가 모든 대상에서 일치했다. Chrome에서 실제 버튼을 두 번 클릭하고 모바일에서 합성 이벤트를 두 번 보내 대기 → 열기1 → 열기2를 확인했다. 같은 모듈을 동시에 두 번 요청해도 namespace가 같고 초기화는 한 번이었다.
- [별도 순환 모듈](../../../../spikes/js-compat/module-fixtures.mjs)은 Node와 Chrome에서 값 42와 한글, shared → main → lazy 순서와 실패한 모듈의 동일 예외를 확인했다. 모바일은 진입점 실행 후 원본 디렉터리를 옮기고 같은 결과와 중첩 요청을 검증했다. 출처를 흉내 낸 스크립트와 다른 청크에 허용된 요청은 거절됐다.
- [세션 검사](../../../../spikes/js-compat/module-checks.inc)에서 문자열 형식 번호, 앱·ABI·플랫폼·런타임 불일치, 미등록 기능, 손상된 객체, 잘못된 UTF-8, 로컬 본문에 섞인 channel을 거부했다. 정적 참조 누락·잉여, 재내보내기 누락, 없는 export, 구문 오류, import 속성, 최상위 await는 진입점 실행 전에 거부하고 올바른 후보로 재시도했다. 진입점 자체의 예외 뒤에는 두 번째 그래프를 거부했다.
- 고정 V8에 맞게 Isolate 조회와 FixedArray 접근을 수정해 다시 빌드했다. 전역에만 함수를 등록한 Rspack 예제는 기존 수집기에서 출력 그래프가 불완전하다고 거부했다. [모듈 문법을 검사하는 수집기](../../../../spikes/css-bundler/rspack-module-graph-adapter.mjs)의 조건을 유지하고 양쪽 예제에서 loadLazyFeature를 내보냈다.
- [기존 절차](../r01-react-document-2026-12-28/README.md)로 같은 세션 실행 파일의 일반 스크립트 경로도 다시 확인했다. 두 모바일 환경에서 개발·프로덕션 모드의 [9개 태그와 실패 복구](script.txt)가 통과했다. [회귀 검사](tests.txt)에 JS와 Rust 결과를 기록했다.
- 이 검증에는 GPU 픽셀·OS 터치·실기기·원격 릴리스의 서명과 복구가 포함되지 않는다. JS 원본의 읽기와 컴파일은 시작 시 수행하며 동적 모듈의 평가만 늦춘다.
