# 속성 이름을 구별하는 조회와 제거를 포함한 재검사

2026-12-29 · 0.1.0-draft · [사전 계획](../../../../plan/x16-attribute-namespace.md) · [SC-DOM-001](../../../0009-conformance-scenarios.md#sc-dom-001--문서-노드와-텍스트-편집)

[새 입력 28행과 기존 동작 3종](../j10-attribute-namespace-2026-12-29/README.md)을 기록 검사에 추가했다. 이 단계는 앱을 다시 실행하지 않는다. [기존 결과](../x16-input-namespace-2026-12-29/replay.json)와 비교해 문서 노드 행 한 곳만 달라졌다. 이 행의 경로 수는 9개에서 10개로, 파일 수는 477개에서 664개로, 검사 수는 9개에서 13개로 늘었다. [41종 일괄 실행](../x16-dom-grid-2026-12-29/README.md)은 별도다.

- [기본 실행](replay.json)은 14개 시나리오의 69개 폴더와 파일 4,823개를 확인하고 비교기 84개를 실행했다. 기록 재현에 성공해 종료 코드 0을 반환했다.
- [엄격 실행](strict.json)은 같은 42건에서 통과 31건, 실패 3건, 부분 검증 2건, 판정 차단 5건과 해당 없음 1건이어서 종료 코드 2를 반환했다. 모바일 기본 글꼴과 웹의 교체 중 터치 판정은 변하지 않았다.
- [오류 검사](../../../../tools/conformance/check.test.mjs)는 수정 후 두 번째 iOS 화면의 마지막 바이트와 최초 Android 오류 로그 유무를 각각 검사한다. 설명만 바꾸면 지문이 유지된다. 실패 로그가 빠진 사본에서 DOM 판정을 제거하고 마지막 관찰자 행을 계속 검사한다.

임시 검증본에서 처음에 검사기를 다른 경로로 연결하자 이전 키보드·접근성·취소 기록이 현재 빌드로 분류됐다. HTML 비교가 읽는 이전 도구도 빠져 있었다. 원래 저장소와 같은 상대 경로로 검사기와 참조 파일을 복사한 뒤 변경 전 JSON의 바이트 일치를 먼저 확인했다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
```
