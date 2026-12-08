# PR #1407 병합 후 문서·Tailnet 동기화 변경 검토

**검토 기준:** `origin/main`의 PR #1407 merge SHA `0fc1b085854bba620b32d9b3db91c223c6f51f09` 및 이 후속 문서 변경. 기능 코드 변경은 없다.

| # | 실패 관점 | 확인 내용 | 판정 |
|---:|---|---|---|
| 1 | 다른 PR의 merge 결과를 잘못 연결한다 | GitHub PR #1407 응답의 상태·시간·mergeCommit SHA와 문서 기록을 대조했다. | 통과 |
| 2 | UTC 시각과 로컬 시각을 혼동한다 | `2026-12-08T13:22:37Z` 표기를 STATUS·계약·로드맵에서 일치시켰다. | 통과 |
| 3 | SHA를 잘라 오기한다 | STATUS·계약은 full SHA, 로드맵은 같은 SHA의 `0fc1b085` 접두부를 쓴다. | 통과 |
| 4 | 로컬 main이 원격 main보다 뒤에 남는다 | 로컬 `main`을 `origin/main`의 `0fc1b085…`까지 fast-forward한 영수증을 확인했다. | 통과 |
| 5 | rebase-and-merge를 다른 병합 방식으로 표현한다 | PR 상태와 repository merge 정책을 확인하고 Rebase and merge로 기록했다. | 통과 |
| 6 | feature PR 상태와 후속 문서 PR 상태가 섞인다 | 후속 변경은 이미 병합된 #1407의 상태·근거 링크만 보완하며 새 기능을 추가하지 않는다. | 통과 |
| 7 | 체크가 없는데 CI green이라고 쓴다 | PR checks가 보고되지 않은 점을 STATUS·계약·로드맵에서 성공으로 부르지 않는다. | 통과 |
| 8 | 공식 완료 개수를 부당하게 올린다 | `78/214`를 유지한다. | 통과 |
| 9 | 상위 CSS 범위를 완료 처리한다 | C11.4/C11 미완료를 유지한다. | 통과 |
| 10 | 내부 계약 버전을 출시 버전처럼 올린다 | 숫자 계약 `0.1.0`을 유지한다. | 통과 |
| 11 | 제한 endpoint가 넓은 CSS 지원으로 설명된다 | three-row, position 2/3, control-auto, all-span-zero 조합과 거부 경계를 그대로 적었다. | 통과 |
| 12 | 테스트 행렬 숫자가 바뀐다 | legacy 1,920, automatic 2,880, six-row position 4–6 4,320 및 recovery 근거를 이전 실행 README와 대조했다. | 통과 |
| 13 | mixed matrix 미실행을 숨긴다 | 120,960 mixed scene 미실행을 명시한다. | 통과 |
| 14 | target compile을 앱 실행으로 과장한다 | Android/iOS Rust target compile과 native simulator runtime을 구별한다. | 통과 |
| 15 | fixture route가 없다는 제한을 빠뜨린다 | exact app fixture route 및 native simulator runtime 미실행을 유지한다. | 통과 |
| 16 | WPT 범위를 완료로 암시한다 | whole CSS WPT 미실행과 제한 slice 범위를 유지한다. | 통과 |
| 17 | GPU·surface pixel 결과를 덧붙인다 | hardware GPU와 surface pixel parity를 확인했다고 쓰지 않는다. | 통과 |
| 18 | 원본 evidence 로그가 사이트에서 링크되지 않는다 | selected root manifest에 evidence tree를 포함하고 43개 raw log/JSON asset을 출력 site에 복사했다. | 통과 |
| 19 | 로드맵 source와 문서형 route가 달라진다 | `spec/public/roadmap.html` source와 Tailnet `/spinon/roadmap.html` 응답 hash를 대조했다. | 통과 |
| 20 | STATUS와 internal contract alias가 빠진다 | 두 링크 prefix의 `0059-c11-grid-layout.html` route가 모두 선택 manifest에 포함됐다. | 통과 |
| 21 | 복구 계획 route가 다른 파일을 가리킨다 | plan 원본 path와 Tailnet HTML route를 확인했다. | 통과 |
| 22 | 계획 20관점 검토 링크가 누락되거나 엉뚱하다 | pass03 계획 review route와 20-row table을 agent-browser에서 확인했다. | 통과 |
| 23 | implementation/runtime review를 계획 검토와 혼용한다 | 별도 runtime review route에서 20행을 확인했다. | 통과 |
| 24 | PR diff review를 다른 검토표로 대체한다 | PR diff review route에서 30행과 `통과` 30개를 확인했다. | 통과 |
| 25 | 문서가 stale PR review 상태를 남긴다 | #1407의 `review` 표현을 병합 시각·SHA가 있는 병합 상태로 갱신했다. | 통과 |
| 26 | 공개 로드맵 카드에서 근거 링크가 빠진다 | 계획, 계획 review, 실행 근거, implementation/runtime review, PR diff review, 공식 상태 링크가 렌더되는지 확인했다. | 통과 |
| 27 | 좁은 모바일 폭에서 카드가 가로로 넘친다 | `390×844`에서 document width 390px, 카드 width/scrollWidth 362px를 확인했다. | 통과 |
| 28 | Tailnet route가 부분 게시 또는 오래된 hash로 남는다 | 81 route에 대한 localhost·Tailnet 162 응답 모두 HTTP 200 및 source SHA-256 일치다. | 통과 |
| 29 | 이전 파일이 검증 전에 덮이거나 복구 불가능하다 | 변경 전 Tailnet 응답을 검증하고 교체 대상 5개를 별도 backup root에 보존했다. | 통과 |
| 30 | 전체 사이트 게시나 서버 변경을 몰래 포함한다 | 선택 root만 빌드·동기화했고 server restart 및 GitHub Pages 배포를 하지 않았다. | 통과 |

**결론:** 이 후속 변경은 병합 결과와 기존 검증 범위를 문서·Tailnet 페이지에 동기화한다. 기능 동작을 새로 검증하거나 지원 범위를 늘리지 않는다.
