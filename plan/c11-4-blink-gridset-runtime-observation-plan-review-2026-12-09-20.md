# C11.4 Blink `GridSet` runtime 관측 계획 검토 · 2026-12-09

**검토 대상 계획 SHA-256:** `ccb059d833c27531ce445b94e436cffe4c7a4db25ea06e4267fa841a565d9069`

이번 검토는 12월 9일 host 재측정과 공식 문서의 read-only 조사를 기록한 최종 계획만 대상으로 한다. 이전 초안 hash의 검토는 현재 판정에 재사용하지 않았다. 아래 항목은 목표·비교 모델·실행 환경·계측 무결성·자원 gate·결론 경계를 각각 다른 실패 방식으로 대조했다. Chromium fetch/build 또는 runtime trace를 수행했다는 뜻은 아니다.

| # | 실패 경로 | 공격 및 확인 | 판정 |
|---:|---|---|---|
| 1 | 내부 원인 분석이 제품 기능으로 표시됨 | 계획은 Blink trace만 만들고 Spinon 알고리즘·API·C11.4 checkbox·공식 완료 수를 변경하지 않는다. | 통과 — 진단과 지원 계약 분리 |
| 2 | 제품 oracle가 바뀜 | Chrome 157은 기존 oracle, 고정 Chromium `content_shell`은 target 후보로만 구별한다. | 통과 — binary 역할 명시 |
| 3 | Mac 빌드 문서를 pinned 실행 자료처럼 오인 | macOS 안내는 host/toolchain 일반 조건에만 쓰고 pinned revision의 실제 source는 별도 hash 대조를 요구한다. | 통과 — 문서와 source revision 구분 |
| 4 | `blink_tests`와 단순 Content Shell을 혼동 | 공식 문서의 WPT용 `blink_tests` 설명을 기록하되 이 계획은 단순 Content Shell diagnostic이라 WPT runner를 포함하지 않는다. | 통과 — target 범위 유지 |
| 5 | 공식 문서에서 없는 크기를 추정 | macOS 문서가 target별 peak를 주지 않음을 확인하고, ChromiumOS 저장 공간 수치도 macOS에 적용하지 않는다. | 통과 — size estimate 미발명 |
| 6 | 새 free-space 값의 단위를 바꿈 | `df` KiB와 APFS container bytes를 각각 기록하고 역사 표본과 혼합하지 않는다. | 통과 — 현재 표본 재현 가능 |
| 7 | 가용 공간만으로 build 승인 | source/DEPS, same-target peak, 산출물 보존량, reserve가 없으므로 fetch/build는 계속 금지한다. | 통과 — 자원 gate 닫힘 |
| 8 | 공간 확보가 보호 대상 데이터를 삭제 | 계획은 Spinon 소스·증거, V8, simulator, 다른 프로젝트 파일을 공간 목적으로 삭제하지 않는다. | 통과 — 데이터 보존 계약 |
| 9 | 기존 로컬 checkout을 놓쳐 자원 추정을 반복 | 조사한 workspace/cache에서 `content/shell/BUILD.gn`과 Content Shell binary가 발견되지 않았다고 범위를 한정해 기록한다. | 통과 — 검색 범위 과장 없음 |
| 10 | 활성 빌드를 중단시키거나 공유 checkout을 건드림 | 현재 matching fetch/GN/Ninja/Content Shell process가 관측되지 않았고 실행 전에도 process·open-handle 확인을 요구한다. | 통과 — 동시 자원 사용자 확인 |
| 11 | 도구가 없다고 오판 | repo-local depot_tools revision과 clean 상태, `fetch --help` 성공을 확인하고 PATH 부재를 binary 부재와 구분한다. | 통과 — 도구 위치 정확 |
| 12 | 다른 revision의 Blink를 계측 | 고정 Chromium revision과 source/site inventory hash를 대조한 뒤에만 instrumentation을 허용한다. | 통과 — source drift 차단 |
| 13 | scene 범위의 cardinality 누락 | 네 mismatch와 positive control을 합친 고정 일곱 scene을 실행 전후 hash로 묶는다. | 통과 — 분모 고정 |
| 14 | GridSet row identity 오매핑 | range start·local/global ordinal·repeat offset·track count·axis를 invocation에 연결한다. | 통과 — 실제 row 근거 있음 |
| 15 | 집계 단위와 row 단위 혼용 | set aggregate base/limit 및 per-track normalized values를 동시에 저장한다. | 통과 — 값 단위 분리 |
| 16 | 정렬·분배 내부 순서 손실 | comparator tie, 원래 두 growth vector, batch/commit order와 integer quotient/remainder를 각각 기록한다. | 통과 — 원래 순서 보존 |
| 17 | 후속 sizing mutation 또는 trace event 손실 | commit 이후 phase/finalize를 관측하고 buffer·lost event·flush 검증 실패는 `Incomplete`로 처리한다. | 통과 — 누락 시 완료 금지 |
| 18 | instrumentation이 결과를 바꿈 | category-off/on과 baseline geometry를 비교하며 patch hash를 고정한다. | 통과 — 계측 영향 대조 |
| 19 | 한 번의 실행으로 원인을 단정 | 같은 scene의 fresh-process repeat를 요구하며 비결정 event/값은 원인 결론을 보류한다. | 통과 — 재현성 gate 있음 |
| 20 | CDP 노출 또는 결과 범위 과장 | fixture·CDP를 loopback에 제한하고, parity·관측이 부족하면 미확정으로 남긴다. Android/iOS·GPU·WPT·전체 CSS Grid는 완료로 확대하지 않는다. | 통과 — 실행면과 결론 제한 |

## 판정

최종 hash를 대상으로 20개 관점을 다시 확인했다. 실제 파일 경로를 대조해 계획의 상대 Markdown 링크 누락도 0건으로 정리했다. 현재 증거로 허용되는 다음 행동은 동일 target의 자원 근거를 read-only로 더 찾는 것뿐이다. 그 자료가 나오지 않으면 source fetch나 build를 하지 않으며, 이 계획 검토를 구현·root-cause 확인으로 기록하지 않는다.
