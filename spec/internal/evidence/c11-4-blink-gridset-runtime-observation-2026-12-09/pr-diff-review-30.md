# C11.4 Blink GridSet 기준선 재생성 · PR 변경분 검토

**검토 대상:** 이번 PR의 21개 경로. 다른 기존 수정·삭제·미추적 자료는 포함하지 않는다. 이번 변경은 문서와 재현 증거이며 제품 runtime 코드는 바꾸지 않는다.

## 서로 다른 실패 관점 30개

| # | 실패 관점 | 확인 | 판정 |
|---:|---|---|---|
| 1 | 진단 산출물이 C11.4 구현 완료로 표시됨 | 계획·상태 대장·roadmap 모두 C11.4 미완료를 유지한다. | 통과 |
| 2 | 공식 완료 수나 내부 계약 버전이 올라감 | 공식 `78/214`, 내부 계약 `0.1.0`을 유지한다. | 통과 |
| 3 | 계획이 미병합 scene map이나 source inventory에 의존함 | main-owned fixture로 Chrome 기준선을 새로 수집했고 미병합 입력 수치를 근거로 쓰지 않는다. | 통과 |
| 4 | fixture 입력이 도중 바뀌었음 | 실행 fixture SHA-256을 기록하고 현재 main fixture와 일치시킨다. | 통과 |
| 5 | Chrome 버전이 UA major로만 식별됨 | Chrome for Testing 157.0.8103.79의 실행 binary SHA-256과 archive 메타데이터를 함께 기록한다. | 통과 |
| 6 | 다른 플랫폼 binary가 사용됨 | 수집 manifest에서 arm64 host와 실행 파일을 고정한다. | 통과 |
| 7 | oracle scene 일부가 빠졌는데 전체 완료로 기록됨 | 138,240 scene과 720 track-list를 수집하고 verifier 결과를 보존한다. | 통과 |
| 8 | topology·fit position·cap·tail·mask 변형이 누락됨 | 독립 verifier가 4 topology, 15 position set, 24 cap 순서, 두 tail 순서와 mask를 검사한다. | 통과 |
| 9 | 이전 oracle과 새 결과의 압축 hash 차이를 scene 변화로 해석함 | 압축 metadata 차이와 decompressed scene-record byte equality를 구분한다. | 통과 |
| 10 | RuntimeSession sample이 full oracle과 다르게 선택됨 | 표본 verifier가 hash, 원래 scene index, 결정적 track-list 선택과 3,840 record를 대조한다. | 통과 |
| 11 | 기대값 입력 sample이 runtime output으로 설명됨 | README·STATUS·roadmap에서 Chrome 기대값 입력과 RuntimeSession 결과를 구별한다. | 통과 |
| 12 | 20개 후보가 다른 oracle scene을 참조함 | 별도 후보 검증기가 sample index와 full oracle scene index 및 scene metadata를 확인한다. | 통과 |
| 13 | 후보 item/component나 Chrome expected 값이 잘못 연결됨 | 후보 검증기가 item ID, frame component, row vector와 Chrome frame을 대조한다. | 통과 |
| 14 | 후보 delta나 LayoutUnit 환산이 틀림 | 후보 검증기가 차 산술과 ±1 LU 환산, 14 대 6 분포를 검사한다. | 통과 |
| 15 | 일회성 collector의 actual 값이 독립 재현된 것처럼 보임 | raw stdout과 collector 부재를 기록하고 actual 값 독립 재현을 명시적으로 부정한다. | 통과 |
| 16 | 3,820 match가 보존된 원시 scene 결과로 입증됨 | 한 번의 collector 관측으로만 제한하며 전체 비교 독립 재현이 아니라고 공개한다. | 통과 |
| 17 | 후보 일관성 verifier가 RuntimeSession을 실행한다고 오해됨 | verifier 결과가 Chrome 기대값·scene 대응·후보 산술만 확인한다고 명시한다. | 통과 |
| 18 | uniform positive control이 mixed matrix pass로 확대됨 | 11,520-scene endpoint 결과를 별도 positive control로 분리한다. | 통과 |
| 19 | 전체 138,240 RuntimeSession 행렬을 완료했다고 표현됨 | 전체 RuntimeSession 행렬은 미실행이라고 모든 요약에 남긴다. | 통과 |
| 20 | 테스트 실행 시간이 성능 향상으로 과장됨 | 408.60초·776.31초는 benchmark가 아니라고 기록한다. | 통과 |
| 21 | Blink source 원인 단계가 확인됐다고 주장함 | source checkout·계측을 하지 않았고 원인 미확정을 명시한다. | 통과 |
| 22 | Content Shell이 Chrome oracle를 대체함 | Content Shell baseline은 미실행이며 Chrome oracle와 다른 용도라고 계획에 남긴다. | 통과 |
| 23 | source fetch/build gate가 열린 것으로 오해됨 | same-target source/DEPS·peak·reserve 산정 전이라 gate를 닫아 둔다. | 통과 |
| 24 | Android/iOS·GPU·WPT·하드웨어 검증을 암시함 | 모두 이번 실행 범위 밖이라고 README와 roadmap에 분리 기록한다. | 통과 |
| 25 | 제품 API 또는 CSS 지원 계약이 변경됨 | 제품 source와 API·CSS 명세를 바꾸지 않고 조사 산출물만 추가한다. | 통과 |
| 26 | 계획 검토가 현재 plan hash와 어긋남 | pass05 검토의 SHA-256이 현재 계획 파일 hash와 일치한다. | 통과 |
| 27 | 실행 증거의 일관성 검토가 PR 변경 검토로 재사용됨 | 실행 evidence 20개와 PR 변경분 30개를 별도 문서·관점으로 기록한다. | 통과 |
| 28 | 문서 사이트 전체 빌드 실패를 이번 변경의 통과로 숨김 | 전체 build는 workspace 내 다른 evidence 문서의 dead link에서 실패했다. 선택 root 39개 파일의 RSPress build는 v2.0.22에서 성공했고, hand-authored roadmap은 별도 복사했다. 상세 route와 hash를 기록해 둘을 구분한다. | 통과 |
| 29 | Tailnet 서버나 사용자 미리보기를 불필요하게 재시작·덮어씀 | 기존 localhost listener PID 20961은 응답 중이다. 병합 후 선택 경로만 동기화하고 서버를 재시작하지 않는다. | 통과 |
| 30 | 다른 미추적 workspace 자료나 삭제가 PR에 포함됨 | stage된 21개 경로만 PR에 포함하고 다른 변경은 제외한다. | 통과 |

## 판정

이번 PR은 Chrome 기준선과 제한된 일회성 runtime 관측을 문서화한다. 후보 JSON의 oracle 대응과 산술은 별도 검증했으나 RuntimeSession raw output은 보존되지 않았으므로 actual mismatch 재현성은 미완료다. 원인 확정, full RuntimeSession matrix, Content Shell 자원 gate는 다음 작업으로 남긴다. 선택 문서 root는 RSPress 2.0.22에서 빌드됐고 route·hash 기록을 남겼다. 전체 workspace 문서 빌드는 다른 증거 파일의 dead link 때문에 실패했다.
