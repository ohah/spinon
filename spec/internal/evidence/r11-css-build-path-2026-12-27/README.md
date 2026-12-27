# R11 · 제한한 CSS를 버전 1 스타일 자료로 변환한 결과

**판정**　Lightning CSS 1.33.0이 읽은 단일 클래스 규칙을 [실험용 JSON](../../../../spikes/style-layout/styles.json)으로 변환할 수 있다. 새 산출물을 Taffy 0.14.0 예제가 읽어 화면과 카드의 예상 좌표를 얻었다. 이 결과로 [R11의 실험 질문](../../../STATUS.md)에 답한다. 공개 API는 해당 없다. [제품 경로](../../../../docs/architecture.md)는 번들에 포함된 CSS를 Stylo로 계산한다.

## 이전 조사에서 남은 질문

[사전 판정 기준](../../../../plan/r11-css-build-path-verification.md)에 따라 [11월의 여덟 질문](../../../../plan/r11-css-build-path-experiment.md)을 다시 검사했다. 아래 자료는 2026-12-27에 별도로 생성했다.

| 확인한 내용 | 결과와 근거 |
| --- | --- |
| 1. 입력을 해석한 도구 | [환경과 해시](checks.log), [첫 줄의 모듈 경로와 실행 인수](results.jsonl). Node 24.20.0, Bun 1.4.2, Lightning CSS 1.33.0. 변환 코드는 `Rule` 방문자만 등록한다. |
| 2. 문법 범위 | [허용하는 선언과 값](../../../../spikes/style-layout/README.md#r11-변환-경계와-실패-진단). [변경 전](before.jsonl)에는 `inline-flex`를 `flex`로 내보내고, 앞서 적은 너비를 지웠다. 이번에는 두 입력 모두 거부한다. |
| 3. 출력 형식 | [기본 CSS](../../../../spikes/style-layout/sample.css)의 클래스 2개와 선언 10개가 모두 버전 1 JSON으로 변환됐다. 기대한 바이트와 실제 결과의 SHA-256이 [같다](checks.log). `fields`는 가로와 세로 간격, 네 방향의 여백, 분수와 계산식도 비교한다. |
| 4. 지원하지 않는 문법 | [개별 로그](results.jsonl)의 `mixed`에서 `warnings`까지 26개 입력은 이전 성공 JSON이 있는 상태에서 실행해 모두 실패했고 최종 파일이 없었다. 앞의 유효한 규칙만 담은 결과도 없었다. |
| 5. Rust 소비자 | [8개 Rust 검사](rust.log)와 실제 실행 파일로 [4개 입력](results.jsonl)을 확인했다. `converted`는 화면 (0, 0, 320, 240), 카드 (16, 16, 288, 208)을 출력했다. 버전 2, 알 수 없는 필드, 잘린 자료는 거부했다. Cargo.lock에는 이전 실험 이름이 남아 있어서 로컬 패키지명과 정렬만 맞췄다. 의존성 목록과 버전, 체크섬은 유지했다. |
| 6. 생성한 CSS | [Tailwind 4.3.3 대조군 8개](tailwind.json)의 전체 파일과 미지원 규칙 6개는 실패하고 단독 `.flex`만 성공했다. 새 CSS는 [R14 원본](../r14-tailwind-css-2026-10-16/tailwind-v4.3.3-generated.css)과 바이트까지 같다. |
| 7. 입력과 구현의 출처 | 기준 커밋 `7b1a511ca`의 [변경 전 실행](before.jsonl)과 이번 [입력·소스·결과의 해시](sha256.txt)를 구분했다. 이전 조사 원본은 [기존 경로](../r11-css-build-path-2026-11-14/run-20261114T124515Z/README.md)에 있다. |
| 8. 누락과 경고 | `parser`의 구문 오류와 `unparsed`의 AST 거부를 구분했다. `warnings`에서는 서로 다른 두 경고의 원문과 위치, 첫 지원 범위 오류를 기록했다. 파서가 예외를 던져 반환값 자체가 없으면 예외의 위치와 메시지를 보존한다. AST 이전에 파서가 정규화하거나 버린 토큰을 복원하지 않는다. |

## 파일 처리와 실패 검토

- [실행기](../../../../spikes/style-layout/verify-build-path.mjs)로 변환 29건, 경로 보호 7건, 중단과 재시도 및 이름 충돌 5건, Rust 소비자 4건을 두 번 실행했다. 원본 로그에는 실행 디렉터리와 명령 인수가 있다. 임의로 만든 디렉터리 이름을 정규화한 두 실행의 해시가 일치했다. 저장소에 남긴 사본에서는 사용자 홈, 작업 트리와 실행 디렉터리의 절대 경로도 치환했다.
- 입력과 출력의 경로가 같거나 파일 번호가 같으면 쓰지 않았다. 디렉터리 및 연결 대상이 없는 링크도 보존했다. [파일 쓰기 검사](../../../../spikes/style-layout/tests/interrupt-output.mjs)에서 임시 파일에 9바이트를 쓴 뒤 오류가 나면 임시 자료가 지워졌고, SIGKILL이면 임시 파일만 남았다. 어느 경우에도 공개할 경로에는 파일이 없었다. 두 번 모두 재시도에 성공했다. 최종 이름이 게시 직전에 생기면 `EEXIST`로 실패하고 다른 파일의 내용이 유지됐다.
- 이 실험은 신뢰하는 로컬 디렉터리와 하드 링크를 지원하는 파일시스템에서 한 번에 한 변환을 실행한다. 동시 작성자 간 조정과 전원 장애 시 내구성은 검증하지 않았다. 모바일 앱의 CSS 적용, Chromium과의 동등성, 일반 Tailwind 지원이나 공개 번들 계약은 실험 결과에 포함하지 않았다.

## 재실행

저장소 루트에서 실행한다. 두 실험의 의존성은 각각의 잠금 파일을 쓴다.

```sh
export CARGO_TARGET_DIR="$(mktemp -d)/target"
(
  cd spikes/style-layout
  bun install --frozen-lockfile --ignore-scripts
  bun run verify
  cargo test --locked
  cargo build --locked
  node verify-build-path.mjs "$CARGO_TARGET_DIR/debug/spinon-style-layout-spike"
)
(
  cd spikes/tailwind-generated-css
  bun install --frozen-lockfile --ignore-scripts
  bun run build:css
  node verify.mjs
)
shasum -a 256 -c spec/internal/evidence/r11-css-build-path-2026-12-27/sha256.txt
```
