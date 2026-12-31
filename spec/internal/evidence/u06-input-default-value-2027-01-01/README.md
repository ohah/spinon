# U06 · 한 줄 입력의 초기값과 현재 값

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/u06-input-default-value.md) · [공개 예제](../../../api/html-observations.md#한-줄-입력의-초기값과-현재-값) · [문서 계약](../../0109-document-controls.md#현재-값과-초기값)

## 관찰과 수정

기준 a5c6b1068에서 [입력 검사](../../../../crates/spinon-runtime/src/host/document/input_value_tests.rs)를 먼저 바꿨다. 현재 값을 쓰면서 기존 속성 원문을 잃었다. 속성이 없을 때에도 value 이름의 비용을 추가했다. [변경 전 두 실패](before.txt)의 보유량 차이는 각각 2와 5다.

[같은 함수](../../../../packages/cli/scripts/input-default-value.mjs)를 Chrome 159의 표준 모드와 모바일 V8에 넣었다. [기준 39행](chrome.json)에서 상태 행의 순서는 이름, 속성 원문, 초기값, 현재 값, 시작, 끝, 방향, 판정 다섯 자리다. 판정은 왼쪽부터 [value] 일치, 안내 문구 표시, :invalid 일치, 필수 값 누락, checkValidity() 반환값이다. 숫자 전환, UTF-16 단위, 프로퍼티 정의는 별도 형식이다.

| 검토한 경우 | 관찰 |
| --- | --- |
| 최초 빈 값과 반복 대입 | 속성과 별도 값 모두 없을 때 첫 빈 값 대입은 방향을 none으로 바꾼다. 이미 빈 값이 있으면 이전 방향이 남는다. |
| 같은 값, 범위 교체, 속성 삭제 | 같은 문자열을 쓴 뒤에도 초기값과 분리된다. 현재 값이 초기값보다 길어도 선택을 현재 값의 끝까지 지정할 수 있다. |
| 복제와 소유권 | 얕은 복사와 자손 복사 후에도 현재 값과 초기값은 독립적이다. 공개 접근자를 가려도 복사한다. 렌더러 입력에 대한 직접 대입과 기존 입력의 범위를 우회하는 변경은 거부했다. |
| 스타일 | [숨긴 일반 DOM 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)에서 속성을 유지한 채 값만 바꾸자 형제 너비가 40 → 72 → 40 → 72로 바뀌었다. 매 단계 새 작업자와 기존 작업자의 프레임이 같았다. 일반 DOM 입력의 화면 표시는 기존 진단으로 거절되어 이 검사에서 제외했다. |
| 한도 | [모바일 검사](../../../../packages/cli/scripts/input-default-value-limits.js)에서 UTF-16 1,048,576단위 대입 후 한도 초과 대입·범위 교체·복제를 거절하고 값과 선택을 보존했다. 대입 전에 길이를 확인하도록 고쳤다. 실패한 복제 묶음, 문서 한도, 분리 노드 수거도 Rust에서 확인했다. |

## 검증 범위

iPhone 16 iOS 26.2 Simulator와 Pixel 7 Android API 37 AVD의 arm64 V8 세션에서 각각 두 번 실행했다. 매회 현재 값 39행, [범위 교체 51행](../u06-range-text-2026-12-31/chrome.json), [앱 오류 27행](../c20-custom-validity-2026-12-31/chrome.json), 모바일 한도 검사를 통과했다. [실행별 결과와 SHA-256](sessions.json)을 보관했다. Chrome 기준을 수집할 때마다 전용 세션을 닫았다.

[로컬 출력 발췌](local.txt)에는 Rust 문서 검사 113건, 코어 53건, 스타일 385건, 런타임 439건, JS 83건, CI 스크립트 12건이 있다. 문서 검사는 런타임 결과와 중복된다. 런타임에서 2건을 무시했고 아래 두 모듈의 412건을 제외했다. 실제 앱의 키보드·조합·접근성, 전체 폼과 다른 입력 종류의 값 보정은 이 결과로 판정하지 않는다.

## 재현

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
cargo test --locked -p spinon-core -p spinon-style
cargo test --locked -p spinon-runtime --lib -- --skip session::tests::root_html_grid_fit_content_auto_rows:: --skip session::ua_cascade::runtime_layout::root_html_default_render::
bun run test:js
node packages/cli/scripts/input-default-value.mjs chrome "$out/chrome.json"
node packages/cli/scripts/input-default-value.mjs session "$out/value.js"
node packages/cli/scripts/input-range/bundle-text.mjs "$out/range.js"
node packages/cli/scripts/validity/custom.mjs session "$out/validity.js"
cp packages/cli/scripts/input-default-value-limits.js "$out/limits.js"
```

빈 출력 디렉터리 out을 준비한다. session은 저장소의 Chrome 기준을 사용한다. [빌드 스크립트](../../../../spikes/js-compat/build-engine.sh)에 출력 경로와 Rust 타깃 경로를 전달한다. spinon-ffi의 release 빌드는 aarch64-apple-ios-sim과 aarch64-linux-android에 panic=abort, opt-level=1, codegen-units=32, debug=0, lto=off를 적용했다. 각 환경에서 ios-session 또는 android-session에 `--browser-apis`와 위 JS 파일의 기기 경로를 차례로 넘기고 종료 코드 0과 browser_apis=matched를 확인한다.
