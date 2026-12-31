# C20 · U06 이메일 주소와 목록의 유효성

2027-01-01 KST · 0.1.0-draft · [구현 전 비교 기준](../../../../plan/c20-email-validity.md) · [계약](../../0109-document-controls.md#이메일-입력과-주소-목록)

## 확인한 동작

- [Chrome 159 관찰 80행](chrome.json)을 [비교 코드](../../../../packages/cli/scripts/validity/email.mjs)로 수집하고 전용 세션을 닫았다. 상태 행은 이름, 아홉 자리 판정, 메시지, 현재 값의 UTF-16 코드 단위 순이다. 판정은 검사 대상, 값 누락, 형식 오류, 앱 오류, 유효, 두 CSS 선택자 일치 여부, 검사 성공, 유효성 객체 동일성 순이다. 이벤트 행과 원본·복제본의 변경 전후 값은 별도로 비교했다.
- 단일 주소와 목록의 빈 값은 형식 오류가 없다. 필수 입력의 빈 값은 누락이다. 목록에 빈 항목이 있거나 주소 하나라도 틀리면 형식 오류다. 점이 연이어 있는 로컬 부분과 한 글자 도메인, 길이 63의 레이블은 통과했다. 길이 64의 레이블과 비ASCII 주소는 실패했다. 보관된 값으로 주소에 접속하지 않았다.
- 이메일 종류에서 multiple을 다시 쓰거나 실제로 제거하면 현재 값이 초기값에서 독립한다. 목록을 먼저 허용하고 이메일로 전환하면 초기값을 계속 따른다. 목록 보정을 거친 뒤 종류를 돌려도 공백이 되살아나지 않으며, 초기값을 다시 쓸 때 해당 종류의 규칙으로 갱신한다. 복제 후에도 이 차이가 유지됐다.

## 수정과 검증

- [초기 실패](regressions.txt)에서 종전의 미지원 검사 한 건은 이메일 자체를 제외하고 있었다. 패턴이 있는 이메일을 계속 거부하고, 단일·목록 55개 입력에서 형식 오류와 선택자 결과를 원본과 대조했다. JS 회귀 두 건은 복제 때 선택적인 보정 정보가 빠져도 속성을 더 읽어 실패했다. 명시적으로 지정한 두 보정 코드에만 동작하도록 수정하고 모바일 실행 파일도 다시 만들었다.
- [로컬 결과](local.txt)에서 코어 53건, 스타일 385건, 문서와 배치 112건, CI 문서 검사 125건, JS 83건, CI 명령 검사 13건이 통과했다. 문서 두 묶음에는 공통 검사가 있다. 보유량 거부 시 원상 유지, 선택 위치 거부, 편집 도중 검사 제외와 형제 너비의 재사용·새 계산 일치를 확인했다.
- [최종 세션 기록](sessions.json)은 V8 버전과 입력·실행 파일의 SHA-256 및 각 회차의 표준 출력이다. 두 플랫폼에서 아래 아홉 개 스크립트를 두 번씩 실행해 36회 모두 종료 코드 0과 browser_apis=matched를 확인했다. [이전 URL 비교](../c20-url-validity-2027-01-01/README.md)에서 사용한 스크립트 일곱 개와 GN 설정도 같았다. 실기기, OS 키보드, 폼 전송과 브라우저 안내 창은 검증하지 않았다.

## 재현

저장소 루트에서 Node 24.20.0, agent-browser 0.31.1과 고정한 의존성을 사용한다. OUT은 새 출력 폴더다. Chrome 수집은 사용 중인 버전을 포함하므로 보관한 기준과 별도로 실행한다.

```sh
node packages/cli/scripts/validity/email.mjs chrome "$OUT/chrome.json"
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

[직전 실행의 빌드 조건](../u06-input-default-value-2027-01-01/README.md#재현)으로 두 세션 실행 파일을 만든다. 각 기기에서 위 JS 파일 아홉 개를 위 순서대로 하나씩 --browser-apis 인수 뒤에 전달한다. 두 번 모두 종료 코드 0과 browser_apis=matched가 필요하다.
