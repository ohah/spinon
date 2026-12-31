# X16 · URL 형식 오류와 모바일 비교 코드의 재검사

2027-01-01 KST · 0.1.0-draft · [판정 기준](../../../../plan/x16-url-validity.md) · [이전 입력 기록](../x16-input-kinds-2027-01-01/README.md)

[주소 입력](../c20-url-validity-2027-01-01/README.md)의 Chrome 159 관찰 61행과 모바일 V8 실행 28건을 SC-KEYBOARD-001에 연결했다. [검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 이제 입력 원본 382행과 모바일 실행 78건을 읽는다. 이전의 세 폴더 및 네 폴더 명령도 유지했다.

- 목록을 확장하기 전에는 다섯째 입력 등록을 찾지 못했다. 첫 비교에서 URL 실행 내역이 실제 실행과 다른 순서로 정렬된 것도 발견했다. 두 플랫폼의 두 회차 모두 두 번째로 실행한 파일은 limits.js였다. 28개 원본 출력의 기록 시각과 실행 명령을 대조해 내역을 바로잡았다.
- 비교 코드를 다시 만들어 기대 행과 SHA-256을 확인하고, 한도 입력과 이전 실행에서 재사용한 비교 코드, V8 리비전, GN 설정을 대조한다. [회귀 검사](../../../../tools/conformance/check.test.mjs)는 주소의 형식과 메시지, UTF-16 값, 복제, 이벤트 및 접근자, 실행 순서와 플랫폼 등을 임시 복사본에서 바꾼 29가지 경우를 각각 거부한다. 복구한 복사본의 지문과 명령 성공도 확인한다. 기록에 있는 코드를 실행하거나 바이너리를 다시 만들지 않는다.
- 첫 전체 실행에서 명세가 이전 엄격 결과를 가리켰다. 한 줄 입력의 실제 4,380개와 이전 보고서의 4,376개가 달랐다. [현재 보고서 링크](../../../0009-conformance-scenarios.md)를 이번 실행으로 바꾸고 이전 기록은 보존했다.
- [재현](replay.json)은 종료 코드 0, [엄격 판정](strict.json)은 2다. 웹·Android·iOS의 결과는 이전과 같이 통과 31개, 실패 2개, 부분 3개, 차단 5개, 비대상 1개다. [기본 글꼴 차이](../s08-block-2026-12-28/README.md)를 유지한다. 두 모드의 14개 행이 같고, 이전 실행과 비교해 바뀐 항목은 한 줄 입력의 경로와 파일 수, 범위 설명이다. 이 행은 21개 경로의 파일 4,380개를 20개 검사로 대조했다. 전체는 경로 118개, 파일 13,378개와 검사 196개다.
- 이 기록은 저장한 실행 결과의 일관성을 검증한다. 새 기기에서 실행한 결과, OS 키보드의 동작, 모든 URL의 적합성이나 정식 지원 판정은 포함하지 않는다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01 \
  spec/internal/evidence/u06-input-kinds-2027-01-01 \
  spec/internal/evidence/c20-url-validity-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
