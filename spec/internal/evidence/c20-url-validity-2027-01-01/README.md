# C20 · U06 주소 입력의 유효성

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/c20-url-validity.md) · [사용 예](../../../api/html-observations.md#주소-입력의-형식-확인) · [내부 계약](../../0109-document-controls.md#주소-형식-오류)

## 검사 전후

[변경 전](before.txt) 기준 커밋 0635850f2의 문서 조회에서는 빈 주소의 검사 상태가 없었다. 잘못된 주소에서도 두 선택자가 모두 빠져 형제의 너비가 기본값 10에 머물렀다. 현재 값에서 형식 오류를 계산하고 같은 결과를 유효성 객체와 선택자에 연결했다. [조회 테스트](../../../../crates/spinon-runtime/src/host/document/query/validity_tests.rs)가 Chrome 원본 중 44개의 UTF-16 값을 대조한다. [배치 테스트](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)는 저장한 값과 앱 오류를 바꾸면서 기존 작업자와 새 작업자에서 형제 너비가 72, 40, 72, 72, 72, 40으로 바뀌는지 확인한다.

## 비교와 한계

- [Chrome 159 원본](chrome.json) 61행을 [같은 JS](../../../../packages/cli/scripts/validity/url.mjs)로 대조했다. 상태 행은 이름, 비트 문자열, 메시지, 현재 값의 UTF-16 단위 배열로 구성된다. 비트는 왼쪽부터 검사 대상, 값 누락, 형식 오류, 앱 오류, 유효함, :valid, :invalid, 검사 반환값, 객체 동일성이다. 기본 안내는 번역과 무관하게 표시 여부만 대조한다. 마지막에는 실패한 호출에서 값을 수정하는 이벤트와 접근자도 확인한다.
- Chrome에서 공백이 든 특수 스킴의 호스트는 통과했지만 잘못된 포트나 IP는 실패했다. 같은 공백이 있는 test 스킴의 호스트도 실패했다. 짝 없는 서로게이트는 계층 경로와 쿼리에서 결과가 달랐다. [파서](../../../../crates/spinon-style/src/stylo_dom/form_controls/url_input.rs)는 입력을 보존하며 이 차이를 판정에만 반영한다. 브라우저 전반의 모든 특수 문자 처리나 네트워크 요청 가능 여부를 검증하지 않았다.
- [세션 기록](sessions.json)은 V8 버전, 실행 파일과 입력별 SHA-256, 회차별 표준 출력이다. iPhone 16 iOS 26.2 Simulator와 Pixel 7 Android API 37 arm64-v8a AVD에서 스크립트 일곱 개를 두 번씩 실행했다. 28회 모두 종료 코드 0과 `browser_apis=matched`를 확인했다. kinds, value, range, validity와 두 GN 설정은 [직전 실행](../u06-input-kinds-2027-01-01/sessions.json)과 동일하다. [모바일 전용 조건](../../../../packages/cli/scripts/validity/url-limits.js)에는 한국어 문구와 미지원 패턴·길이 하한에 대한 오류도 포함했다.
- [로컬 결과](local.txt)는 코어 53건, 스타일 385건, 문서 런타임 121건, JS 83건, CI 명령 검사 13건이다. 모바일 비교는 V8 세션에서 실행했다. 실기기, 실제 앱의 키보드와 페인트, 폼 제출, 접근성 안내창은 이 자료로 판정하지 않는다.

## 재현

저장소 루트에서 Node 24.20.0, agent-browser 0.31.1과 고정한 의존성을 사용한다. OUT은 새 출력 폴더다. Chrome 수집은 사용 중인 버전을 포함하므로 보관한 기준과 별도로 실행한다.

```sh
node packages/cli/scripts/validity/url.mjs chrome "$OUT/chrome.json"
node packages/cli/scripts/validity/url.mjs session "$OUT/url.js"
node packages/cli/scripts/input-kinds.mjs session "$OUT/kinds.js"
node packages/cli/scripts/input-default-value.mjs session "$OUT/value.js"
node packages/cli/scripts/input-range/bundle-text.mjs "$OUT/range.js"
node packages/cli/scripts/validity/custom.mjs session "$OUT/validity.js"
cp packages/cli/scripts/validity/url-limits.js "$OUT/limits.js"
cp packages/cli/scripts/validity/custom-limits.js "$OUT/previous.js"
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p spinon-core -p spinon-style --lib
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
bun run test:js
```

[직전 실행의 빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)으로 두 세션 실행 파일을 만든다. 각 기기에서 위 JS 파일 일곱 개를 하나씩 --browser-apis 인수 뒤에 전달한다. 두 번 모두 종료 코드 0과 browser_apis=matched가 필요하다.
