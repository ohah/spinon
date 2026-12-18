# C11.4 `minmax(calc())` 뺄셈 runtime 검증

## pass02 격리 source 검증 — 2026-12-18

**2026-12-19 KST 후속:** runtime 전체 feature suite가 755/773 통과·15 실패·3 ignored로 끝났다. 새로 관측된 실패 8개는 깨끗한 기준 커밋에서 각각 재생해 같은 assertion 결과를 확인했다.

pass01 기록의 source manifest가 바뀐 `crates/spinon-style/src/stylo_dom/cascade/incremental/grid/auto_repeat.rs` caller를 포함하지 않은 것을 발견했다. pass02는 이를 포함해 26개 소스 파일을 고정하고, 후보 격리 clone과 현재 작업 파일의 bytes/hash가 모두 같음을 확인했다. [source manifest](./implementation-source-manifest-pass02.json) · [결과 receipt](./pass02-results.json).

집중 테스트는 cascade 4/4, projection 5/5, layout 4/4, RuntimeSession 2/2다. CFT sidecar에 의존하던 기존 테스트를 별도 opt-in feature로 옮긴 뒤 sidecar 없는 기본 feature 2/2와 sidecar를 넣은 positive control 40/40을 확인했다. 새 test-only feature 변경을 포함한 source tree SHA-256은 `5b069c656b56ec3de2747c80130a96067c70242883f780706051d37ab4c5e0a5`다.

넓은 검증은 아직 green이 아니다. style suite는 후보 315/318, clean baseline 313/316이며 같은 세 테스트가 실패했다. layout suite는 603/605이고 두 실패를 baseline에서도 재현했다. style-to-layout 전체 suite는 후보 505/517로 끝났고, 관측한 12개 실패를 clean baseline에서 각각 다시 실행해 12/12 재현했다. runtime full feature suite도 755/773 통과, 15 실패, 3 무시로 종료됐다(12,747.96초). 이 15개 실패를 clean baseline에서 각각 재실행해 같은 assertion 결과를 15/15 재현했다. 따라서 관측한 style-to-layout/runtime 실패 27개 중 후보 전용 실패는 없지만, 두 suite는 non-green이라 완료 근거가 아니다. 선택한 기준 재실행은 미관측 경로의 결함 부재를 증명하지 않는다. strict Clippy는 baseline `needless_bool`에서 실패하고, lint allowance 진단도 별도 `spinon-image` lint에서 실패했다. [후보/기준·실행 로그](./pass02-results.json) · [실패 27개 기준 재실행 receipt](./pass02-failure-baseline-replays.json) · 신규 runtime 기준 재실행 로그 (`pass02-baseline-new-runtime-failures.log`; 로컬 근거 파일).

아래 Android/iOS·기본/opt-in artifact 로그는 이전 mixed-worktree 실행에서 수집한 pass01 플랫폼 smoke다. pass02의 정확한 격리 source snapshot에서 native 빌드·실행을 다시 하지 않았으므로 pass02 플랫폼 확인으로 세지 않는다. Android 기록은 API 37 AVD/SwiftShader이고, iOS 기록은 Simulator Metal present다. surface pixel readback, 실기기, hardware GPU, WPT 적합성, Release artifact는 검증되지 않았다.

[구현/runtime 실패 관점 검토 pass02 20개](./implementation-runtime-review-pass02-20.md)는 pass02 manifest 및 hash를 대상으로 한다. 판정은 PASS 14 / PARTIAL 6 / BLOCKER 0이며, 넓은 suite와 Clippy가 non-green이라 이 slice를 완료로 보지 않는다. pass01 구현/runtime 검토 (`implementation-runtime-review-20.md`; 로컬 보존)는 이전 source hash에만 적용되는 역사적 기록이다.

## Android API 37 ARM64 에뮬레이터 — pass01 mixed-worktree smoke

- 기기: `sdk_gphone64_arm64`, Android API 37, `arm64-v8a`
- opt-in 빌드: `SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 ./gradlew :app:assembleDebug`
- 앱 경로: `dev.spinon.bootstrap/.MainActivity`에 `spinon_c11_4_root_html_minmax_calc_subtraction_fixture_test=true` 전달
- HTML 에셋: 2,831 bytes, SHA-256 `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`
- 결과: 기본 Root HTML layout `ready`, `boxes=26`, 전체 root `411.42856×144` CSS px; 기본 draw/present `status=0`, `boxes=26`
- 렌더러: ANGLE / Vulkan SwiftShader 소프트웨어 렌더러. GPU 하드웨어 성능 증거로 해석하지 않는다.
- 화면: Android 실행 캡처 (`android-api37-arm64-screenshot.png`; 로컬 근거 파일)
- 주요 원시 로그: Android 실행 로그 (`android-api37-arm64.log`; 로컬 근거 파일)

## iOS Simulator — pass01 mixed-worktree smoke

