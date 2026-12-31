# X16 · 숫자 입력과 변환 예외 재검사

2027-01-01 KST · 0.1.0-draft · [비교 기준](../../../../plan/x16-number-value.md) · [직전 검사](../x16-input-modes-2027-01-01/README.md)

[숫자 입력](../u06-number-value-2027-01-01/README.md)의 Chrome 159 관찰 132행과 모바일 V8 실행 52건을 SC-KEYBOARD-001에 추가했다. [값 검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 한 줄 입력의 관찰 684행과 모바일 실행 210건을 대조한다.

- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 입력 폴더 3~7개를 쓰던 명령과 새 명령을 확인한다. 임시 복사에서 숫자의 원문과 표기, 속성 전환과 복제, 오류 등 관찰 21건과 실행 기록·지문 23건을 하나씩 바꾼다. 훼손된 자료를 거부하고 복원한 원본을 받아들여야 한다.
- 고정한 생성기로 만든 스크립트의 기대 행과 지문을 비교한다. 기존 열한 스크립트와 GN 설정의 지문은 이전과 같다. 저장된 스크립트를 실행하거나 모바일 기기를 다시 구동하지 않는다.
- [일반 결과](replay.json)의 종료 코드는 0이고 [엄격 판정](strict.json)은 2다. 두 모드에서 14개 행이 일치했다. 직전 검사와 비교해 달라진 항목은 한 줄 입력의 경로와 파일 수, 범위 설명이다. 이 행은 경로 24개, 파일 4,392개, 검사 20개다. 전체는 경로 121개, 파일 13,390개와 검사 196개다.
- 통과 31개, 실패 2개, 부분 3개, 차단 5개, 비대상 1개다. 두 모바일의 [기본 글꼴 차이](../s08-block-2026-12-28/README.md)는 남아 있다. 실기기와 OS 키보드의 동작, 전체 숫자 입력의 적합성은 이 결과로 판정하지 않는다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01 \
  spec/internal/evidence/u06-input-kinds-2027-01-01 \
  spec/internal/evidence/c20-url-validity-2027-01-01 \
  spec/internal/evidence/c20-email-validity-2027-01-01 \
  spec/internal/evidence/u06-input-modes-2027-01-01 \
  spec/internal/evidence/u06-number-value-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
