# X16 · 입력 종류별 선택과 URL 처리 기록의 재검사

2027-01-01 KST · 0.1.0-draft · [사전 기준](../../../../plan/x16-input-kinds.md) · [이전 결과](../x16-input-values-2027-01-01/README.md)

[입력 종류별 선택과 URL 보정](../u06-input-kinds-2027-01-01/README.md)에서 Chrome 159의 204행과 iOS 26.2 Simulator, Android API 37 AVD에서 실행한 24건을 추가했다. SC-KEYBOARD-001에 등록한 [검사기](../../../../packages/cli/scripts/input-range/verify-values.mjs)는 네 디렉터리를 읽고, 이전 세 디렉터리 명령도 독립적으로 실행할 수 있다.

- 입력 종류 10가지의 방향과 범위, 선택 불가 17종의 조회와 예외, URL 전환과 공백 제거, 원본과 복제본의 값과 커서 위치를 확인했다. 저장소의 생성기로 비교 코드를 다시 만들고 전체 관찰값과 해시를 대조했다. 보관한 자료의 코드는 실행하지 않는다.
- 기존 117행과 모바일 26건을 합해 321행과 실행 기록 50건이다. 새 기록에서 두 회차의 파일 여섯 개씩과 출력, V8 리비전, 이전의 비교 및 한도 검사 네 파일, GN 설정 두 파일의 해시를 확인했다. 실행 파일은 기록의 지문과 해시 중복만 확인했다. 새 기기 실행이나 원본 바이너리 재빌드, OS 편집기 및 실기기 검사는 포함하지 않는다.
- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 변경 전 10b2be2a3에서 네 번째 입력 등록 누락으로 실패했다. 두 입력 개수 오류, 두 경로 순서 오류, 이전 16개와 신규 29개의 개별 훼손을 임시 복사본에서 모두 거부했다. 변경을 되돌린 복사본의 지문과 원래 명령의 성공을 확인했다.
- [일반 재현](replay.json)의 종료 값은 0, [엄격 판정](strict.json)은 2였다. 두 결과의 14개 행은 동일했다. SC-KEYBOARD-001의 경로, 파일 수와 설명을 제외하면 직전 결과와 같다. 이 행은 경로 20개, 파일 4,376개, 검사 20개이며 전체는 경로 117개, 파일 13,374개, 검사 196개다.
- 통과 31개, 실패 2개, 부분 검증 3개, 판정 차단 5개, 비대상 1개다. [SC-CSS-001](../s08-block-2026-12-28/README.md)의 두 모바일 기본 글꼴 차이가 남았다.

저장소 루트에서 Node 24.20.0과 고정한 의존성으로 실행한다.

```sh
node packages/cli/scripts/input-range/verify-values.mjs \
  spec/internal/evidence/u06-range-text-2026-12-31 \
  spec/internal/evidence/c20-custom-validity-2026-12-31 \
  spec/internal/evidence/u06-input-default-value-2027-01-01 \
  spec/internal/evidence/u06-input-kinds-2027-01-01
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
