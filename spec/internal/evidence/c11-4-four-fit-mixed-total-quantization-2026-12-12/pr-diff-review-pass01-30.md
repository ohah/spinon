# C11.4 four-fit 잔여 행 선택 PR 변경분 검토 30관점

- 검토 대상 기준: `origin/main` `ed426b2cbc5d8f245b0b46de387727436a1cd9fb`
- 검토 대상 변경 commit: `876933f704a62a314050d1a2b048a189c9b8a593`
- 계획 SHA-256: `5bc4d9d6f271fbd11139285270e981435b0e6d6f575ef05900ea4225523a54b3`
- 구현/runtime 별도 검토: `implementation-review-pass05-20.md`
- 검토 범위: Rust row distribution, RuntimeSession fixture matrix, 고정 CFT 비교, 내부 계약·상태 대장·공개 로드맵 및 보존된 실행 증거

| # | 별도 실패 관점 | 확인한 근거와 판정 |
|---:|---|---|
| 1 | 무관한 사용자 변경이 기능 PR에 섞이는가 | 변경 경로 207개를 확인했다. 코드·계획·해당 C11.4 실행 증거·관련 명세만 포함하며, 다른 미커밋 파일과 evidence status snapshot은 제외했다. 통과. |
| 2 | 새 공개 API 또는 FFI가 추가되는가 | API/FFI 선언과 호출 경로 변경은 없다. 내부 CSS layout 결과 보정으로 범위가 제한된다. 통과. |
| 3 | 제한 profile을 전체 CSS Grid 지원으로 넓혀 말하는가 | 계획·README·0059·STATUS·roadmap 모두 특정 seven-row/four-fit mixed-minimum profile과 미완료 경계를 유지한다. 통과. |
| 4 | oracle revision이 결과와 혼동되는가 | 후보·대조 oracle은 CFT `157.0.8103.79`로 고정되어 있고 이전 public-geometry oracle cohort와 OS/font 환경 차이를 별도로 밝힌다. 통과. |
| 5 | candidate와 control 역할이 뒤바뀌는가 | pair manifest와 독립 검증이 20 candidate/20 control, scene identity와 선택 index를 대조한다. 통과. |
| 6 | candidate/control 입력이 다른 축까지 바뀌는가 | 전체 input projection hash가 pair별 자동 minimum 필드 외 동일함을 기록한다. 통과. |
| 7 | 기대 row 값이 결과에 맞춰 바뀌는가 | 고정 scene `36929`의 기대 `[640,1920,1920,2560,853,854,853]`와 기존 결과를 plan 및 원본 oracle에서 유지한다. 통과. |
| 8 | 총합이 row 선택 차이를 숨기는가 | 두 vector가 모두 9600 LayoutUnit이며 차이는 row 5/6에 한 단위다. 대상 합계와 row-level 배분을 따로 검증한다. 통과. |
| 9 | 변경 branch가 다른 row profile에도 발동하는가 | 조건은 7개 implicit row, fit-content 4개, spanning item, mixed minimum과 fractional implicit auto row를 함께 요구한다. 통과. |
| 10 | explicit row를 auto 후보로 오인하는가 | auto-row 검사에서 `row >= container.rows.len()`을 먼저 확인하고 반복 track-list index를 계산한다. 통과. |
| 11 | fractional auto 감지가 수치 정밀도를 잃는가 | 기존 `LayoutUnit` fractional 판정과 finite 값 검사 경로를 재사용한다. 정수 경계 회귀가 포함된다. 통과. |
| 12 | auto 우선순위가 더 큰 growth potential을 덮는가 | 정렬은 LayoutUnit growth potential 비교 후 auto 보조키를 적용한다. 더 큰 non-auto 후보 단위 회귀가 있다. 통과. |
| 13 | 선택 정렬 방향이 auto 우선순위를 뒤집는가 | 정렬 후 역순에서 잔여 후보를 뽑는 경로까지 unit test와 scene 36929 assertion으로 확인한다. 선택 row는 `[5]`다. 통과. |
| 14 | 같은 auto 상태의 기존 row 순서가 바뀌는가 | auto 보조키가 같으면 기존 row index 순서를 유지하며 non-auto tie 회귀로 고정한다. 통과. |
| 15 | 기존 `UpLaterTrack` 정책도 새 auto 정렬을 받는가 | comparator가 `UpLaterTrack`에서 auto 비교를 건너뛰는 분기를 유지하고 기존 정책 회귀를 실행한다. 통과. |
| 16 | residual mode가 total target까지 바꾸는가 | total `Nearest`와 residual `UpAutoLaterTrack`을 별도 타입으로 전달한다. four-fit mixed target nearest와 다른 profile의 기존 mapping을 테스트한다. 통과. |
| 17 | nearest total이 0.5 경계에서 바뀌는가 | `round()` 경계 및 인접 입력 단위 회귀가 있고 nonnegative LayoutUnit 입력만 허용한다. 통과. |
| 18 | eligible row나 cap 제한이 완화되는가 | fit-content rounded base limit과 성장 허용 경계를 유지하고 후보 eligibility reason을 trace에 기록한다. 통과. |
| 19 | residual 0 또는 후보 부족에서 부분 벡터가 게시되는가 | leftover가 음수이거나 후보 수보다 크면 `None`으로 닫고 복구 테스트를 둔다. 통과. |
| 20 | 합산·증가·float 변환 overflow가 포화값으로 통과하는가 | checked LayoutUnit cast, checked sum/add와 finite 범위 검사를 유지한다. 통과. |
| 21 | one-fit 보호 경로가 변하는가 | 2,880 paired one-fit matrix를 실행해 기존 candidate/control 결과를 확인했다. 통과. |
| 22 | three-fit 보호 경로가 변하는가 | 6,912 scene matrix를 실행해 기존 결과를 확인했다. 통과. |
| 23 | five-fit 우선 경로가 새 조건에 잡히는가 | five-fit 대표 residual guard를 별도 실행했고 구현 review가 분기 순서를 확인했다. 통과. |
| 24 | 균형 표본에 candidate가 빠지거나 중복되는가 | 고정 3,840 scene sample과 metadata를 독립 검사해 역할·분모를 확인했다. 통과. |
| 25 | 알려진 scene이 full chunk에서 누락되는가 | scene 36929가 chunk 04 범위에 있고 chunk 04의 11,520 scene 실행을 보존했다. 통과. |
| 26 | chunk 성공을 전체 138,240 scene 완료로 과장하는가 | chunk 01·04만 성공한 2/12 coverage이며 나머지 10개 chunk가 남았다고 모든 문서에 적었다. 통과. |
| 27 | public geometry 허용오차가 임의로 넓어지는가 | CFT row 허용오차 `0.01 CSS px`, frame `0 CSS px` 결과를 독립 verifier가 비교한다. 통과. |
| 28 | 거부된 입력 뒤 같은 RuntimeSession이 복구되지 않는가 | rejection/recovery fixture가 잘못된 revision 거부 후 유효 revision 결과를 검사한다. 통과. |
| 29 | fixture-only test가 기본 feature 결과로 오인되는가 | feature-on·feature-off `cargo test --no-run`을 별도로 기록한다. 이는 최종 APK/IPA artifact 부재 증명이 아님을 문서에 명시한다. 통과. |
| 30 | 명세·완료 상태·남은 범위가 서로 모순되는가 | 0059는 제한된 최종 tie 결과를 추가하고 API/FFI·admission·`0.1.0`은 유지한다. STATUS와 roadmap은 C11.4 미완료·`78/214`를 유지하며 Blink 원인·WPT·모바일/GPU parity를 미확정으로 둔다. 통과. |

