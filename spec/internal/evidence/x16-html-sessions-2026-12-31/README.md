# X16 · HTML 요소와 클릭의 세션 기록

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/x16-html-sessions.md) · [시나리오](../../../0009-conformance-scenarios.md#보관-기록-재검사) · [직전 결과](../x16-validity-2026-12-31/README.md)

| 시나리오 | 추가 원본 | 경로 수 | 파일 수 | 검사 수 |
|---|---|---:|---:|---:|
| SC-HTML-001 | [타입](../r01-element-types-2026-12-31/README.md) · [속성](../r01-html-attributes-2026-12-31/README.md) · [주소](../r01-link-address-2026-12-31/README.md) · [관계와 본문](../r01-link-relations-2026-12-31/README.md) | 7 | 557 | 15 |
| SC-EVENT-001 | [클릭](../j12-script-click-2026-12-31/README.md) | 4 | 151 | 4 |

- 각 원본은 Chrome 159의 관찰값, 변경 전후 Node 검사 로그, iOS 26.2 Simulator와 Android API 37 AVD에서 실행한 세션 기록을 보존한다. 각 플랫폼에서 입력별 두 번씩과 관련 입력의 추가 실행을 합쳐 20회다.
- [비교기](../../../../packages/cli/scripts/element-types/verify.mjs)는 [기록 지문](../../../../tools/conformance/records.json) 외에 기준 파일과 입력 코드, 기기용 검사 코드의 해시를 대조한다. Node URL로 주소 원문의 각 부분을 계산하고, 타입과 복제, 속성의 존재와 값, 관계 토큰의 순서, 본문 변환과 클릭 전파를 확인한다. 세션에서는 기기와 인수, 순서, 종료 값과 출력 한 줄을 확인한다. 개별 모바일 관찰값과 과거 바이너리 자체를 이 기록에서 복원할 수는 없다.
- [회귀 검사](../../../../tools/conformance/check.test.mjs)는 d95ad656b에서 새 입력의 등록을 찾지 못했다. 변경 후 원본과 JSON을 다시 직렬화한 대조군은 통과했다. 세션 횟수와 인수 10건, Node의 실패 집계를 바꾼 5건, Chrome의 관찰값이나 세션 기록을 바꾼 20건은 거부했다. Chrome 관찰값을 고칠 때는 세션 기록 안의 해시도 다시 계산했다.
- [일반 재현](replay.json)의 종료 값은 0, [엄격 판정](strict.json)은 2다. 두 명령에서 14개 시나리오의 판정 행이 같았다. 기존 두 행에만 다섯 입력을 추가했다. 112개 경로, 파일 13,357개, 검사 194개에서 통과 31개, 기본 글꼴 차이에 따른 실패 2개, 부분 검증 3개, 판정 차단 5개, 비대상 1개로 전체 적합성은 미충족이다.

저장소 루트에서 Node 24.20.0과 고정 의존성으로 다음 명령을 실행한다. 새 기기 입력은 표에 있는 각 원본의 재현 절차를 따른다. 실기기·기본 탐색과 신뢰된 탭은 이 검사의 범위 밖이다.

```sh
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
