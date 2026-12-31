# X16 · 입력 종류를 바꾼 뒤 값과 복제 기록 재확인

2027-01-01 KST · 0.1.0-draft · [비교 기준](../../../../plan/x16-input-modes.md) · [직전 검사](../x16-email-validity-2027-01-01/README.md)

[여덟 종류로 바꾼 입력](../u06-input-modes-2027-01-01/README.md)의 Chrome 159 관찰 90행과 모바일 V8 실행 44건을 SC-KEYBOARD-001에 연결했다. [값 검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 한 줄 입력 자료 552행과 모바일 실행 158건을 대조한다. 기존 세 폴더부터 여섯 폴더까지의 명령도 유지했다.

- 등록 전에는 [회귀 검사](../../../../tools/conformance/check.test.mjs)가 일곱째 폴더의 누락을 확인했다. 등록 뒤에는 임시 복사본의 현재 값·속성·선택·복제·예외 19건, 실행과 입력 지문 21건을 변경해 하나씩 거부하는지 확인했다. 복구한 자료의 지문을 대조하고 마지막에 다시 통과하는지도 확인했다.
- 기존 아홉 스크립트와 GN 설정은 직전 기록과 같았다. 새 비교 파일을 만들고 기대 행, 원본 지문, 실제 사용한 실행 순서와 표준 출력을 비교한다. 앱이나 저장된 스크립트를 실행하는 검사는 아니다.
- [재현](replay.json)은 종료 코드 0, [엄격 판정](strict.json)은 2다. 웹·Android·iOS의 결과는 이전과 같이 통과 31개, 실패 2개, 부분 3개, 차단 5개, 비대상 1개다. [기본 글꼴 차이](../s08-block-2026-12-28/README.md)를 유지한다. 두 모드의 14개 행이 같고, 이전 실행과 비교해 바뀐 항목은 한 줄 입력의 경로와 파일 수, 범위 설명이다. 이 행은 23개 경로의 파일 4,388개를 20개 검사로 대조했다. 전체는 경로 120개, 파일 13,386개와 검사 196개다.
- 이 기록은 저장한 실행 결과의 일관성을 검증한다. 새 기기에서 실행한 결과, OS 키보드의 동작, 모든 입력 종류의 적합성이나 정식 지원 판정은 포함하지 않는다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01 \
  spec/internal/evidence/u06-input-kinds-2027-01-01 \
  spec/internal/evidence/c20-url-validity-2027-01-01 \
  spec/internal/evidence/c20-email-validity-2027-01-01 \
  spec/internal/evidence/u06-input-modes-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
