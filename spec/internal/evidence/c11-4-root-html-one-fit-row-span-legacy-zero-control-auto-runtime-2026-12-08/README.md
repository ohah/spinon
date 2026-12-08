# one-fit row-span control-auto 기존 입력 복구 근거

## 범위

PR #1381에서 추가한 one-fit mixed-minimum admission이 PR #1299의 기존 position 2·3 입력까지 거부하던 회귀를 복구한다. 허용되는 legacy endpoint는 세 implicit row topology, fit-content 위치 2 또는 3, 빈 explicit-row control의 computed `min-height:auto`, 나머지 span text item 전부의 computed `min-height:0` 조합뿐이다. mixed/automatic minimum profile, 공개 API·FFI, 내부 계약 숫자 버전은 바꾸지 않는다.

계획은 [복구 계획](../../../../plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto.md), [계획 실패 관점 검토](../../../../plan/c11-4-root-html-one-fit-row-span-legacy-zero-control-auto-plan-review-pass03-20.md), [기존 one-fit mixed 계획](../../../../plan/c11-4-root-html-repeated-text-row-span-one-fit-mixed-auto-minimum.md)에 기록했다. 계획 검토는 복구 계획 SHA-256 `2418a85a942ba1f4d61746bc7bfe761b72d3840481c0618bbd406a8cbc9e758f`를 대상으로 한다. 별도 [구현/runtime 실패 관점 검토 20개](./implementation-runtime-review-20.md)는 계획 검토를 재사용하지 않는다.

고정된 기준 입력과 변경 source 파일의 checksum은 [source revision manifest](./source-revision.json)에 있다. 회귀를 만든 baseline 실패 두 건은 [분리 보존 로그](../c11-4-root-html-minmax-calc-minimum-runtime-2026-12-08/isolated-fit-content-regressions.log)에 있다.

## 실행 근거

기준은 저장소에 고정된 Chrome 157 관측 자료다. 현재 source에서 새로 실행한 행렬의 원본 출력과 플랫폼 target 컴파일·lint 출력은 이 디렉터리에 둔다.

| 검사 | 결과 | 원본 |
|---|---:|---|
| 기존 position 2·3 전체 legacy RuntimeSession scene | 1,920/1,920 통과 | [원본 로그](./legacy-1920-runtime.log) |
| 기존 one-fit automatic-minimum 인접 행렬 | 2,880/2,880 통과 | [원본 로그](./automatic-minimum-2880-runtime.log) |
| six-row position 4–6 인접 행렬 | 4,320/4,320 통과 · 255.70초 | [원본 로그](./positions-4-6-4320-runtime.log) |
| control-auto + mixed span minimum 거부 | 통과 | [원본 로그](./control-auto-mixed-rejection.log) |
| six-row position 4 all-zero/control-auto 거부 | 통과 | [원본 로그](./six-row-all-zero-rejection.log) |
| 기존 거부 뒤 같은 RuntimeSession 복구 | 통과 | [원본 로그](./legacy-same-session-recovery.log) |
| unsupported automatic minimum / position 4 거부 | 통과 | [원본 로그](./auto-minimum-rejection.log) |
| one-fit mixed-minimum positive 대조 | 통과 | [원본 로그](./mixed-positive.log) |
| mixed-minimum 거부 후 같은-session 복구 | 통과 | [원본 로그](./mixed-same-session-recovery.log) |
| Style projection regression | 5/5 통과 | [원본 로그](./projection-focused.log) |
| 3-row position 2/3 전용 Layout predicate | 통과 | [원본 로그](./layout-position-boundary.log) |
| Layout minimum mask/missing-node 단위 검사 | 2/2 통과 | [원본 로그](./layout-minimum-mask.log) |
| Android ARM64 Rust target | 통과 | [컴파일 로그](./android-rust-check.log) |
| iOS Simulator Rust target | 통과 | [컴파일 로그](./ios-simulator-rust-check.log) |
| Android ARM64 fixture-test feature Rust target | 통과 | [컴파일 로그](./android-fixture-rust-check.log) |
| iOS Simulator fixture-test feature Rust target | 통과 | [컴파일 로그](./ios-fixture-rust-check.log) |
| Rust formatter | 통과 | [rustfmt 로그](./rustfmt-final.log) |
| 변경 crate 기본 Clippy | 통과. 기존 `unneeded_wildcard_pattern`만 명령에서 제외 | [로그](./clippy-default.log) |
| fixture-test Clippy strict | 기존 테스트 helper `too_many_arguments` 2곳에서 중단 | [원본 실패](./clippy-fixture.log) |
| fixture-test Clippy baseline 예외 실행 | 통과. 위 두 baseline lint와 기존 `unneeded_wildcard_pattern`만 제외 | [로그](./clippy-fixture-baseline-exception.log) |

이 검사를 통과한 뒤 새로 지원하는 범위를 추가하지 않고, 기존 one-fit 1,920 장면과 인접 automatic/mixed profile·six-row 4,320 장면의 회귀 경계를 고정했다.

## 제한과 미실행 범위

- 이번 변경이 좁은 admission 분류만 바꾸므로 120,960-scene 전체 mixed-minimum matrix는 실행하지 않는다. 새 mixed sizing 알고리즘이나 계산은 변경하지 않는다.
- Android/iOS 앱에 이 exact 1,920-scene legacy input을 직접 실행하는 fixture route가 없다. 두 모바일 Rust target compile은 실행했지만, 기본 앱 화면 smoke를 이 Grid 회귀 근거로 세지 않는다.
- 전체 CSS WPT, 실기기, 하드웨어 GPU, iOS Metal surface pixel readback은 실행하지 않았으며 이 bounded slice에서 주장하지 않는다.
- 전체 C11.4/C11, 일반 CSS Grid 또는 공개 CSS support 완료를 선언하지 않는다. 공식 `78/214`, C11.4/C11 미완료와 내부 numeric contract `0.1.0`을 유지한다.
