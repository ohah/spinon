# C11.4 · one-fit row-span 기존 all-zero/control-auto 입력 복구

**상태:** 계획 재검토 완료 · 구현 진행 중 · C11.4/C11 미완료 · 공식 완료 `78/214` 유지

**계획 검토:** [실패 관점 20개 · three-row/profile 경계 재검토](./c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md)

## 배경과 결손

병합된 [PR #1299 후속 fit-content row-span 계획](./c11-4-root-html-repeated-text-later-fit-content-row-span.md)은 fit-content 위치 2·3의 1,920개 Chrome 157 장면을 기본 Root HTML RuntimeSession에서 지원한다. 이 fixture에서 빈 explicit-row control의 computed `min-height`는 `auto`이고, 모든 span text item은 `.item { min-height:0 }`이다. Chrome 기준·RuntimeSession 실행·Android/iOS 시뮬레이터 smoke는 해당 입력을 지원 범위로 기록했다.

이후 [one-fit mixed minimum 계획](./c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md) 구현의 fail-closed 검사가 위 기존 입력도 거부한다. `spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log`에서 position 2 matrix와 같은 세션 recovery 테스트가 현재 `grid-auto-rows` 거부로 실패한다. 새 mixed path가 요구하는 `control:0` 조건을 기존 all-zero endpoint까지 무조건 적용한 것이 원인이다.

## 범위와 불변 조건

- 복구하는 입력은 기존 six-member track list, three-row one-fit row-span topology, fit-content 위치 2·3, empty explicit-row control의 computed `min-height:auto`, 모든 span item의 computed `min-height:0` 조합뿐이다. 나머지 list order·cap·alignment·text·placement 범위는 [PR #1299 계획](./c11-4-root-html-repeated-text-later-fit-content-row-span.md)의 1,920 scene과 동일하다.
- Style projection과 직접 `LayoutInput`을 받는 Layout admission 양쪽에서 이 입력만 기존 all-zero row-span 경로로 분류한다. 새로운 automatic-minimum 후보/profile이나 mixed-mask 계산에 연결하지 않는다.
- control이 `auto`이고 span item에 `auto`가 하나라도 있거나 혼합 mask인 입력은 계속 거부한다. six-row topology의 fit position 4–6은 span item이 모두 `0`이어도 control `auto`를 허용하지 않는다. one-fit mixed-mask의 모든 새 지원 입력은 explicit control `min-height:0` 조건을 유지한다.
- nonzero/intrinsic/계산식 minimum, 다른 fit 개수, 다른 topology, track list, owner/revision, CSS API 범위를 넓히지 않는다.
- 공개 API, FFI, 내부 계약 버전 `0.1.0`, C11.4/C11 완료 상태, 공식 `78/214`는 변경하지 않는다.

## 비교 모델과 판정

- 기준은 고정 Chrome 157 관측과 독립 관계 검사를 담은 [PR #1299 사전 비교](../spec/internal/evidence/c11-4-root-html-repeated-text-later-fit-content-row-span-precomparison-2026-11-09/README.md) 및 현재 저장소의 같은 입력 생성기다.
- 제품 판정은 `parsed_root_html_later_fit_content_positions_match_all_1920_chrome_scenes`의 1,920개 전체 geometry/order/placement 검사다. 일부 대표 장면으로 전체 matrix를 대체하지 않는다.
- atomic recovery 판정은 `parsed_root_html_later_fit_content_rejection_recovers_in_the_same_session`으로 확인한다. 잘못된 revision의 거부와 이후 position 2/3 all-zero legacy 입력의 동일-session 복구를 구분한다.
- 부정 대조는 one-fit auto-minimum의 explicit control `auto` 거부, control `auto`와 mixed span mask 거부, unsupported span minimum 거부, 기존 one-fit mixed-mask positive/recovery를 유지한다.
- Chrome oracle는 이미 고정된 동일 입력만 사용하며 새 CSS 동작·전체 CSS Grid 적합성 근거로 확대하지 않는다.

## 구현과 검토 관문

1. 계획의 서로 다른 실패 관점 20개를 구현 전에 기록한다. 이 계획은 기존 #1299 계약과 #1381 mixed-mask 경계를 함께 공격한다.
2. Style projection과 Layout admission에 각각 control `auto` + 모든 span item `0`인 기존 endpoint 전용 판별을 둔다. 판별은 fit position 2·3 및 three-row topology까지 확인한다. Layout 내부 helper는 control `0`인 신규 mixed path와 legacy all-zero path를 분리하고, legacy를 automatic-minimum 후보/profile로 표시하지 않는다. 다른 `control:auto` 후보와 six-row position 4–6에서의 all-zero 입력이 빠져나가는지 확인하는 RuntimeSession negative regression을 둔다.
3. 수정 전 현재-source 실패를 보존하고 수정 후 1,920 scene 및 same-session recovery 전체를 다시 실행한다.
4. one-fit uniform/mixed minimum rejection·recovery와 six-row position 4–6의 all-zero/control-auto 거부, two-fit row-span, auto-placement 회귀를 확인한다. 해당 기능의 장시간 full matrix는 이 좁은 분류 변경이 경로에 영향을 주는지 근거를 보고 실행 여부를 기록한다.
5. `cargo fmt --all -- --check`, 변경 crate의 Clippy 및 PR diff 30개 관점 검토를 기록한다. 변경 밖 baseline 오류는 분리한다.
6. 구현/runtime 동작을 계획 검토와 다른 20개 실패 관점으로 새로 검토한다. 병합 전 `spec/STATUS.md`, 내부 계약 0059, 기존 one-fit mixed 계획과 이 계획의 설명을 일치시킨다.
7. 구현 결과만으로 C11.4/C11, 일반 CSS Grid 또는 WPT 적합성을 완료 처리하지 않는다.

## 완료 판정

전체 1,920 scene과 same-session recovery가 통과하고, 기존 all-zero/control-auto 이외의 control-auto mixed/automatic input과 six-row position 4–6의 all-zero/control-auto input은 계속 거부되어야 한다. 해당 좁은 범위의 RuntimeSession·검토·문서 근거가 같은 PR에 있어야 한다.
