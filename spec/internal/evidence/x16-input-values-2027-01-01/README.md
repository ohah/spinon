# X16 · 한 줄 입력의 값과 선택 및 앱 오류 재검사

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/x16-input-values.md) · [직전 결과](../x16-event-handlers-2026-12-31/README.md)

SC-KEYBOARD-001에서 Chrome 159로 수집한 [범위 교체 51행](../u06-range-text-2026-12-31/README.md), [앱 오류 27행](../c20-custom-validity-2026-12-31/README.md), [초기값과 현재 값 39행](../u06-input-default-value-2027-01-01/README.md)을 읽는다. [검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 저장소의 생성기로 임시 폴더에 비교 코드를 다시 만들고 117행의 기대값과 파일 해시를 비교한다. 보관한 세션에서 읽은 명령이나 코드는 실행하지 않는다.

- iOS 26.2 Simulator와 Android API 37 AVD의 실행 기록을 범위 교체 2건, 앱 오류 8건, 초기값과 현재 값 16건으로 구분했다. V8 리비전, 비교 코드와 한도 검사, 실행 대상과 회차, 성공 출력, 두 기록이 공유한 GN 설정 해시를 확인했다. 실행 파일과 설정의 해시는 고정된 디렉터리 지문, 기록 형식과 상호 관계까지만 확인했다. 원본 실행 파일을 다시 빌드하거나 ABI를 대조하지 않았다.
- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 변경 전 2c01eae61에서 등록 누락으로 실패했다. 변경 후 임시 복사본 원문은 통과했고 디렉터리 순서 교환 1건과 관찰값, 실행 순서, 출력, 해시 등 개별 훼손 16건을 모두 거부했다.
- [일반 재현](replay.json)은 종료 값 0, [엄격 판정](strict.json)은 2였다. 두 모드의 14개 시나리오 행은 같다. 전체 116개 경로에 파일 13,370개와 검사 196개가 있다. 이 중 SC-KEYBOARD-001은 19개 경로, 파일 4,372개, 검사 20개다. 다른 13개 행과 모든 플랫폼별 판정은 직전 결과와 같다.
- 통과 31개, 실패 2개, 부분 검증 3개, 판정 차단 5개, 비대상 1개다. SC-CSS-001의 모바일 기본 글꼴 차이로 전체 적합성은 미충족이다. 이번 재검사에는 새 브라우저와 기기 실행, OS 키보드 입력, 실제 기기에서의 화면 표시는 포함하지 않았다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
