# X16 · 숫자 입력의 범위와 간격 재검사

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/x16-number-validity.md) · [이전 결과](../x16-number-value-2027-01-01/README.md)

[숫자 제약](../c20-number-validity-2027-01-01/README.md)의 Chrome 159 관찰 128행과 두 플랫폼의 모바일 V8 실행 60건을 SC-KEYBOARD-001에 연결했다. 한 줄 입력의 [값 검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 누적 812행과 실행 270건을 대조한다.

- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 이전 3~8개 폴더 명령, 새 9개 폴더 명령과 순서 변경, 원본 복구를 확인한다. 임시 사본에서 경계·간격, 상태와 메시지, 이벤트 등 관찰 18건과 세션 기록·지문 25건을 개별 변경한다. 각 변경에서 검사기가 실패해야 한다.
- 고정 생성기로 새 스크립트를 만들어 기대 행과 지문을 대조한다. 이전 13개 스크립트와 GN 설정의 지문은 유지했다. 보관 폴더의 스크립트를 실행하지 않는다.
- [일반 결과](replay.json)의 종료 코드는 0이고 [엄격 판정](strict.json)은 2다. 두 모드의 14개 행이 같았다. 한 줄 입력 행에서 경로 25개와 파일 4,396개를 검사 20개로 확인했다. 전체는 경로 122개, 파일 13,394개, 검사 196개다. 이전과 달라진 것은 한 줄 입력의 경로와 설명, 파일 수다.
- 웹·Android·iOS 판정은 통과 31개, 실패 2개, 부분 3개, 차단 5개, 비대상 1개다. 모바일 두 곳의 [기본 글꼴 차이](../s08-block-2026-12-28/README.md)를 유지했다. 이 비교로 실기기나 전체 폼의 적합성을 판정하지 않는다.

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
  spec/internal/evidence/u06-number-value-2027-01-01 \
  spec/internal/evidence/c20-number-validity-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