- 기기: iPhone 17 Pro Simulator, iOS 26.2, viewport `402×778` CSS px, scale `3`
- opt-in 빌드: `SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 xcodebuild ... SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 CODE_SIGNING_ALLOWED=NO build`
- 앱 실행 인자: `--spinon-c11-4-root-html-minmax-calc-subtraction-fixture-test`
- HTML 에셋: 2,831 bytes, SHA-256 `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`
- 결과: 기본 Root HTML layout `ready`, `boxes=26`, 전체 root `402×144` CSS px; Metal renderer와 기본 draw/present `status=0`, `boxes=26`
- 화면: iOS 실행 캡처 (`ios-26.2-iphone17pro-screenshot.png`; 로컬 근거 파일)
- 주요 원시 로그: iOS 실행 로그 (`ios-26.2-iphone17pro.log`; 로컬 근거 파일)

플랫폼 앱 로그는 고정 HTML을 기본 Root HTML → cascade → projection → layout → renderer 경로로 실행해 전체 문서가 준비되고 그려졌음을 확인한다. 모바일 앱 로그는 8개 scene의 각 root/item/payload frame이나 16px·18px used track을 개별 보고하지 않는다. 그 기하 판정은 Chrome 사전 비교와 Rust `RuntimeSession` 테스트에서 한다. 스크린샷은 surface 표시 확인이며 pixel readback이나 Chrome과의 픽셀 동등성 판정이 아니다.

## 기본 산출물과 opt-in 양성 대조 — pass01 mixed-worktree artifact 경계

fixture-test 옵션을 끈 기본 Debug 산출물과 켠 opt-in Debug 산출물을 각각 빌드했다. 두 플랫폼 모두 기본 산출물에서 HTML payload·fixture adapter가 빠지고, fixture route를 명시적으로 열면 `fixture-disabled`로 실패 종료하는 것을 확인했다.

| 플랫폼 | 기본 Debug 산출물 (fixture-test off) | opt-in Debug 산출물 (fixture-test on) |
|---|---|---|
| Android API 37 ARM64 | APK SHA-256 `ab05fe43634ec74d956ef71d013a4006a6d21987bdc921d0a5e741ec5435651e`, 149,194,748 bytes. fixture HTML asset·adapter dex class·fixture payload 문자열이 없다. 강제 실행은 `fixture-disabled`. | APK SHA-256 `89976eb07abada0cbbe63cc00e44185d75096c15324590ff3ce11581b4889eb7`, 163,531,030 bytes. asset 2,831 bytes와 adapter class가 포함된다. |
| iOS Simulator arm64 | 실행 파일 SHA-256 `c5cbd68eb8e9af13739e5b929e792963475cca329776aa10aa4f2040e6edcad1`. fixture HTML asset 및 fixture source marker가 없다. 강제 실행은 `fixture-disabled`. | 실행 파일 SHA-256 `7bb97cda8d84d5046692479cc909140d8089648e2c39b37ce3c2109aed10584e`. asset 2,831 bytes와 fixture route 코드가 포함된다. |

빌드 기록: Android 기본 산출물 (`android-default-artifact-build.log`; 로컬 근거 파일), Android opt-in 산출물 (`android-fixture-artifact-build.log`; 로컬 근거 파일), Android 기본 route (`android-default-route.log`; 로컬 근거 파일), iOS 기본 산출물 (`ios-default-artifact-build.log`; 로컬 근거 파일), iOS opt-in route에서 기본 옵션이 꺼진 경우 (`ios-default-route.log`; 로컬 근거 파일). Debug simulator/APK 크기와 hash는 해당 실행의 식별자이며 Release 또는 배포 크기를 뜻하지 않는다.

## Rust 테스트와 검사 결과 — pass01 역사 기록

pass01의 focused log (`rust-focused-tests.log`; 로컬 근거 파일)는 style-to-layout 9/9, runtime 2/2, layout 4/4, style 2/2 결과를 보존한다. 아래 suite 숫자와 Clippy 내용은 pass01 후보 snapshot의 기록이며 최신 기준은 위의 pass02 receipt다. 특히 pass01의 317/320 및 313/316은 pass02 결과가 아니므로 현재 결과로 인용하지 않는다.

pass01 baseline 비교 (`clean-main-baseline-comparison.json`; 로컬 보존)와 pass01 구현/runtime 검토 (`implementation-runtime-review-20.md`; 로컬 보존)는 기존 기록 보존을 위해 남겨 두었다. pass02 결과는 [pass02 source manifest](./implementation-source-manifest-pass02.json), [결과 receipt](./pass02-results.json), [구현/runtime 검토 20개](./implementation-runtime-review-pass02-20.md)를 기준으로 한다.

## 판정 범위

Chrome oracle와 pass02 Rust focused tests는 8개 scene 각각의 root/item/payload frame, typed AST, 최종 track 값 및 같은 세션의 거부·복구를 판정한다. 아래 모바일 실행은 pass01 mixed-worktree의 고정 HTML opt-in 앱 경로 smoke이며 pass02 격리 source snapshot 검증으로 세지 않는다. Android AVD는 SwiftShader이며, iOS 로그는 Metal renderer 제출만 증명한다. 하드웨어 GPU 성능, iOS Metal drawable pixel readback, 실기기, WPT 적합성, Release artifact 및 전체 CSS Grid 지원은 검증하지 않았다. 이 결과로 C11.4/C11 전체를 완료 처리하지 않는다.

