# C11.4 Blink GridSet runtime 관측 계획 검토

계획에서 확인된 결함은 source 계측 경계, 장면 수, oracle binary 역할, 저장 공간 근거와 빌드 도구 상태가 모호하거나 빠져 있다는 점이었다. pinned revision 소스 6개를 정적으로 대조해 16개 관측 site를 추가했고, 6개 four-fit 장면으로 수량을 맞췄으며 oracle Chrome 157과 새로 빌드할 pinned revision binary 역할을 구별했다. 재검토 과정에서 macOS Chromium target을 측정하지 않은 채 ChromiumOS의 repository/build 수치로 설정했던 `300 GB` gate를 철회했다. 현재 host는 arm64/Xcode 26.2이며 `fetch`, `autoninja`, `gn`, `ninja`가 PATH에서 확인되지 않아 도구 설치 공간까지 실행 전제에 포함했다. 아래 20개 관점은 최종 계획 SHA-256 `8914aac5d492b1df8dfd65d6e15867787a787b8f1eab7ee35ffacd9c5768ed4e`를 대상으로 각각 다시 대조했다.

## 검토 대상

- 계획: [고정 계획](c11-4-blink-gridset-runtime-observation.md)
- 정적 source 목록: [16-site inventory](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-11-30/source-site-inventory-static.json)
- 조사 한계: [pinned Blink source 정적 조사](../spec/internal/evidence/c11-4-blink-gridset-runtime-observation-2026-11-30/source-audit.md)
- 검토 범위: 목표·source/oracle identity·scene·계측 완전성·LayoutUnit 산술·반복 pass·storage·완료 주장 경계

