# C11.4 current-source simulator smoke pass01

## 범위

Android API 37 ARM64 AVD `spinon_api37_0_applied_txn`와 iPhone 17 Pro/iOS 26.2 Simulator에서 opt-in C04.10 runtime GPU fixture-test 앱을 실행했다. C11.4 앱 harness에 five-fit repeated-text mixed minimum profile은 등록되어 있지 않아 두 앱에서 기존 C11.4 `fit-content-spanning-wpt` scene을 골랐다. 이는 fit-content multi-row span의 **인접 scene smoke**이며 이번 five-fit mixed RuntimeSession 행렬을 직접 실행하거나 대신하지 않는다.

V8는 저장소 pin `7b50b62cb18f28617959e8452e2cd18195b38bcf`를 사용했다. 앱은 다음 opt-in 값을 켜 빌드했다.

```text
SPINON_ENABLE_C04_RUNTIME_GPU=1
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
```

## 결과

| 플랫폼 | 결과 | 근거 |
| --- | --- | --- |
| Android API 37 ARM64 AVD | PASS — `status=0`, `layout=ready`, 3 boxes, root `60×300`, item `60×80`, child `60×200`; strict environment match와 presentation identity match | [전체 logcat](android-api37-logcat-pass01.log), [APK build](android-simulator-build-pass03.log), [화면](android-api37-fit-content-spanning-pass01.png) |
| iPhone 17 Pro / iOS 26.2 Simulator | PASS — `status=0`, `layout=ready`, 3 boxes, 같은 expected geometry; strict environment match와 presentation identity match | [scene log](ios-iphone17pro-log-pass01.log), [Xcode build](ios-simulator-build-pass01.log), [화면](ios-iphone17pro-fit-content-spanning-pass01.png) |

두 앱 로그의 `SPINON_C114_GRID_SUMMARY`는 scene ID와 layout 상태를 기록하고, `SPINON_C114_GRID_ENVIRONMENT_RESULT`는 `strict_matches=true`, `SPINON_C114_GRID_PRESENTATION_MATCH`는 `matched=true`를 기록한다. 스크린샷은 제출 화면의 시각 smoke 근거다. 이번 실행은 Android PixelCopy나 iOS Metal drawable pixel readback을 수행하지 않았으며 색·표면 pixel parity를 주장하지 않는다.

Android API 37 emulator는 emulator 37.2.13의 `lavapipe`/`swangle` software rendering으로 실행됐다. Android 빌드는 Gradle plugin 8.13.2와 compile SDK 37.2 호환성 경고, `spinon-ffi`의 `Atomic::fetch_update` deprecation 경고를 남겼지만 APK assemble은 성공했다. iOS Xcode build는 기존 Swift deprecation/conditional-cast warnings가 있었지만 성공했다.

## 정리

사용한 Android app을 force-stop하고 AVD를 종료했으며 `adb devices`는 비었다. 사용한 iOS app과 iPhone 17 Pro Simulator도 종료했다. Agent Browser를 실행하지 않았다.
