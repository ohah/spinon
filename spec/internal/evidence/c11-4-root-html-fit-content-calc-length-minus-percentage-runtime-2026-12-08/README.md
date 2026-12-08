# C11.4 parsed Root HTML `fit-content(calc(px - %))` 구현 실행 근거

**상태:** PR 전 구현 후보 · **기준 커밋:** `2723be2a83b38dc1afc0dd2978aa2c413dd75b8d` · **코드 diff SHA-256:** `ed22fb34585192f6e009ee88977d53ab620b83f4f36a08d5d21fedf6c75d1054` · **실행일:** 2026-12-08

## 구현 범위

허용 AST는 `Sum([Percentage(p <= 0), LengthPx(l >= 0)])`이고 두 계수 모두 유한해야 한다. Cascade, style projection, `LayoutInput` 검증은 같은 canonical shape를 허용하며 계산식 문자열을 별도로 parse하지 않는다. 기존 exact Root HTML topology·owner/property/axis 검증을 유지한다. 양수 percentage, 음수 length, 비정규 operand order, 비유한 값, 여분·중첩 항은 거부한다.

Chrome 158 사전 비교는 8개 장면이다. 기본 RuntimeSession accepted denominator는 신규 `px - %` 7 scene이며, 직전 `% - px` 7 scene은 인접 회귀로 함께 실행한다. 여덟 번째 fixed-minimum control은 single-item Root HTML admission 밖에서 독립 layout test로만 확인한다. 40px basis의 `calc(30px - 25%)`는 20px이며, 50px automatic minimum contribution이 20px fit-content cap보다 큰 별도 Taffy control에서 보존됐다.

## 검증 결과

- Chrome 158 고정 oracle: [사전 비교·환경·기대값](../c11-4-root-html-fit-content-calc-length-minus-percentage-precomparison-2026-12-08/README.md). 7개 후보 scene의 root/item/content geometry는 각 축별 최대 절대 오차 `0.02 CSS px` 기준으로 비교했다.
- Rust focused suite: 총 26개 관련 테스트 통과. style 4+1, layout 10+3, style-to-layout 6, RuntimeSession 1, FFI invalid-output recovery 1. `cargo fmt --all -- --check`도 통과했다. 전체 workspace 테스트를 실행한 결과는 아니다. 원본은 [`rust-focused-tests.log`](./rust-focused-tests.log)다.
- RuntimeSession은 14개 장면을 한 번에 확인했다. 로그의 `candidate_scenes=7`, `prior_regression_scenes=7`, `same_runtime_session=1` 및 revision `2 → 3(거부) → 4(복구)`를 확인했다.
- Android API 37 ARM64 AVD route는 `status=pass`, 14 scene을 기록했다. [화면](./android-avd/runtime-screen.png) · [전체 log](./android-avd/runtime.log). iPhone 17 Pro / iOS 26.2 Simulator route도 `status=pass`, 동일한 14 scene과 revision recovery를 기록했다. [화면](./ios-simulator/runtime-screen.png) · [전체 log](./ios-simulator/runtime.log).
- 모바일 앱 route는 opt-in JNI/FFI verifier에서 RuntimeSession geometry를 계산하고 결과 요약을 OS TextView/UILabel에 표시한다. 첨부 화면은 PASS 상태 UI이며 14개 Grid scene의 GPU 화면 캡처가 아니다. layout/frame 비교는 RuntimeSession log와 Chrome 사전 비교에서 판정한다.
- Android/iOS fixture 활성·비활성 APK/native/static-library 검사 결과와 해시는 [artifact boundary](./artifact-boundary/README.md)에 기록했다. 각 활성 산출물에서 fixture marker가 검출됐고, 비활성 산출물에서는 DEX, `.so`, `.a`, iOS executable에서 모두 검출되지 않았다.
- Android 화면의 revision 숫자가 실제 log와 맞지 않던 문구를 숫자 없는 설명으로 바꾸고 fixture route를 다시 실행·캡처했다. 이전 캡처는 [superseded](./android-avd/superseded/runtime-screen-before-copy-fix.png)에 보존했고, 재실행 화면에는 정확한 통과 상태와 같은 RuntimeSession의 신규 7개·회귀 7개가 표시된다.

## Clippy 결과와 범위 밖 baseline

strict Clippy 실행은 변경하지 않은 기존 코드에서 막혔다. 첫 오류는 `spinon-style/src/stylesheet_registry/raw_style.rs:75`의 `clippy::needless_bool`이다. 별도 재실행에서 style-to-layout의 `clippy::unneeded_wildcard_pattern`, `spinon-image`의 `clippy::chunks_exact_to_as_chunks`, runtime test helper 두 곳의 `clippy::too_many_arguments`, FFI presentation의 deprecated `Atomic::fetch_update`도 확인했다. 해당 baseline lint만 명령 인자로 제외한 scoped Clippy는 style, style-to-layout, layout, runtime, FFI 전부 완료됐다. 저장소 소스에 lint 예외를 추가하지 않았다. [strict 실행](./clippy.log) · [scoped 실행](./clippy-known-baseline-lints-allowed.log) · [FFI baseline deprecation 제외 실행](./clippy-ffi-known-baseline-deprecation-allowed.log).

## 미측정 및 완료 한계

- Android는 API 37 ARM64 AVD, iOS는 Simulator다. Android PixelCopy, iOS Metal surface readback, compositor 이후 pixel parity, 실기기와 hardware GPU는 측정하지 않았다.
- Android SDK processing은 SDK XML v4 및 Android Gradle Plugin 8.13.2 / compile SDK 37.2 경고를 냈지만 빌드는 성공했다. 재현 가능한 원본 로그는 artifact-boundary 하위에 보존했다.
- 전체 WPT, 임의 CSS math·Grid topology, 전체 CSS Grid, C11.4/C11, 공개 CSS 지원, Release 앱 용량은 이 실행 범위가 아니다.
- 이 후보는 PR 전이며 공식 상태 `78/214`, C11.4/C11 상위 미완료, 내부 계약 `0.1.0`을 유지한다. CI나 merge 결과는 아직 없다.
