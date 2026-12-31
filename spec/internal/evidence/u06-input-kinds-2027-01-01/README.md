# U06 · 입력 종류별 문자 선택과 주소 값

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/u06-input-kinds.md) · [공개 예제](../../../api/html-observations.md#종류별-입력-선택) · [문서 계약](../../0109-document-controls.md#입력-종류와-선택)

## 차이와 수정

기준 1bddc722f에서 검색 입력을 선택하자 iOS V8에서 InvalidStateError가 발생했다. [수정 전 기록](before.txt)의 Rust 테스트 네 건에서는 검색, 다른 종류를 거친 뒤 선택, 전화번호 입력으로 전환한 뒤의 범위, 주소 공백 보정에서 차이가 있었다.

[코어](../../../../crates/spinon-core/src/document/input.rs)의 일반 DOM 선택 조건과 네이티브 편집기 조건을 분리했다. 이름을 알 수 없는 입력의 type을 text로 읽으면서 선택은 거절하던 차이도 해소했다. 렌더러 소유의 입력은 기존 조건을 유지했다. [선택과 저장량 검사](../../../../crates/spinon-runtime/src/host/document/input_kind_tests.rs)에서 다른 소유자의 요청 거절, 주소 양 끝에서 제거한 공백의 비용 재사용, 묶음 거부와 회수를 확인했다.

처음에는 주소에서 검색 입력으로 돌아온 뒤 같은 초기값을 썼을 때 스타일 변경 판정이 Unchanged였다. [형제 너비와 변경 판정](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/validity.rs)을 따로 확인했다. 이전과 새 작업자의 프레임은 이미 같았다. 보정 상태가 해제될 때도 스타일을 다시 계산하도록 고쳤다. 한 칸 공백을 가진 필수 입력의 종류를 text → url → search로 바꾸고 같은 초기값을 다시 쓰자 형제 너비가 40 → 10 → 72 → 40으로 바뀌었다. URL 형식의 유효성은 판정하지 않는다.

## 관찰과 대조

[비교 함수](../../../../packages/cli/scripts/input-kinds.mjs)를 표준 모드의 Headless Chrome 159와 양쪽 모바일 V8에서 실행했다. Chrome을 수집한 후마다 전용 세션을 닫고 목록이 비었는지 확인했다.

| [Chrome 관찰](chrome.json) | 행 수 | 확인한 내용 |
| --- | ---: | --- |
| 종류 10개 | 100 | 선택 조회와 대입, 전체 선택, 범위 교체, 초기값과 현재 값, 복제 |
| 선택 불가 17종 | 17 | 선택 위치와 방향, 대입과 메서드별 오류, 호출 뒤 상태 |
| 문자 종류 전환 | 56 | 경계 공백이 사라지면 커서를 끝에 놓고 그대로면 기존 선택 유지 |
| 나머지 경계 | 31 | 인수 변환, 폼 피드와 수직 탭, U+00A0, 빈 값 대입, 초기값 추종과 복제, 선택을 지원하지 않는 종류에서 복귀 |

일반 행은 이름, type 속성과 프로퍼티, value 속성과 defaultValue, 현재 값, 시작·끝·방향, 안내 문구 표시 여부 순서다. 선택을 지원하지 않는 경우와 인수 변환 중 예외는 별도 형식이다. [한도 검사](../../../../packages/cli/scripts/input-kinds-limits.js)는 1,048,576단위 URL의 공백 보정, 초과 요청 거절, 공개 접근자를 가린 복제본의 독립성과 선택 보존을 확인했다.

- iOS 26.2 iPhone 16 Simulator와 Android API 37 arm64 Pixel 7 AVD에서 두 번씩 실행했다. 회차마다 새 입력 204행, 기존 [값 39행](../u06-input-default-value-2027-01-01/chrome.json), [범위 교체 51행](../u06-range-text-2026-12-31/chrome.json), [앱 오류 27행](../c20-custom-validity-2026-12-31/chrome.json), 한도 검사 두 개가 모두 통과했다. [실행 24건과 SHA-256](sessions.json)에 기록한 기존 스크립트 네 개와 GN 설정 두 개는 [이전 실행](../u06-input-default-value-2027-01-01/sessions.json)과 같다.
- [로컬 기록](local.txt)은 코어 53건, 스타일 385건, 런타임 중 문서와 관련 경로 119건, JS 83건, CI 명령 검사 13건이다. 실제 기기의 키보드, 비밀번호 가림, 주소 입력기, 폼 전송과 모든 종류 사이의 값 변환까지 확인한 결과는 아니다.

## 재현

저장소 루트에서 Node 24.20.0, agent-browser 0.31.1과 고정한 의존성을 사용한다. OUT은 새 출력 폴더다. Chrome 수집은 사용 중인 버전을 포함하므로 보관한 기준과 별도로 실행한다.

```sh
node packages/cli/scripts/input-kinds.mjs chrome "$OUT/chrome.json"
node packages/cli/scripts/input-kinds.mjs session "$OUT/kinds.js"
node packages/cli/scripts/input-default-value.mjs session "$OUT/value.js"
node packages/cli/scripts/input-range/bundle-text.mjs "$OUT/range.js"
node packages/cli/scripts/validity/custom.mjs session "$OUT/validity.js"
cp packages/cli/scripts/input-kinds-limits.js "$OUT/limits.js"
cp packages/cli/scripts/input-default-value-limits.js "$OUT/previous.js"
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked -p spinon-core -p spinon-style --lib
sh tools/ci/runtime-document.sh
node --test tools/ci/runtime-document.test.mjs
bun run test:js
```

[직전 실행의 빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)으로 두 세션 실행 파일을 만든다. 각 기기에서 위 JS 파일 여섯 개를 하나씩 --browser-apis 인수 뒤에 전달한다. 두 번 모두 종료 코드 0과 browser_apis=matched가 필요하다.
