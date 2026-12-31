# X16 · 이메일 목록과 검사 결과 재확인

2027-01-01 KST · 0.1.0-draft · [판정 기준](../../../../plan/x16-email-validity.md) · [이전 세션 재검사](../x16-url-validity-2027-01-01/README.md)

[이메일 입력](../c20-email-validity-2027-01-01/README.md)의 Chrome 159 관찰 80행과 모바일 V8 실행 36건을 SC-KEYBOARD-001에 연결했다. [검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 한 줄 입력 원본 462행과 모바일 실행 114건을 대조한다. 이전의 세 폴더, 네 폴더, 다섯 폴더 호출도 유지한다.

- 연결 전 [회귀 검사](../../../../tools/conformance/check.test.mjs)는 여섯째 폴더가 명령에 없는 것을 검출했다. 연결 후 복사본에서 형식 오류와 선택자, 메시지, 공백과 쉼표, 복제, 이벤트, 실행 순서와 환경, 출력과 입력 파일 지문을 따로 바꾼 35가지 경우를 거부했다. 복구 뒤 원본과 지문이 일치했고 재검사도 통과했다.
- 현재 코드로 비교 파일을 다시 만들고 Chrome 행과 SHA-256을 확인한다. 실행 기록은 iOS와 Android 두 회차별로 파일 순서와 출력까지 대조한다. 보관된 스크립트나 모바일 바이너리를 재실행하지 않는다.
- [재현](replay.json)은 종료 코드 0, [엄격 판정](strict.json)은 2다. 웹·Android·iOS의 결과는 이전과 같이 통과 31개, 실패 2개, 부분 3개, 차단 5개, 비대상 1개다. [기본 글꼴 차이](../s08-block-2026-12-28/README.md)를 유지한다. 두 모드의 14개 행이 같고, 이전 실행과 비교해 바뀐 항목은 한 줄 입력의 경로와 파일 수, 범위 설명이다. 이 행은 22개 경로의 파일 4,384개를 20개 검사로 대조했다. 전체는 경로 119개, 파일 13,382개와 검사 196개다.
- 이 기록은 저장한 실행 결과의 일관성을 검증한다. 새 기기에서 실행한 결과, OS 키보드의 동작, 모든 이메일 주소의 적합성이나 정식 지원 판정은 포함하지 않는다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01 \
  spec/internal/evidence/u06-input-kinds-2027-01-01 \
  spec/internal/evidence/c20-url-validity-2027-01-01 \
  spec/internal/evidence/c20-email-validity-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
