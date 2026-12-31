# U06 · J10 숫자 입력의 문자열과 숫자 변환

2027-01-01 KST · 0.1.0-draft · [비교 기준](../../../../plan/u06-number-value.md) · [값 계약](../../0109-document-controls.md#숫자-입력의-현재-값) · [앱 예제](../../../api/html-observations.md#숫자-입력의-문자열과-숫자)

## 재현과 변경

7b5b07d27에서 [Chrome 159 관찰 132행](chrome.json)을 iOS 26.2 Simulator에서 재생했다. [첫 불일치](before.txt)는 맨 앞에 +가 있는 값과 valueAsNumber였다. [문서 검사](../../../../crates/spinon-runtime/src/host/document/input_kind_tests.rs)에서도 hidden의 속성 원문에 있는 줄바꿈을 먼저 제거했고, 양 끝에 공백이 있는 편집값을 비워야 하는 경우에 한 단위를 더 집계했다. 변경 전의 잘못된 호스트 명령 시험은 묶음 제한에도 걸릴 수 있어 변경 뒤에는 값 대입 한 건만으로 거부를 확인했다.

| 비교 | 확인한 동작 |
| --- | --- |
| 문자열 56행 | 소수, 지수, 부호와 공백, 다른 진법, 단독 서로게이트, 최대 유한값 경계와 언더플로. 예를 들어 -1e-700은 원문을 유지하고 숫자로 읽으면 양수 0이다. |
| 숫자 대입 19행 | NaN은 값을 비운다. 무한대와 변환할 수 없는 인수를 거부한 뒤에도 새 초기값을 따라간다. |
| 종류 전환 42행과 편집 5행 | text에서 줄바꿈을 이미 뺀 값은 유효할 수 있다. number에서 같은 초기값 원문을 바로 읽으면 빈 값이다. 복제한 뒤의 재지정과 속성 순서를 확인했다. |
| 다른 종류와 인수 변환 등 10행 | 수신자 오류, 종류 변경, 변환 횟수, 공개 프로퍼티를 가린 경우와 이벤트 발생 여부를 확인했다. |

[비교 함수](../../../../packages/cli/scripts/input-number.mjs)의 상태 열은 종류, 문자열, 숫자의 표기, 초기값, 선택 시작과 끝이다. [한도 검사](../../../../packages/cli/scripts/input-number-limits.js)에서 UTF-16 1,048,576단위의 값, 초과 대입과 복제 실패 뒤 원본, 속성 순서를 바꾼 복제, 범위와 날짜 변환의 명시적 거부를 확인했다.

## 실행 범위

iPhone 16 iOS 26.2 Simulator와 Pixel 7 Android API 37 arm64-v8a AVD에서 [스크립트 13개를 두 번씩 실행](sessions.json)했다. 이전 열한 스크립트와 두 GN 설정의 지문은 [직전 기록](../u06-input-modes-2027-01-01/sessions.json)과 같았다. 이 비교는 일반 DOM과 모바일 세션을 대상으로 한다. 실기기, 렌더러의 숫자 편집기, IME, 증감 버튼과 숫자 제약 검증은 포함하지 않는다.

[로컬 출력 발췌](local.txt)에는 코어 53건, 스타일 385건, 문서와 상태 변경 117건, CI용 문서 검사 130건, JS 83건과 CI 도구 검사 13건이 있다. 문서 검사 두 묶음은 중복된다.

## 재현

Node 24.20.0, agent-browser 0.31.1과 고정한 의존성을 사용했다. 저장소 루트에서 새 출력 폴더 OUT을 지정한다. chrome 명령은 별도의 파일에 새 기준을 수집하고 session 명령은 보관한 기준과 비교할 JS를 만든다.

```sh
node packages/cli/scripts/input-number.mjs chrome "$OUT/chrome.json"
node packages/cli/scripts/input-number.mjs session "$OUT/number.js"
cp packages/cli/scripts/input-number-limits.js "$OUT/number-limits.js"
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p spinon-core -p spinon-style --lib
cargo test --locked -p spinon-runtime --lib -- host::document:: session::ua_cascade::partial_layout_tests::validity::
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
bun run test:js
```

[이전 재현 절차](../u06-input-modes-2027-01-01/README.md#재현)의 나머지 JS 열한 개와 [동일한 빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)을 사용한다. 각 플랫폼에서 number.js, number-limits.js 다음에 기존 열한 개를 순서대로 세션 실행 파일에 --browser-apis와 함께 전달했다. 모든 회차에서 종료 코드 0과 browser_apis=matched를 확인했다.
