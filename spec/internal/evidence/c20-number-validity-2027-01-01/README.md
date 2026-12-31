# C20 · U06 숫자 입력 범위와 간격

2027-01-01 KST · 0.1.0-draft · [사전 비교](../../../../plan/c20-number-validity.md) · [검사 계약](../../0109-document-controls.md#숫자-입력의-범위와-간격) · [앱 예제](../../../api/html-observations.md#숫자-입력의-범위와-간격)

## 관찰과 수정

[직전 숫자 입력](../u06-number-value-2027-01-01/README.md)에서 iOS의 유효성 조회는 NotSupportedError였다. [수정 전 출력 발췌](before.txt)에 처음 실패한 두 Rust 검사와 구현 중 다시 확인한 차이를 포함했다.

- [Chrome 159의 표준 모드 128행](chrome.json)과 [동일한 함수](../../../../packages/cli/scripts/validity/number.mjs)를 양쪽 모바일 V8에서 실행했다. 이벤트를 제외한 행은 이름, 현재 문자열, 초기값, min, max, step, 판정, 문구다. 판정의 각 자리는 검사 대상, 값 누락, 형식 오류, 앱 오류, 하한 미달, 상한 초과, 간격 오류, 입력 오류, 전체 유효성, :valid, :invalid, :in-range, :out-of-range, 검사 반환값, 객체 동일성이다. 기본 문구는 유무만 비교하고 앱 문구는 원문으로 비교한다.
- [문서 조회](../../../../crates/spinon-runtime/src/host/document/query/validity_tests.rs)에서 마지막 107행의 오류와 네 선택자를 대조했다. 첫 구현에서 빈 숫자에 경계가 없으면 :in-range가 빠졌다. 범위가 없는 경우에도 비어 있으면 :in-range를 적용하도록 수정했다. 0.3과 0.1의 간격, 허용 오차의 양쪽, 큰 정수, 매우 작은 수와 역전된 경계를 확인했다.
- [스타일 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)는 파서에서 :in-range를 거부해 처음에 실패했다. 파서 항목을 기존 상태와 연결하고 실제 판정을 폼 컨트롤에 넣었다. 값과 간격, 하한·상한, disabled, 초기값 변경 12단계에서 형제 너비 10·40·54·72·88 CSS px를 확인했다. 각 단계에서 새 작업자와 기존 작업자의 결과도 일치했다.
- iOS에서 fieldset.disabled 프로퍼티를 사용했을 때 자손 입력을 여전히 검사했다. [프로퍼티](../../../../native/v8/src/spinon_dom_reflection.inc)를 불리언 속성에 연결하고 원래 입력을 그대로 재실행했다. [추가 검사](../../../../packages/cli/scripts/validity/number-limits.js)는 복제 뒤 속성 독립성, 잘못된 수신자, 한국어 기본 문구와 앱 오류 우선순위, 1,048,576단위의 값과 초과 대입 거부를 확인했다.

## 실행 범위

[세션 기록](sessions.json)은 iPhone 16 iOS 26.2 Simulator와 Pixel 7 Android API 37 arm64-v8a AVD에서 각 스크립트 15개를 두 번 실행한 결과다. 이전 13개 스크립트와 두 GN 설정의 지문은 그대로다. [로컬 출력 발췌](local.txt)의 코어 53건, 스타일 385건, 문서와 상태 변경 119건, CI용 문서 검사 131건, JS 83건, CI 도구 13건을 확인했다. 문서 검사 두 묶음은 중복된다. 실기기의 입력기, 조합 중의 숫자, 폼 전송, 모든 자릿수의 정밀도와 브라우저 언어별 기본 문구는 이 관찰에서 판정하지 않는다.

## 재현

저장소 루트에서 Node 24.20.0과 agent-browser 0.31.1, 고정한 의존성과 새 폴더 OUT을 사용한다. chrome 명령은 별도 기준을 수집한다. session 명령은 저장소 기준을 대조할 스크립트를 만든다.

```sh
node packages/cli/scripts/validity/number.mjs chrome "$OUT/chrome.json"
node packages/cli/scripts/validity/number.mjs session "$OUT/constraints.js"
cp packages/cli/scripts/validity/number-limits.js "$OUT/constraints-limits.js"
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p spinon-core -p spinon-style --lib
cargo test --locked -p spinon-runtime --lib -- host::document:: session::ua_cascade::partial_layout_tests::validity::
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
bun run test:js
```

[직전 재현 절차](../u06-number-value-2027-01-01/README.md#재현)의 나머지 JS 열세 개와 [빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)을 사용한다. 두 플랫폼에서 constraints.js와 constraints-limits.js 다음에 기존 열세 개를 차례로 세션 실행 파일의 --browser-apis 뒤에 전달했다. 매번 종료 코드 0과 browser_apis=matched를 확인했다.
