# C11.4 기본 Root HTML `minmax(calc(), max-content)` 실행 근거

## 범위

fixture `tests/fixtures/css/c11/root-html-grid-minmax-calc-minimum-runtime.html`은 1,995 bytes이며 SHA-256은 `b6f5d6e18d5f051acd44fd46dc991292f4348fe69ab7b1d489aadef4e868a34b`다. Chrome 158 비교와 CSS Grid 2025 CRD 기반 기대값은 [사전 비교](../c11-4-root-html-minmax-calc-minimum-precomparison-2026-12-08/README.md)에 있다.

기본 parsed Root HTML `RuntimeSession` 테스트는 네 장면의 root/item/payload frame, typed track, 최종 used track list를 검사한다. 열 cyclic/control은 `[columns:24px rows:10px]`, 행 cyclic/control은 `[columns:10px rows:22px]`다. 잘못된 calc 환경 revision을 거부하고 동일 session의 새 환경 revision에서 회복한다. 이 trace는 Taffy 내부 intrinsic/final sizing 호출 순서를 증명하지 않는다.

## 모바일 실행

모바일 Debug 빌드 시점의 입력 목록과 SHA-256은 [빌드 시점 source manifest](./source-inputs-build-snapshot.sha256)에 있고 manifest SHA-256은 `15b4e113db708fe23a01f93bb293aeb3d52835a47c209ef4ef85dd4554f646bf`다. 입력 파일 hash는 현재 candidate source와 일치한다. Android recovery 로그 분할기의 supplementary Unicode 경계 회귀는 [host harness 결과](./android-log-chunk-boundary-host-test.txt)에 있다. Android/iOS 기본·fixture-test Debug 빌드는 새 manifest로 완료됐고 모두 성공했다. 각 기본/opt-in 산출물 경계와 marker 포함 여부는 아래 기록에 있다.

Android API 37 ARM64 AVD와 iPhone 17 Pro / iOS 26.2 Simulator에서 opt-in Root HTML 화면 route를 실행했다. 양쪽 모두 fixture hash, `layout=ready`, `boxes=14`, root frame 72 CSS px, `draw presented`를 기록했다. [Android route 로그](./android-root-html-render-current-logcat.txt)와 [iOS route 로그](./ios-root-html-render-current.log)는 asset과 실제 route 실행을 연결한다. [Android 캡처](./android-wgpu-surface-current.png), [iOS 캡처](./ios-wgpu-surface-current.png)는 Chrome과 같은 네 개 scene의 시각 확인 자료다.

별도의 opt-in recovery route는 FFI로 같은 RuntimeSession에서 `fit-content(calc())` 14개와 신규 `minmax(calc())` 4개 장면을 실행한다. [Android recovery 로그](./android-recovery-current-logcat.txt)와 [iOS recovery 로그](./ios-runtime-recovery-current.log)의 6–7번째 report chunk에 거부·복구 revision, 네 장면 frame과 used track이 들어 있다. [Android recovery 화면](./android-recovery-screen-current.png)과 [iOS recovery 화면](./ios-recovery-screen-current.png)도 저장했다. 이 recovery 경로의 scene 출력은 RuntimeSession 검증 결과이며 화면 route가 각 track을 직접 출력했다는 의미는 아니다. 이전 Android 단일 로그가 잘린 원본은 [절단 로그](./android-runtime-recovery-truncated-before-fix-logcat.txt)에 보존했다.

Android AVD는 `ro.kernel.qemu=1`이며 ANGLE/Vulkan/SwiftShader software renderer를 사용한다. iOS는 Simulator Metal이다. 캡처는 하드웨어 GPU, 실기기, raw surface pixel readback 또는 compositor 뒤 pixel parity 근거가 아니다.

## Artifact 경계

기본 Debug build와 opt-in Debug build는 같은 출력 경로를 재사용하므로 별도 순서로 검사하고, 덮어쓰기 전에 hash와 asset/route 포함 여부를 기록했다. 기본 Android APK와 iOS app에서 fixture asset·route marker는 없고, positive control에는 둘 다 있다. 세부 hash와 build flag는 [Android 기본](./android-default-artifact-boundary.txt), [Android opt-in](./android-fixture-test-artifact-boundary.txt), [iOS 기본](./ios-default-artifact-boundary.txt), [iOS opt-in](./ios-fixture-test-artifact-boundary.txt)에 있다. [기본 APK 내용](./android-default-apk-contents.txt), [기본 DEX marker 검사](./android-default-route-strings.txt), [opt-in APK 내용](./android-fixture-apk-contents.txt), [opt-in DEX route 문자열](./android-fixture-route-strings.txt)도 보관한다.

이 검사는 Debug configuration의 기본/opt-in 경계다. Release APK/IPA는 검사하지 않았다.

## Rust 검증

| 검증 | 결과 |
| --- | --- |
| `cargo test --locked -p spinon-style root_html_minmax_calc_minimum` | 2 passed |
| `cargo test --locked -p spinon-style-to-layout root_html_minmax_calc_minimum` | 3 passed |
| `cargo test --locked -p spinon-layout root_html_minmax_calc_minimum` | 3 passed |
| `cargo test --locked -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test root_html_grid_minmax_calc_minimum` | 2 passed; 모듈 분리 뒤 재실행 |
| 기존 opt-in cyclic minmax projection 회귀 | 3 passed |
| `cargo test --locked -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test parsed_root_html_fit_content_calc_subtraction_matches_chrome_geometry` | 1 passed |
| `cargo check -p spinon-ffi --features c04-runtime-gpu-fixture-test` | passed; 기존 `Atomic::fetch_update` deprecated warning 1건 |
| `cargo fmt --all -- --check` | passed |
| 관련 crate scoped Clippy | layout/runtime strict `-D warnings` 통과; 기존 style/style-to-layout/FFI lint만 좁게 제외 |

전체 fit-content regression의 두 테스트는 `origin/main`에서도 재현된 기존 실패다: 1,920-scene matrix의 `grid-auto-rows` unsupported computed value와 same-session rejection recovery. [분리 실행 로그](./isolated-fit-content-regressions.log)에 있으며 이 기능의 통과 수에 포함하지 않는다. 전체 workspace test 또는 전체 CSS 적합성 결과를 주장하지 않는다.

## 검토와 남은 한계

- [계획 적대 검토 pass03 20관점](../../../../plan/c11-4-root-html-minmax-calc-minimum-plan-review-pass03-20.md)
- [구현·실행 적대 검토 20관점](../../../../plan/c11-4-root-html-minmax-calc-minimum-implementation-review-20.md)
- [구현·실행 재검토 pass02 20관점](../../../../plan/c11-4-root-html-minmax-calc-minimum-implementation-review-pass02-20.md)
- [PR 변경분 적대 검토 30관점](../../../../plan/c11-4-root-html-minmax-calc-minimum-pr-diff-review-30.md)
- 기본 Root HTML 단계에서 검증한 것은 네 고정 입력뿐이다. 임의 `minmax(calc())`, 일반 Grid 문법 또는 WPT 적합성을 주장하지 않는다.
- Taffy 내부 intrinsic max-content pass와 final definite pass의 정확한 호출 순서는 현재 trace로 미확정이다.
- Android 하드웨어 GPU, iOS 실기기, Metal drawable pixel readback, Release 산출물 및 일반 WPT runner는 미검증이다.
- C11.4/C11은 미완료다. 공식 완료 수 `78/214`와 internal contract `0.1.0`을 유지한다.