| # | 독립 실패 관점 | 공격 및 확인 | 판정 |
|---:|---|---|---|
| 1 | 작업 범위 확장 | 내부 GridSet 원인 관측을 CSS Grid 구현 전체나 제품 알고리즘 수정으로 확대할 수 있다. 계획은 임시 Blink 계측만 다루고 제품 변경은 별도 계획으로 남긴다. | 통과 — 제품 수정은 이 계획에서 금지 |
| 2 | source revision drift | Chromium HEAD나 비슷한 branch로 옮겨 소스 동작을 섞을 수 있다. 40자리 revision과 checkout 후 hash 검사를 고정하고 다르면 patch 전 중단한다. | 통과 — 고정 revision·drift gate |
| 3 | oracle 오인 | 기존 Chrome 157을 pinned source의 baseline binary로 잘못 사용할 수 있다. 고정 Chrome 157은 scene map에 연결된 oracle이고, 대조·계측 binary는 고정 revision에서 새로 빌드한다. | 통과 — 역할 분리 |
| 4 | 공간·도구 preflight의 출처와 누락 | ChromiumOS repository/build 수치로 macOS Chromium target의 `300 GB` gate를 만들거나, `fetch`/GN/Ninja가 없는 host에서 checkout이 가능한 것처럼 진행할 수 있다. 기존 gate를 철회하고 source/DEPS·정확한 `chrome` target/args peak build·보존물·로컬 reserve를 바이트 단위로 산출하도록 했다. host의 arm64/Xcode 26.2 및 `fetch`, `autoninja`, `gn`, `ninja` PATH 부재를 기록하고, 같은 환경의 size 근거와 도구 설치 공간이 확인되지 않으면 fetch를 시작하지 않는다. | 통과 — 부적용 수치 제거, host 도구와 target 예산 fail-closed |
| 5 | 장면 누락 | 여섯 four-fit mismatch 중 일부만 실행하고 4개로 잘못 셀 수 있다. scene map의 6개 four-fit ID와 five-fit positive control 1개를 모두 고정했다. | 통과 — 7개 ID 명시 |
| 6 | 입력 바이트 drift | HTML 경로가 같아도 fixture, CSS, payload 또는 runner 설정이 달라질 수 있다. checkout 후 모든 입력·projection hash가 scene map과 다른지 확인하고 차이는 격리한다. | 통과 — 입력 manifest gate |
| 7 | font·환경 drift | OS font fallback·locale·DPR·viewport 차이를 Blink 알고리즘 차이라고 부를 수 있다. OS/build·arch·SDK·locale·font·computed font·scale을 manifest화하고 불일치 cohort는 비교하지 않는다. | 통과 — 환경 증명 요구 |
| 8 | repeated layout 혼동 | intrinsic sizing, 추가 pass, 재계산 중 중간 geometry를 최종 결과로 착각할 수 있다. 모든 invocation, axis, sizing constraint, pass 사유와 geometry finalize를 연결한다. | 통과 — pass별 trace 요구 |
| 9 | scene item identity | `GridItemData` ordinal을 scene A–E와 잘못 대응해 다른 item의 contribution으로 기록할 수 있다. node·resolved position·set indices를 독립 DOM projection과 대조하고 mapping 불명은 `Incomplete`다. | 통과 — identity가 fail-closed |
| 10 | set ordinal과 실제 행 불일치 | collapsed range가 set을 생략하므로 전역 set ordinal을 실제 row index로 쓸 수 없다. range start, range-local/global ordinal, repeater offset, count와 collapsed 슬롯을 기록한다. | 통과 — 물리 mapping 명시 |
| 11 | repeater 경계 | 반복 track 정의를 한 set이나 행으로 오인해 반복 offset과 분할 range를 놓칠 수 있다. 각 range의 repeater index/offset·set track count를 기록하고 물리 track coverage 합을 검사한다. | 통과 — 반복 경계 보존 |
| 12 | set-total vs row 크기 | `fit_content_limit`와 fixed min/max는 `track_count`를 곱한 집계값인데 행당 크기로 비교할 수 있다. 원시 집계 및 track별 환산값을 동시에 남긴다. | 통과 — 단위 층 분리 |
| 13 | 같은 span item 순서 | comparator 동률의 `std::sort` 순서를 고정된 것으로 가정할 수 있다. 필터 전·정렬 후 ordinal, span group과 flexible 분류를 관측한다. | 통과 — tie order를 관측 |
| 14 | beyond-limit 목록 순서 | `sets_to_grow` 정렬이 별도 `sets_to_grow_beyond_limit`까지 정렬한다고 착각할 수 있다. 두 목록의 alias 여부 및 각자 pre/post order를 기록한다. | 통과 — list별 추적 |
| 15 | 정수 분배의 잔여 단위 | 몫의 소수 부분을 무시하거나 같은 비율을 모든 set에 적용해 1 LayoutUnit 분배를 잘못 설명할 수 있다. 각 연산의 raw operands·C++ type·몫·나머지와 순차 잔여 budget을 기록하며 기존 arithmetic 경로를 대체하지 않는다. | 통과 — 정수 연산 보존 요구 |
| 16 | 제안과 commit 혼동 | item별 `item_incurred_increase`를 최종 변경으로 읽거나 group max merge를 놓칠 수 있다. item 제안, `planned_increase`, commit 전후 상태를 나눈다. | 통과 — 단계 별도 기록 |
| 17 | 간접 상태 변경 누락 | `IncreaseBaseSize` 내부 보정이나 indefinite growth-limit sync를 contribution event로 오인해 빠뜨릴 수 있다. setter 보정과 free-space 단계의 mutation을 별도 site로 포함한다. | 통과 — 간접 mutation 포함 |
| 18 | 비-intrinsic 후속 mutation 누락 | Maximize·flex·stretch 경로가 행 값을 다시 바꾸는데 contribution 단계만 보고 원인을 단정할 수 있다. 세 phase 및 `DetermineFreeSpace` 입력을 기록하거나 실제 `not reached` 근거를 남긴다. | 통과 — 후속 경로 포함 |
| 19 | geometry를 sizing state로 혼동 | cache offset·gutter·finalize가 sizing 값과 별개로 위치 결과에 영향을 줄 수 있다. set offset/track count와 cache/finalize snapshot을 같은 invocation에 연결한다. | 통과 — geometry 경계 포함 |
| 20 | 누락 event·과장된 완료 주장 | trace가 잘리거나 category가 결과를 바꿔도 정상처럼 보일 수 있고 단일 scene 원인을 제품 전체로 넓힐 수 있다. disabled category 대조, lost-event 검사, fresh-process 반복, 7-scene control 및 미확정 분류를 요구한다. | 통과 — 실패 시 `Incomplete`, 완료 확대 금지 |

## 결론

정적 source 조사로 계측 누락을 수정했고, 잘못 적용한 디스크 gate와 미확인 host 도구 전제를 바로잡은 뒤 최종 계획 전체를 서로 다른 20개 실패 관점에서 재검토했다. 마지막 host 확인에서 여유는 약 `400 MiB`, 동일 macOS target peak 크기는 미산정, `fetch`/`autoninja`/`gn`/`ninja`는 PATH에서 미발견이었다. 따라서 Chromium checkout·build·실행·runtime trace는 미수행이며 Blink 원인도 미확정이다. 이 계획 검토는 구현 검토나 실행 통과가 아니며 C11.4/C11 완료, 공식 `78/214`, 내부 계약 `0.1.0`을 변경하지 않는다.
