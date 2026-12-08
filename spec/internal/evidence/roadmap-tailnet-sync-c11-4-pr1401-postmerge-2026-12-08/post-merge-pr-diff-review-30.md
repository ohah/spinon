# PR #1401 병합 후 문서 동기화 변경분 검토 · 30개

**검토 대상:** 병합 후 상태 문서·선택 Tailnet 증거 31개 경로의 staged binary diff SHA-256 `ff86cad89337e40abe6775a5ebe648c3ba3c59f44f85b305d4d5de0fdacaeb76`.
**제외:** 이 검토서 자체는 해시의 자기 참조를 피하려고 대상 patch에서 제외했다. 이 파일도 표 30과 실제 링크·해시를 별도로 확인했다.

| # | 실패 관점 | 결과 |
|---:|---|---|
| 1 | GitHub에서 PR #1401이 실제 병합되지 않았는데 완료로 기록되는가? | 통과. PR 조회에서 `MERGED`와 Rebase and merge가 확인됐다. |
| 2 | 병합 시각이나 merge SHA가 PR 정보와 다른가? | 통과. UTC 시각 `2026-12-08T03:01:54Z` 및 mergeCommit `2889eae70440f0a36e05b142376be51868b3155f`와 일치한다. |
| 3 | 새 PR merge SHA를 기존 feature head SHA와 혼동하는가? | 통과. 문서에는 GitHub mergeCommit 값을 기록한다. |
| 4 | 부모 계획의 post-merge 상태 변경이 해당 계획의 다른 변경과 한 번에 승인되는가? | 통과. 부모 계획 파일 자체 hash를 별도 고정하고 독립 20행 review를 연결한다. |
| 5 | 세부 계획 post-merge 변경이 부모 계획 review에 묶이는가? | 통과. 세부 계획은 별도 SHA와 별도 20행 review다. |
| 6 | 두 pass05 plan review의 대상 SHA가 변경 후 실제 계획 byte와 다른가? | 통과. 현재 파일의 SHA-256을 다시 계산해 기록된 값과 비교했다. |
| 7 | plan review 표의 관점이 복제 문구뿐인가? | 통과. 부모 이력·순서와 세부 계획의 AST·실행 경계 등 서로 다른 계약을 다룬다. |
| 8 | 이전 pass04 계획 검토 이력을 삭제하거나 post-merge 검토로 재해석하는가? | 통과. pass04는 구현 전 검토로 유지되고 pass05는 병합 후 상태 변경 검토다. |
| 9 | plan heading/status가 여전히 candidate 또는 미제출 상태를 표시하는가? | 통과. PR #1401과 merge SHA를 병합 상태로 표시한다. |
| 10 | 병합 뒤 상위 C11.4/C11 완료 체크를 실수로 올리는가? | 통과. C11.4/C11 미완료와 공식 `78/214`를 그대로 유지한다. |
| 11 | 내부 interface 숫자를 출시 전 임의로 올리는가? | 통과. contract `0.1.0`을 유지한다. |
| 12 | CSS 호환 문서가 `px - %`를 일반 CSS author 지원으로 선언하는가? | 통과. 문서는 제한 Root HTML AST slice로 좁히고 일반 admission·전체 Grid·WPT를 배제한다. |
| 13 | 내부 계약 0059의 merged entry가 이전 `% - px` AST를 덮어쓰는가? | 통과. `px - %`는 별도 section이며 직전 section은 남아 있다. |
| 14 | runtime review/PR review 링크가 다른 slice의 자료를 가리키는가? | 통과. 파일 경로는 현재 `c11-4-root-html-fit-content-calc-length-minus-percentage` evidence다. |
| 15 | 공식 상태 요약이 scene 분모를 과장하거나 floor control을 합치는가? | 통과. 신규 7과 이전 회귀 7을 분리하고 floor control은 accepted 분모 밖이다. |
| 16 | AVD/Simulator 기록이 실기기·hardware GPU·surface pixel 증거로 승격되는가? | 통과. status, internal contract와 roadmap이 이 한계를 반복해서 구분한다. |
| 17 | focused test·formatter 결과가 workspace 전체 또는 CI green으로 불리는가? | 통과. focused 범위만 적고 checks rollup 부재를 성공으로 세지 않는다. |
| 18 | strict Clippy baseline 실패가 숨겨지는가? | 통과. 변경 밖 기존 lint 실패와 scoped 실행을 분리한다. |
| 19 | post-merge 동기화가 GitHub Pages 배포를 포함하는가? | 통과. 선택 미리보기만 빌드했고 Pages는 미배포로 기록한다. |
| 20 | 선택 RSPress root가 plan pass05와 PR diff review route를 누락하는가? | 통과. prepare/sync scripts, required routes, selected manifest에 두 plan review와 PR review가 포함된다. |
| 21 | pass04 선택 입력 수와 route 응답 수가 서로 맞지 않는가? | 통과. 85개 입력에서 57개 required/generated route를 확인했고 증거 manifest와 일치한다. |
| 22 | 복사한 route가 다른 경로에 쓰이거나 선택 범위를 벗어나는가? | 통과. sync script는 허용 경로, symlink 부모, 정적 서버 주소와 source hash를 사전 검사한다. |
| 23 | Tailnet 응답이 HTTP 200이어도 잘못된 본문 hash일 수 있는가? | 통과. 114개 응답을 source manifest에 독립 비교해 mismatch 0을 확인했다. |
| 24 | 기존 사용자 파일 백업 없이 선택 미리보기 파일을 덮어쓰는가? | 통과. pass04는 변경 전 파일 21개를 신규 backup root에 보존하고 hash를 확인한다. |
| 25 | preview server를 중단·재시작하거나 GitHub Pages를 갱신하는가? | 통과. PID `20961`은 유지됐고 pages 배포 설정은 unchanged다. |
| 26 | 문서 변경 뒤 desktop 캡처가 다른 상태를 보이는가? | 통과. Agent Browser screenshot은 merge PR/SHA와 두 pass05 plan review 링크를 보여준다. |
| 27 | 모바일 레이아웃이 화면 밖으로 넘치는데 고정 viewport 수치만 보고하는가? | 통과. Agent Browser에서 document width와 client width가 모두 390px이었다. |
| 28 | Tailnet의 검토 페이지가 링크만 있고 본문 table이 렌더되지 않는가? | 통과. 세부 검토 table 20행 및 PR review table 30행을 실제 route에서 확인했다. |
| 29 | pass03 화면이나 receipts를 최종 pass04 근거로 잘못 표시하는가? | 통과. README는 pass03을 이전 기록으로, plan review 링크를 포함한 pass04를 최종 기록으로 표시한다. |
| 30 | 변경분 review 자체가 해시를 소급 변경하거나 해결하지 않은 문제를 숨기는가? | 통과. 해시는 review 파일을 제외한 31경로 patch이며 review 내용과 독립 link/row 확인을 보관한다. |

## 판정

검토 중 blocker는 발견되지 않았다. 결과는 PR #1401의 병합 상태 문서화와 선택 Tailnet preview 동기화에만 적용한다. 전체 문서 링크 검사, 전체 CSS 적합성, WPT, 실기기 및 GPU surface pixel parity를 뜻하지 않는다.
