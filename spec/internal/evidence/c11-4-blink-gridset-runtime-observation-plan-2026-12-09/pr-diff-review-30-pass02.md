# C11.4 Blink `GridSet` 관측 계획 정합성 수정 PR 변경분 검토 · pass02 · 2026-12-09

**검토 대상 계획 SHA-256:** `0db8046eb4895b7841f1d49ee88b992c640d6cc36d26b24ca0d898f1cf754e3f`

**검토 변경 경로 6개:** `plan/c11-4-blink-gridset-runtime-observation.md`, `plan/c11-4-blink-gridset-runtime-observation-plan-review-pass04-20.md`, `spec/internal/evidence/c11-4-blink-gridset-runtime-observation-plan-2026-12-09/host-resource-snapshot-pass02.md`, 이 PR diff review, `spec/STATUS.md`, `spec/public/roadmap.html`.

| # | 독립 공격 관점 | 확인 | 판정 |
|---:|---|---|---|
| 1 | 문서 정정이 제품 기능 완료처럼 보임 | C11.4 구현·API·완료 체크를 건드리지 않고 진단 계획으로 표시한다. | 통과 |
| 2 | 보고된 1 LayoutUnit 차이를 검증된 baseline으로 오인 | 입력 manifest와 Chrome oracle 재실행 전에는 보고된 premise로만 취급한다. | 통과 |
| 3 | 여섯 후보/네 mismatch 개수의 과거 모순 재발 | 개수와 mismatch subset을 새 결과에서 결정하고 과거 숫자를 고정하지 않는다. | 통과 |
| 4 | 미병합 scene map의 ID를 재사용 | 미병합 scene map 경로와 ID를 입력 기준에서 제거한다. | 통과 |
| 5 | Chrome 버전만으로 oracle binary를 고정 | 실제 Chrome executable SHA-256 재수집이 필요하다. | 통과 |
| 6 | fixture 교체 또는 hash drift | `origin/main` fixture 경로 및 SHA를 함께 고정하고 실행 전 다시 확인한다. | 통과 |
| 7 | fixture hash가 scene inputs 전체를 대표 | CSS·assets·runner까지 별도 manifest에 기록한다. | 통과 |
| 8 | positive control이 four-fit mismatch로 합산 | five-fit control을 구별하고 독립 통과 조건으로 둔다. | 통과 |
| 9 | mismatch가 재현되지 않아도 Blink build를 계속함 | baseline gate 실패 시 fetch/build 전에 중단한다. | 통과 |
| 10 | workspace-only source inventory를 main 근거로 사용 | 기존 source-site count·line hash를 배제하고 pinned source 조사부터 요구한다. | 통과 |
| 11 | 이전 host recheck를 현재 자원값으로 취급 | 최신 10:14 KST snapshot만 current sample로 연결한다. | 통과 |
| 12 | df KiB와 APFS bytes를 같은 계층으로 더함 | Data-volume 값과 container 값을 분리한다. | 통과 |
| 13 | free-space만으로 Chromium fetch 허가 | source/DEPS·target peak·보존량·reserve가 없으므로 gate를 닫는다. | 통과 |
| 14 | `depot_tools`가 PATH에 없어 도구 자체가 없다고 서술 | repo-local 실행 파일, PATH 부재, `fetch --help`를 구분한다. | 통과 |
| 15 | target build size를 ChromiumOS 수치로 추정 | macOS pinned target의 자체 예산만 허용한다. | 통과 |
| 16 | Content Shell을 Chrome oracle로 둠 | oracle와 진단 후보를 별도 역할로 고정한다. | 통과 |
| 17 | WPT 실행 scope가 숨겨짐 | `blink_tests`와 단순 Content Shell 진단을 구분한다. | 통과 |
| 18 | pinned source가 바뀌어도 instrumentation 수행 | revision과 source hashes를 확인하고 mismatch면 중단한다. | 통과 |
| 19 | `GridSet` ordinal을 물리 track으로 단정 | mapping·range·repeat·collapsed 동작을 질문/증거 항목으로 바꿨다. | 통과 |
| 20 | aggregate size를 per-track 값으로 오해 | aggregate와 정규화 단위를 source 조사에서 식별하도록 한다. | 통과 |
| 21 | sort tie와 growth vector alias 관계를 가정 | 입력·정렬·alias·proposal·commit 순서를 조사 대상으로 남긴다. | 통과 |
| 22 | 정수 rounding/나머지 차이를 놓침 | raw LayoutUnit와 정수 분배·잔여 공간 기록을 유지한다. | 통과 |
| 23 | contribution 뒤 후속 sizing mutation 누락 | 후속 phase와 layout invocation을 inventory에 요구한다. | 통과 |
| 24 | trace truncation을 성공으로 표시 | dropped/lost event와 flush 누락을 `Incomplete`로 분류한다. | 통과 |
| 25 | 여러 process/pass 결과를 임의 결합 | scene별 fresh process와 pass/grid identity를 기록한다. | 통과 |
| 26 | CDP나 fixture가 외부 interface로 노출 | loopback fixture/CDP와 실행별 port 제한을 유지한다. | 통과 |
| 27 | 과거 미병합 검증 자료를 PR에 섞음 | 변경 경로 6개만 포함하며 미병합 source/scene/resource 자료는 추가하지 않는다. | 통과 |
| 28 | main에 없는 상대 Markdown 링크를 정상으로 간주 | 계획 8개 local link를 `origin/main` 또는 이 PR의 정확한 신규 파일과 대조한다. | 통과 |
| 29 | status·roadmap이 서로 다른 제품 수치를 표시 | 공식 78/214·C11.4 미완료·0.1.0을 유지하고 재현 전 조건을 함께 쓴다. | 통과 |
| 30 | 계획 검토를 runtime/CI/build 성공으로 확대 | 이 PR은 문서·선택된 Tailnet 렌더만 검증하며 Chromium 실행·제품 테스트·CI 성공을 주장하지 않는다. | 통과 |

## 판정

수정은 이전 리뷰가 작업 폴더의 파일 존재를 main 소유 여부로 오인한 결함을 막고, 입력 기준과 실행 gate를 `origin/main`에서 재현 가능하게 한다. 로컬 링크 검사 및 선택된 Tailnet 경로 확인 결과를 PR 본문에 분리해 기록한다. full docs build와 Chromium 실행 성공으로 표시하지 않는다.