## 판정과 남은 경계

이 30관점 검토에서 변경 코드와 문서 범위의 blocker는 발견하지 못했다. `rounding.rs`는 1,168줄로 300–500줄 권장 상한을 넘는다. 이번 변경은 staged row-rounding의 중앙 정책 선택과 trace/fallback orchestration 안에 머물며, 인접 계산은 이미 `layout_unit_total`, `mixed_minimum`, `fit_content_span_sizing`, `fit_content_span_distribution` 하위 모듈에 분리되어 있다. 이 변경에서 구조 전반을 옮기면 검증 대상과 source hash가 넓어지므로 PR 설명에 현재 책임 경계를 예외 사유로 기록한다.

원본 cargo stdout/stderr는 재현 hash 보존을 위해 바이트 그대로 둔다. 해당 raw log에는 Cargo test 이름 끝 공백과 종료 빈 줄이 있어 전체 artifact 포함 `git diff --check`가 log 파일에서만 경고한다. 소스·계획·명세·상태 대장·로드맵 diff 검사는 통과한다.

전체 oracle 138,240 scene, WPT, instrumented Blink runtime, Android/iOS 앱, GPU surface pixel readback은 이 PR에서 검증하지 않았다. 특히 Blink 내부 tie ordering은 미확정이다. C11.4/C11 완료로 처리하지 않는다.
