# X16 · 한 줄 제어 입력의 커서와 다음 글자

2026-12-29 · 0.1.0-draft · [SC-KEYBOARD-001](../../../0009-conformance-scenarios.md) · [편집기와 앱 결과](../u06-selection-2026-12-29/README.md)

[이전 묶음](../x16-element-names-2026-12-29/README.md)을 유지하고 선택 범위와 값 변환 기록 181단계, 같은 버전의 조합과 일반 앱 46단계를 추가했다. SC-KEYBOARD-001은 폴더 5개, 파일 1,171개, 비교 7개다. 원문, 커서 한쪽 끝과 다른 쪽 끝, 포커스, 조합 시작, 제출 번호, 화면과 빌드의 지문을 독립적으로 바꿔 검출하는지 확인한다.

원래의 조합 종료 기록은 수집 당시 호스트와 구동 코드의 지문을 사용한다. 새 편집기 기록은 현재 소스와 새로 구성한 시험용 사본 양쪽의 지문과 대조한다. [탭 거절 사유](../e05-tap-reasons-2026-12-29/README.md)는 6201d7340에서 확인한 두 호스트를 해당 기록의 정확한 플랫폼·경로에만 적용하고 네 칸짜리 기각 행 검사를 유지한다.

- [재현](replay.json)은 시나리오 14개, 폴더 74개, 파일 5,848개, 비교 94개로 종료 코드 0이다.
- [엄격 판정](strict.json)은 통과 31, 실패 2, 부분 3, 차단 5, 해당 없음 1로 종료 코드 2다. 모바일 글꼴, 취소와 표시 프레임, 비동기와 수명 주기 판정은 유지했다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
