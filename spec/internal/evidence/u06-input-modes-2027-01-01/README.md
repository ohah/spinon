# U06 · J10 종류 전환과 입력값 보존

2027-01-01 KST · 0.1.0-draft · [구현 전 기준](../../../../plan/u06-input-modes.md) · [값 전환 계약](../../0109-document-controls.md#입력-종류를-바꿀-때의-값)

## 비교 결과

- [변경 전](before.txt)에는 편집된 문자를 hidden 입력으로 전환하면 이전 초기값이 다시 나타났다. 속성이 없던 입력에서 새 value 속성 비용도 검사하지 않았다. iOS Simulator에서 [직전 실행 파일](../c20-email-validity-2027-01-01/sessions.json)로 확인한 첫 차이는 hidden-edited였다. 배열에서 첫 행은 Chrome, 다음 행은 수정 전 V8이다.
- [Chrome 159의 90행](chrome.json)은 여덟 종류별로 전환 전 상태 열 가지와 대입 한 묶음씩, 인수 변환 중 종류와 값을 바꾸는 두 경우다. [관찰 함수](../../../../packages/cli/scripts/input-modes.mjs)는 종류, 현재 값, 기본값, 속성 원문과 이름 순서, 선택 위치와 방향을 기록한다. 원본과 복제본을 다시 text로 바꿔 각각 다른 초기값을 주었다. 수집 뒤 전용 Chrome 세션을 닫았다.
- 편집한 문자가 남아 있는 경우만 일곱 종류의 속성으로 옮긴다. 체크박스와 라디오는 value 속성이 없을 때만 on이다. file은 속성 원문을 선택된 파일로 읽지 않는다. 빈 문자열과 null은 원문을 보존하며 비어 있지 않은 값에는 InvalidStateError가 발생했다. 파일은 열거나 전송하지 않았다.
- [두 플랫폼 실행 44건](sessions.json)은 iPhone 16 iOS 26.2 Simulator와 Pixel 7 Android API 37 arm64-v8a AVD에서 비교 코드 11개를 두 번씩 실행한 결과다. 모두 종료 코드 0과 browser_apis=matched를 확인했다. [한도 검사](../../../../packages/cli/scripts/input-modes-limits.js)에는 최대 길이, 가려진 공개 접근자와 속성 선택자를 포함했다. 앞선 비교 코드 아홉 개와 GN 설정은 그대로다.
- [로컬 결과](local.txt)는 코어 53건, 스타일 385건, 런타임 문서와 배치 114건, CI 문서 명령의 Rust 검사 127건, JS 83건, CI 명령 검사 13건이다. 문서 두 묶음의 공통 검사를 합산하지 않는다. 후속 명령과 문자열 한도에서 실패해도 값과 선택, 보유량이 유지됐다. 실제 폼 전송, 숫자와 날짜 보정, 파일 선택기와 실기기 결과는 포함하지 않는다.

## 재현

저장소 루트에서 Node 24.20.0, agent-browser 0.31.1과 고정한 의존성을 사용한다. OUT은 새 출력 폴더다. Chrome 수집은 사용 중인 버전을 포함하므로 보관한 기준과 별도로 실행한다.

```sh
node packages/cli/scripts/input-modes.mjs chrome "$OUT/chrome.json"
node packages/cli/scripts/input-modes.mjs session "$OUT/modes.js"
cp packages/cli/scripts/input-modes-limits.js "$OUT/value-limits.js"
node packages/cli/scripts/validity/email.mjs session "$OUT/email.js"
cp packages/cli/scripts/validity/email-limits.js "$OUT/mail-limits.js"
node packages/cli/scripts/validity/url.mjs session "$OUT/url.js"
cp packages/cli/scripts/validity/url-limits.js "$OUT/limits.js"
node packages/cli/scripts/input-kinds.mjs session "$OUT/kinds.js"
node packages/cli/scripts/input-default-value.mjs session "$OUT/value.js"
node packages/cli/scripts/input-range/bundle-text.mjs "$OUT/range.js"
node packages/cli/scripts/validity/custom.mjs session "$OUT/validity.js"
cp packages/cli/scripts/validity/custom-limits.js "$OUT/previous.js"
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p spinon-core -p spinon-style --lib
cargo test --locked -p spinon-runtime --lib -- host::document:: session::ua_cascade::partial_layout_tests::validity::
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
bun run test:js
```

[직전 실행의 빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)으로 두 세션 실행 파일을 만든다. 각 기기에서 위 JS 파일 열한 개를 위 순서대로 하나씩 --browser-apis 인수 뒤에 전달한다. 두 번 모두 종료 코드 0과 browser_apis=matched가 필요하다.
