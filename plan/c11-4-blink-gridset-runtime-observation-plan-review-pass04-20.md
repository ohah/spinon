# C11.4 Blink `GridSet` 관측 계획 main 근거 정합성 검토 · pass04 · 2026-12-09

**검토 대상 계획 SHA-256:** `0db8046eb4895b7841f1d49ee88b992c640d6cc36d26b24ca0d898f1cf754e3f`

이 pass는 pass03 이후 계획을 `origin/main`에서 재현 가능한 근거만 사용하도록 고친 내용을 검토한다. Chromium checkout·빌드·Chrome 장면 실행은 하지 않았다.

| # | 공격 관점 | 확인 | 판정 |
|---:|---|---|---|
| 1 | 내부 진단이 제품 기능으로 둔갑 | 계획은 Blink 관측만 다루며 C11.4 API·지원 범위·완료 수를 바꾸지 않는다. | 통과 |
| 2 | 보고된 1 LayoutUnit 차이를 확정 사실로 과장 | main-owned 입력과 Chrome oracle에서 재현 전에는 보고된 premise라고 명시한다. | 통과 |
| 3 | 여섯 후보와 네 mismatch의 분모 혼용 | 이전의 두 수를 폐기하고 manifest에서 실제 후보·mismatch subset을 결정한다. | 통과 |
| 4 | 미병합 scene map을 근거로 게시 | 이전 map, ID와 Chrome hash를 main 기준으로 제외했다. | 통과 |
| 5 | 미병합 source inventory를 이미 검증한 것처럼 취급 | 기존 site 수·line hash·runtime 도달 주장을 사용하지 않고 새 정적 조사 산출물로 요구한다. | 통과 |
| 6 | 잘못된 대체 입력 fixture 사용 | main 추적 fixture 경로를 고정하고 현재 bytes hash 재검증을 요구한다. | 통과 |
| 7 | fixture hash를 입력 전부의 hash로 혼동 | scene HTML 외 CSS·asset·runner bytes도 manifest에 기록한다. | 통과 |
| 8 | Chrome binary 버전을 identity로 대체 | 버전뿐 아니라 실행 파일 SHA-256도 다시 수집하도록 했다. | 통과 |
| 9 | positive control이 누락되거나 mismatch로 분류 | five-fit control을 별도 명시하고 기준 불일치 시 중단한다. | 통과 |
| 10 | Chrome과 Content Shell 역할 혼동 | Chrome은 oracle, pinned Content Shell은 target 후보로만 둔다. | 통과 |
| 11 | WPT 요구 target을 단순 진단에 끌어옴 | `blink_tests`와 단순 Content Shell을 별도 범위로 설명한다. | 통과 |
| 12 | Content Shell parity 전에 내부 trace를 해석 | 모든 manifest scene의 row vector가 LayoutUnit 단위로 일치해야 계측한다. | 통과 |
| 13 | 현재 free-space를 fetch 승인으로 오해 | source/DEPS·동일 target peak·보존량·reserve가 없어 gate가 닫혔다. | 통과 |
| 14 | `df`와 APFS 수치를 같은 단위로 합침 | KiB 기반 Data volume과 byte 기반 APFS container를 분리해 기록했다. | 통과 |
| 15 | PATH에 없음을 executable 부재로 오해 | repo-local launcher 존재, PATH 부재, `fetch --help` 성공을 나눠 기록했다. | 통과 |
| 16 | 이전 resource snapshot을 최신 판정으로 재사용 | 10:14 KST 현재 표본을 별도 evidence로 고정하고 과거 pass들을 실행 gate에서 뺐다. | 통과 |
| 17 | `GridSet` physical track mapping을 ordinal만으로 추정 | range·repeat·collapsed case를 source 조사 질문으로 바꾸고 입증 자료를 요구한다. | 통과 |
| 18 | 같은 span sort나 growth proposal 순서를 가정 | input/order/tie/vector alias 및 proposal/commit 경계를 source에서 확인하도록 했다. | 통과 |
| 19 | trace 손실·추가 layout pass를 정상 결과로 처리 | 누락 event·flush 실패는 `Incomplete`, pass identity는 별도 기록한다. | 통과 |
| 20 | 결론이 제품 전체 지원·root cause 확정으로 확대 | 증거가 못 가르는 경계는 미확정으로 두고 Android/iOS·GPU·WPT·전체 Grid를 제외한다. | 통과 |

## 판정

계획은 과거 작업 폴더에만 존재하는 증거를 baseline으로 사용하지 않는다. 첫 작업은 main fixture와 독립 Chrome oracle에서 입력 manifest 및 mismatch set을 재구성하는 것이며, 이 단계가 실패하면 Chromium source fetch·build·계측으로 진행하지 않는다. 계획 SHA는 위 해시와 일치한다.
