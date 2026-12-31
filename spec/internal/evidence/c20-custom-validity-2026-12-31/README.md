# C20 · 앱 오류 문구와 유효성

2026-12-31 KST · 0.1.0-draft · [사전 기준](../../../../plan/c20-custom-validity.md) · [앱 예제](../../../api/html-observations.md#한-줄-입력의-유효성) · [문서 계약](../../0109-document-controls.md#유효성-조회와-검사)

## 확인한 동작

기준 커밋 51d764b35에 [변경 검사](../../../../crates/spinon-runtime/src/host/document/input_value_tests.rs)를 먼저 추가했다. 렌더러 소유 입력과 분리한 입력에서 오류 지정을 모두 거부했다. 기대한 상태 0 대신 두 번 모두 -2를 반환했다. [변경 전 출력](before.txt)에 남겼다.

표준 모드의 Chrome 159에서 [검사 함수](../../../../packages/cli/scripts/validity/custom.mjs)를 실행했다. [27행의 원본](chrome.json)에서 상태 문자열은 왼쪽부터 검사 대상, 필수 값 누락, 앱 오류, 유효, :valid, :invalid, checkValidity() 결과, 기존 상태 객체와 같은지의 순서다. 기본 안내는 문구가 비어 있지 않은 경우를 default로 표시했다. 앱 문구는 줄 바꿈을 포함해 비교했다. unicode 행은 NUL과 짝 없는 서로게이트를 포함한 UTF-16 단위 배열이다.

| 관찰 | 결과 |
| --- | --- |
| 필수 값 누락과 앱 오류가 겹침 | 두 오류가 모두 참이고 앱 문구를 읽는다. 값을 채운 뒤에는 앱 오류만 남는다. |
| 검사 제외와 복귀 | 비활성, 읽기 전용, 비활성 fieldset, datalist에서는 오류를 유지하고 문구는 숨긴다. 첫 legend 안과 입력을 분리한 뒤에는 문구가 다시 보인다. |
| 복제, 변환, 검사 중 변경 | 복제한 입력에는 오류가 없다. 인수 변환이 실패해도 기존 오류는 남는다. invalid 처리기가 오류를 지우면 이번 검사는 실패하고 다음 검사는 성공한다. |
| 배치 갱신 | [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)에서 속성 변경 없이 오류 설정·교체·해제에 따라 형제 너비가 40 → 72 → 72 → 40으로 바뀐다. 매 단계에서 새 작업자와 기존 작업자의 프레임이 일치한다. |

## 모바일 대조와 범위

iPhone 16 시뮬레이터 iOS 26.2와 Pixel 7 Android API 37 가상 기기에서 각각 arm64 V8 세션을 두 번 실행했다. 매번 위의 27행이 같았고 [모바일 한도 검사](../../../../packages/cli/scripts/validity/custom-limits.js)에서도 경계값 저장과 초과 거절, 이전 문구 보존, 한국어 기본 안내와 미지원 조건의 복구를 확인했다. [세션별 출력과 파일 지문](sessions.json)에 실행 파일과 입력을 연결했다.

[JS 검사](../../../../examples/bootstrap/validity.test.ts)와 [문서 검사](../../../../tools/ci/runtime-document.sh)는 메시지 조회, 설정 실패, 처리기에서의 재진입과 배치 회귀를 다룬다. [코어 검사](../../../../crates/spinon-core/src/document/selection_tests.rs)는 잘못된 소유자와 재사용한 노드 번호를 거절하는지 확인한다. [문서 조회 검사](../../../../crates/spinon-runtime/src/host/document/query/validity_tests.rs)는 편집 중인 값과 오류를 구분한다. 스타일과 조회는 같은 판정을 사용한다.

이 검사는 모바일 세션에서 V8과 문서 호스트를 연결한다. [기존 필수 입력의 18개 앱과 162개 화면](../c20-validity-2026-12-31/README.md)은 저장 자료만 재검사했다. 새 오류 문구의 실제 앱 화면, OS 안내창, 폼 제출, 실기기 입력과 접근성은 이 결과로 판정하지 않는다.

## 재현

Chrome 수집기는 호출마다 전용 세션을 열고 종료한다. 기존 파일을 덮어쓰지 않으므로 새 출력 경로를 사용한다.

```sh
out=$(mktemp -d)
node packages/cli/scripts/validity/custom.mjs chrome "$out/chrome.json"
cmp "$out/chrome.json" spec/internal/evidence/c20-custom-validity-2026-12-31/chrome.json
node packages/cli/scripts/validity/custom.mjs session "$out/custom.js"
cp packages/cli/scripts/validity/custom-limits.js "$out/limits.js"
bun run test:js
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
```

[저장소 V8](../../../../tools/v8/v8-revision.txt)과 고정 NDK의 arm64 컴파일러를 사용한다. 실제 실행에서는 iOS 배포 대상 18.0과 증분 빌드 해제, 최적화 수준 1, 코드 생성 단위 32, 디버그 정보와 LTO 해제, panic=abort로 빌드했다.

```sh
export CARGO_TARGET_DIR="$out/target" CARGO_INCREMENTAL=0 IPHONEOS_DEPLOYMENT_TARGET=18.0
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_PANIC=abort
cargo build --locked -p spinon-ffi --release --target aarch64-apple-ios-sim --target aarch64-linux-android
bash spikes/js-compat/build-engine.sh "$out/engine" "$CARGO_TARGET_DIR"
```

부팅한 전용 시뮬레이터에서 `xcrun simctl spawn "$id" "$out/engine/ios-session" --browser-apis "$out/custom.js"`를 실행한다. 전용 AVD에는 android-session과 두 JS 파일을 복사하고 실행 권한을 준 뒤 같은 인수를 전달한다. 각각 limits.js도 실행한다. 종료 코드 0과 `browser_apis=matched`를 함께 요구한다.
