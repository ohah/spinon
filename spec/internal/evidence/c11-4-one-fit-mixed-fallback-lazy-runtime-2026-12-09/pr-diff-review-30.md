# C11.4 one-fit mixed fallback 지연 계산 · PR 변경분 검토

**검토 대상:** 이번 기능의 23개 파일. 기존 workspace의 다른 변경·삭제·검증 파일은 포함하지 않는다.

## 서로 다른 실패 관점 30개

| # | 실패 관점 | 확인 | 판정 |
|---:|---|---|---|
| 1 | 제한된 최적화가 C11.4 전체 구현으로 표현됨 | 계획·상태 대장·근거에서 이번 변경을 호출 순서 최적화로 한정하고 전체 CSS 구현은 미완료로 둔다. | 통과 |
| 2 | 공개 API 또는 CSS 지원 계약이 암묵 변경됨 | 공개 API와 CSS 지원 명세를 수정하지 않았고 내부 rounding helper만 추가했다. | 통과 |
| 3 | replay 검사 전에 fallback closure가 실행됨 | `simulation_matches_trace` 계산 뒤 선택 helper로 `FnOnce`를 전달한다. | 통과 |
| 4 | `bool::then`의 인수 평가가 eager 실행됨 | closure 자체가 전달되고 helper 호출 수 테스트에서 성공 replay의 0회 실행을 확인했다. | 통과 |
| 5 | replay 불일치 경로가 fallback을 건너뜀 | 불일치 테스트에서 fallback을 정확히 한 번 호출한다. | 통과 |
| 6 | 동일 경로에서 fallback이 두 번 실행됨 | `FnOnce` 경계와 호출 횟수 테스트가 중복 실행을 막는다. | 통과 |
| 7 | fallback `None`이 성공 선택으로 오인됨 | 기존 fail-closed 선택 조건을 유지하고 `None` 반환 경계를 테스트했다. | 통과 |
| 8 | fixture capture에서 진단 trace 입력이 사라짐 | capture 활성은 replay 성공에도 fallback을 실행하며 전용 테스트가 이를 확인한다. | 통과 |
| 9 | capture 비활성일 때 trace의 `None`이 잘못된 오류가 됨 | 계산 생략 표시는 trace 결과에만 두며 최종 선택은 기존 replay 일치 조건으로 결정한다. | 통과 |
| 10 | 192개 진단을 조건 변경 대신 로그 억제로 숨김 | 진단 출력 코드는 수정하지 않았다. 후보 matrix 실행 결과에서만 fallback 호출이 생략되어 진단 0건을 확인했다. | 통과 |
| 11 | 최종 Taffy track 비교가 누락됨 | 기존 `rows_match_trace` total 및 final-track 검사를 계속 호출한다. | 통과 |
| 12 | stretch 전후의 비교 시점이 달라짐 | 비교 closure와 stretch 적용 순서를 수정하지 않았다. | 통과 |
| 13 | `Nearest` 허용치가 넓어짐 | 반올림 구현과 허용치를 수정하지 않았다. | 통과 |
| 14 | LayoutUnit 합계나 후보 정렬이 바뀜 | 합계, 후보 정렬, 성장 cap 산술은 변경하지 않았다. | 통과 |
| 15 | one-fit 외 다른 fit 경로로 변경이 번짐 | lazy helper 호출은 `one_fit_mixed_minimum` 경로 안에만 있다. | 통과 |
| 16 | fixture cfg와 기본 cfg 동작이 불일치하거나 빌드가 깨짐 | 변경 crate의 기본·fixture 조합 check와 단위 테스트를 각각 실행했다. | 통과 |
| 17 | 기본 artifact에 fixture harness·FFI가 추가됨 | 새 fixture 심볼·payload를 추가하지 않았고 capture 참조는 기존 cfg 안에 남는다. | 통과 |
| 18 | 호출 계측이 병렬 테스트 사이에서 공유됨 | 계측은 테스트별 로컬 `Cell`이며 전역 counter와 lock이 없다. | 통과 |
| 19 | 내부 helper가 외부 공개 경계가 됨 | 새 helper는 모듈 내부에 남으며 공개 API를 노출하지 않는다. | 통과 |
| 20 | 산술 설명만으로 실제 replay 선택을 추정함 | source의 replay 검사와 fallback 호출 경계를 대조했고 representative RuntimeSession 장면 5/5를 실행했다. | 통과 |
| 21 | matrix가 잘못된 selector로 0개 실행되고 통과로 기록됨 | 고정된 test selector 결과는 `1 passed`, 755 filtered이며 실행 로그의 종료 코드도 0이다. | 통과 |
| 22 | baseline과 candidate의 matrix 입력·분모가 다름 | 같은 Chrome 157 scene set, fixture feature 및 900개 track-list를 사용해 120,960개 결과를 비교했다. | 통과 |
| 23 | 전체 실행 전후 분모·진단 결과가 불완전함 | 완료 출력에서 scene 120,960/120,960, track-list 900/900, eligible item 169,344건, 후보 진단 0건을 확인했다. | 통과 |
| 24 | test elapsed를 성능 개선으로 일반화함 | 별도 benchmark는 실행하지 않았다. 시간·메모리 향상 수치를 주장하지 않고 fallback 계산 호출 생략만 기술한다. | 통과 |
| 25 | Android·iOS·GPU·WPT·전체 CSS Grid 호환을 완료로 오인 | 계획·근거·상태 문서에서 이 검증들을 미실행 범위로 남겼다. | 통과 |
| 26 | Tailnet 게시 원본에 임의 workspace 파일이 섞임 | 선택 manifest는 기준 HEAD/index tree를 검사하고 고정 기준 파일과 작업 문서의 목록만 복사한다. 비문서 작업 증거는 복사 대상에서 제외한다. | 통과 |
| 27 | 선택 root에 symlink 또는 허용되지 않은 공개 경로가 들어감 | 선택·생성 사이트에서 symlink와 비일반 파일을 거부하고 공개 전송은 경로 allowlist로 제한한다. | 통과 |
| 28 | 기존 미리보기 자료를 백업 없이 덮어씀 | 갱신 전에 기존 응답 hash를 확인하고 파일별 백업을 만든 뒤 임시 파일·fsync·원자 rename을 사용한다. 실패하면 이미 적용한 경로를 되돌린다. | 통과 |
| 29 | 서비스 응답이 실제 선택 파일과 다르거나 범위 밖 서버를 수정함 | localhost와 Tailnet 응답 178개에서 HTTP 200 및 SHA-256 일치를 확인했다. 기존 서버를 재시작하지 않았고 GitHub Pages를 배포하지 않았다. | 통과 |
| 30 | 다른 미병합 workspace 변경이나 삭제가 PR에 섞임 | staging할 23개 경로를 별도로 지정한다. 기존 WIP, 삭제 표시 파일, 다른 evidence는 이 PR 범위에서 제외한다. | 통과 |

## 판정

확인된 직접 동작은 replay가 유효한 경우 generic residual fallback 계산을 생략하는 것이다. 후보 one-fit matrix에서 기준과 같은 장면 결과를 얻었고 fixture residual-allocation 진단은 192건에서 0건으로 줄었다. 별도 성능 benchmark는 없으며, Tailnet 동기화는 문서 확인용이다. 의존 crate의 기존 Clippy 경고, 앱·GPU·WPT 미검증 범위와 C11.4 전체 미완료 상태는 유지한다.