## pass03 현재 source의 모바일 재실행 — 2026-12-19

Tailnet 미리보기에는 raster와 원시 실행 로그를 올리지 않는다. 캡처와 원시 로그는 이 evidence 디렉터리에 로컬 보존한다.

이번 실행의 26개 제품/test source 파일은 pass02 manifest의 각 파일 hash와 집계 tree hash `5b069c656b56ec3de2747c80130a96067c70242883f780706051d37ab4c5e0a5`에 일치한다. `cargo fmt --all -- --check`와 subtraction focused tests(layout 4/4, style-to-layout 2/2, cascade 2/2, RuntimeSession 2/2)가 통과했다. 전체 suite는 pass02의 후보·기준 실행에서 같은 실패가 확인되어 다시 돌리지 않았으며, 전체 green으로 표현하지 않는다. [결과 receipt](./pass03-results.json) · [구현/runtime 검토 20개](./implementation-runtime-review-pass03-20.md).

Android API 37 ARM64 `sdk_gphone64_arm64` AVD에서 SDK 경로를 명시해 기본 APK와 opt-in APK를 빌드했다. 기본 APK SHA-256은 `ab05fe43634ec74d956ef71d013a4006a6d21987bdc921d0a5e741ec5435651e`이고 fixture 자산이 없으며 강제 route는 `fixture-disabled`다. opt-in APK SHA-256은 `89976eb07abada0cbbe63cc00e44185d75096c15324590ff3ce11581b4889eb7`이고 고정 2,831-byte HTML을 포함한다. opt-in 앱은 `layout=ready`, `boxes=26`, draw `status=0`을 기록했다. renderer는 ANGLE/Vulkan/SwiftShader 소프트웨어 경로다. 빌드 (`pass03-android-default-build.log`; 로컬 근거 파일) · opt-in 빌드 (`pass03-android-opt-in-build-final.log`; 로컬 근거 파일) · 기본 route (`pass03-android-default-route.log`; 로컬 근거 파일) · opt-in runtime (`pass03-android-runtime.log`; 로컬 근거 파일) · 화면 캡처 (`pass03-android-screenshot.png`; 로컬 근거 파일).

iPhone 17 Pro / iOS 26.2 Simulator의 기본·opt-in Debug build도 각각 성공했다. 기본 실행 파일 SHA-256은 `841e312020edd436cafffe07dd2d6ab0fd445814da83718cd66cf4789c730fda`이며 fixture asset과 source marker가 없고 강제 route는 `fixture-disabled`다. opt-in 실행 파일 SHA-256은 `1a829319f7c98996af5d32e95dedb42dbd9af1f4c04d6db1bca1d7ed613de6a8`이며 같은 HTML hash를 포함한다. opt-in route는 `layout=ready`, `boxes=26`, Metal draw `status=0`을 기록했다. 기본 빌드 (`pass03-ios-default-build.log`; 로컬 근거 파일) · opt-in 빌드 (`pass03-ios-opt-in-build.log`; 로컬 근거 파일) · 기본 route (`pass03-ios-default-route.log`; 로컬 근거 파일) · opt-in runtime (`pass03-ios-opt-in-route-current-process.log`; 로컬 근거 파일) · 화면 캡처 (`pass03-ios-screenshot.png`; 로컬 근거 파일).

모바일 로그의 `boxes=26`은 문서 전체 layout/draw 경로가 실행됐다는 근거이며 8개 scene 각각의 frame을 출력하지 않는다. scene geometry는 고정 Chrome oracle과 focused RuntimeSession tests에서 확인한다. 화면 캡처는 surface pixel readback이나 pixel parity가 아니다. 실기기, hardware GPU, WPT, Release artifact, 전체 CSS Grid 및 C11.4 완료는 검증하지 않았고 공식 `78/214`, 내부 계약 `0.1.0`을 유지한다.

## pass04 소스 hash와 코드 주석 검토 — 2026-12-19

구현 검토 준비 중 Taffy adapter의 새 Rust doc comment 네 곳이 영어인 것을 발견해 한글로 고쳤다. pass03 source manifest와 비교하면 바뀐 구현 파일은 `vendor/taffy/src/compute/grid/types/grid_track.rs`와 `vendor/taffy/src/style/grid.rs` 두 곳이며, 변경은 주석 문장뿐이다. runtime 코드는 바뀌지 않았다.

pass04 manifest는 같은 26개 source 파일을 다시 hash해 집계 SHA-256 `62326613a246f54d901cfbe3487ff2f5d2eacf9ae528d2ec0cb2fc557f27af33`으로 고정한다. [pass04 구현/runtime 검토 20관점](./implementation-runtime-review-pass04-20.md)은 이 hash를 대상으로 하며 PASS 19 / PARTIAL 1 / BLOCKER 0이다. PARTIAL은 broad suite와 strict Clippy가 baseline 실패를 포함해 non-green인 점이다. 주석만 바뀌어 native tests/build는 재실행하지 않았고, 실행 동작 근거는 [pass03 receipt](./pass03-results.json)에 둔다.
