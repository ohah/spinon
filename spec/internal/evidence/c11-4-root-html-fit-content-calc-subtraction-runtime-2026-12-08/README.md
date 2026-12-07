# C11.4 parsed Root HTML `fit-content(calc(% - px))` 구현·실행 근거

**상태:** 제한 구현과 시뮬레이터 검증을 feature branch에서 수행했고 [PR #1399](https://github.com/ohah/spinon/pull/1399)가 `2026-12-07T22:09:29Z` Rebase and merge됐다. merge SHA는 `0e51985153e0279f7ea1b8e405cccb9a6a7c2d18`이다. 이 기록은 해당 bounded slice의 근거이며 상위 C11.4/C11은 미완료다. 공식 완료 수 `78/214`와 내부 숫자 계약 `0.1.0`을 유지한다.

## 고정 입력과 비교 모델

- Chrome 기준은 `158.0.8127.108`, macOS 26.5.1 arm64, viewport `1280×633`, DPR 1이다. CSS 입력·실행 파일 hash와 여덟 oracle row는 [사전 비교 기록](../c11-4-root-html-fit-content-calc-subtraction-precomparison-2026-12-08/README.md)에 있다.
- 여덟 oracle row는 기본 geometry 여섯 scene, 동등 author operand 순서 alias 한 scene, 기존 50px minimum contribution이 16px fit-content cap보다 우선하는 floor control 한 건이다. 제품 RuntimeSession은 일곱 input scene을 실행하고 floor는 독립 layout regression으로 검사한다.
- 허용 계산식은 Stylo typed AST `Sum(Percentage(p), Negate(LengthPx(l)))`이며 `p`와 `l`은 유한한 0 이상 값이다. 관측된 `calc(50% - 4px)`와 `calc(-4px + 50%)`는 같은 AST로 정규화된다. 다른 AST, 일반 CSS admission, 임의 Grid topology, 전체 `calc()`는 포함하지 않는다.

## Rust 검증

현재 소스에서 아래 focused 실행과 formatter가 통과했다. 전체 workspace test suite 결과로 확대하지 않는다.

| 게이트 | 결과 |
| --- | ---: |
| `spinon-style` subtraction cascade tests | 2/2 |
| `spinon-style-to-layout` fit-content calc projection | 5/5 |
| `spinon-layout` calc boundary/profile tests | 9/9 |
| fixed-minimum contribution floor regression | 1/1 |
| fixture-enabled `spinon-runtime`의 일곱 scene geometry·typed AST·revision-key 검사 | 1/1 |
| `cargo fmt --all -- --check` | 통과 |
| feature-scoped RuntimeSession Clippy | 통과 |
| fixture-enabled FFI Clippy | 통과 |

명령과 출력은 [현재 focused 실행 로그](./native-focused-tests-current-pass01.log)에 기록했다. 기본 `-D warnings` 검사에서는 변경하지 않은 `raw_style.rs:75`, `named_line/implicit.rs:59`, `spinon-image/src/decode.rs:240,245`의 기존 lint가 실패했다. scoped Clippy는 이 네 lint만 CLI에서 허용하고 `deprecated` 경고도 CLI 범위에서 분리해 실행했다. 저장소 소스에 lint 예외를 추가하지 않았다. 더 넓은 crate suite나 CI는 이번 검증에서 실행하지 않았다.

## Android AVD

- Android API 37 ARM64 AVD에서 opt-in 앱 fixture route를 실제 V8 기반 HostDocument→Stylo→Taffy→render 경로로 실행했다. AVD의 그래픽 backend는 가상 장치 렌더러이므로 hardware GPU 근거가 아니다.
- [실행 로그](./android-avd/pass02-recovery-pass.log)는 `status=0`, `scenes=7`, `same_runtime_session=1`, revision `1 → 2(두-track 입력 거부) → 3(복구)`를 기록한다. cyclic column/row, definite·small basis, zero/negative cap, alias scene의 typed calc와 root/item/content frame이 모두 포함된다.
- [화면 캡처](./android-avd/pass02-recovery-screen.png)는 1080×2400 앱 성공 보고 화면이다. Grid surface pixel 비교나 PixelCopy 결과는 아니다.
- 이전 `pass01` 실패 로그와 캡처도 보존했다. 원인은 이전 `% + px` positive oracle의 기대 frame을 subtraction 비교에 재사용한 검증 입력 오류였다. Chrome 158의 고정 subtraction 기대값으로 갱신한 뒤 같은 opt-in route를 다시 실행해 통과했다. 이를 제품 회귀나 간헐 오류로 분류하지 않는다.

## iOS Simulator

- iPhone 17 Pro, iOS 26.2 Simulator에서 같은 opt-in V8 app route를 실행했다. [최종 pass03 로그](./ios-simulator/pass03-recovery.log)는 Unified Logging 제한 때문에 세 부분으로 나뉜다. 순서대로 재조립한 [보고서](./ios-simulator/pass03-recovery-report-reconstructed.txt)는 1,591자이며 일곱 scene, 동일 세션, revision `1 → 2 → 3` 검사를 통과했다.
- [화면 캡처](./ios-simulator/pass03-recovery-screen.png)는 앱 성공 보고 화면이다. iOS Metal surface readback, compositor 제출 후 pixel comparison, 실기기 결과는 측정하지 않았다.
- iOS fixture-test build log는 [pass03 build](./ios-simulator/build-pass03.log)에 있다. 기존 deprecated Atomic API, duplicate Metal layer symbol, AppIntents metadata 관련 build warning은 남아 있지만 build는 성공했다.

## 기본 artifact와 fixture 경계

기본 빌드와 fixture-test positive control을 구분했다. 여기의 정적 archive와 Debug APK는 Release 앱 용량이나 Store 산출물 검증이 아니다.

| 대상 | hash 또는 검사 | 결과 |
| --- | --- | --- |
| Android 기본 Debug APK | `cb94cdadb08003a0daf952be049ff6927db8299fa087d9fd562d46a9e9aca409` | native fixture symbol·payload marker 0건, `classes.dex`와 `classes2.dex`에서 adapter/method/route descriptor 0건 |
| Android opt-in positive control | fixture-enabled APK `d3adf16e7194d20c2992e905616f5af9e58f6cc73ac0e973514988e997ece756` | 앱 route에서 일곱 scene과 실패 후 복구가 통과했고 native marker·symbol이 존재함 |
| iOS 기본 `libspinon_ffi.a` | `c7849436f0699cb0a683214d5ed5d8084ca166c4d9498390136f17b36cef96ca` | recovery symbol·성공 payload·scene marker 0건 |
| iOS 기본 Simulator app executable | `c2d06ff5ef573ad8d5915efefe36b058075fefddb8ffb024c88b36e6bf5e13a2` | recovery route·symbol·payload marker 0건 |
| iOS fixture-enabled positive control | fixture archive `66a7e85aed3c3ff39c70d671dcab515bf119a2e9c33af645ced46461fa43b3b7`, app executable `3b02bf26958f3c0b891bbc35542c72c133c6c285b6cb58f64ff522a31cb59d0e` | opt-in app route에서 일곱 scene recovery report 확인 |

기본 Android DEX와 native scan은 [검사 로그](./artifact-boundary/android-default-dex-scan.log), iOS 기본 archive/app scan은 [검사 로그](./artifact-boundary/ios-default-marker-scan.log)에 있다. fixture-enabled native positive-control marker는 [문자열 scan](./artifact-boundary/fixture-enabled-strings.log)과 [symbol scan](./artifact-boundary/fixture-enabled-symbols.log)에 있다. Android 어댑터 소스 디렉터리는 Gradle fixture-test flag가 켜질 때만 source set에 추가된다. 이 artifact 확인을 전체 플랫폼 release packaging 검증으로 확대하지 않는다.

## 소스 식별과 검토

- 현재 source input tree SHA-256은 `32a2bb1b7bc28355b49110052fe7cf8168c5ddc97543ba16421a7f1b5cef6605`다. 파일별 hash와 base HEAD `8569ff04af3418614ce759fb98bce9519298f1b7`은 [source manifest](./source-manifest.json)에 기록했다.
- 계획 hash `59cfe43f712a632dc1772f44ed6a02c6c4f88b939b9c9506bc0ae4953878614d`에 대한 현재 계획 실패 관점 20개는 [pass04 계획 검토](../../../../plan/c11-4-root-html-fit-content-calc-subtraction-plan-review-pass04-20.md)에 둔다. [pass03 기록](../../../../plan/c11-4-root-html-fit-content-calc-subtraction-plan-review-pass03-20.md)은 직전 계획 hash의 이력을 위해 보존한다.
- 같은 source tree를 대상으로 한 별도 implementation/runtime 실패 관점 20개는 [구현/runtime 검토 pass01](./implementation-runtime-review-20-pass01.md)에 둔다. 계획 검토와 구현 검토의 관점은 서로 다른 항목이다.
- 매우 큰 percentage와 40,000,000px content를 사용한 별도 Chromium layout-ceiling 관측은 [HTML fixture](./resolver-cap-boundary/chrome-large-calc.html)와 [관측 JSON](./resolver-cap-boundary/chrome-large-calc-observation.json)에 있다. 실행기는 `HeadlessChrome/158.0.0.0`이며 이 결과는 pinned Chrome 158.0.8127.108 oracle 행이나 Spinon 성공 scene으로 세지 않는다.

## 남은 범위

- 고정된 사전 비교 외 WPT 후보를 Spinon에서 실행하지 않았다. 이 slice는 WPT 적합성 판정이 아니다.
- Android 실기기, 하드웨어 GPU, iOS 실기기, Metal surface pixel readback과 compositor 이후 pixel comparison을 하지 않았다.
- 전체 CSS Grid, 임의 DOM/Grid topology, 외부 CSS loading, 일반 author stylesheet admission, 일반 `calc()` AST, 전체 C11.4/C11, 전체 suite, Release artifact, CI는 미검증이다.
- PR diff 검토 30개는 PR 생성 후 실제 diff에서 별도로 수행한다. Tailnet 미리보기는 [동기화 보고서](./tailnet-sync-report.md)의 HTTP hash와 에이전트 브라우저 경로 확인으로 최신 문서를 검증했다. GitHub Pages는 배포하지 않았다.
