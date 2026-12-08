# C11.4 `px - %` fixture 산출물 경계

**실행일:** 2026-12-08 · **기준 커밋:** `2723be2a83b38dc1afc0dd2978aa2c413dd75b8d` · **목적:** 같은 소스에서 C11.4 fixture-test flag를 켠 positive artifact와 끈 artifact를 비교한다.

## 결과

| 플랫폼·산출물 | fixture 활성 SHA-256 | 활성 검사 | fixture 비활성 SHA-256 | 비활성 검사 |
|---|---|---|---|---|
| Android Debug APK | `da2b4d319f083e14ed7c677d6885163927500fab532468a0aa73f0ec0d88cab8` | `classes2.dex`에서 `C114FitContentCalcRecoveryFixture`, route, native method, report marker 발견 | `f2eaad5fd2219b0e744fb0744322cad6e877009677c8e9db8b764dfca6638c41` | 모든 DEX에서 해당 marker 0건 |
| Android ARM64 JNI `.so` | `2f961d3b656bea3cab6d8764298860f18394411908bacbf2e56094d35f1382ea` | JNI symbol, C11.4 report 및 scene payload 발견 | `c4f602d76f6bda2673df5cff3da5be564123040ad22c90a66792ee0409aecd29` | 해당 marker 0건 |
| Android ARM64 Rust `.a` | `37cf0c1a78aba8a9d36e962ace59073724d82ff632781ee5c9bfe085bac43336` | `spinon_runtime_gpu_c11_4_verify_root_html_fit_content_calc_recovery` symbol 발견 | `4caf9c7c8a3791c400936bd413e13ee902c29017996cdc47cb98d8daaf78ee08` | 해당 marker 0건 |
| iOS Simulator executable | `de11dd456c57e6ef7d16a5c96982e14b9f2daa65899881e52e78f62a0f54b53a` | C11.4 report marker와 신규 scene ID 발견 | `ce204abb4d81805e0f061b8837eab38ad1bd71b35c8de3cdcdd2077ea459bebd` | 해당 marker 0건 |
| iOS Simulator Rust `.a` | `b4841a3b6f41c5b6e93c60979d859d045fb60b88252396eb50b6f7203a8d13b8` | C ABI symbol, Rust symbol 및 scene payload 발견 | `2be56750bdb3e7297c96a4aa80694964f4ddae088dfb7bce9a1cb24e9c365bee` | 해당 marker 0건 |

Android negative scan은 APK 안의 모든 `classes*.dex`와 ARM64 `.so`·`.a`를 검사했다. iOS는 Simulator executable과 연결에 쓰이는 Rust `.a`를 검사했다. marker 집합은 `C114FitContentCalcRecoveryFixture`, `spinon_c114_fit_content_calc_recovery`, `root_html_fit_content_calc_recovery`, 신규 scene ID `length-minus-percent-cyclic-column`, `nativeVerifyC114FitContentCalcRecovery`, C ABI verifier symbol이다. 활성 대조군에서는 같은 검색이 관련 DEX·native 산출물에서 흔적을 찾았다.

## 재현 명령

```sh
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 bash tools/build-android.sh
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 bash tools/build-android-app.sh
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1 bash tools/build-ios-sim.sh

SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=0 bash tools/build-android.sh
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=0 bash tools/build-android-app.sh
SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=0 bash tools/build-ios-sim.sh
```

원본 build log는 이 디렉터리의 `*-fixture-on-build.log`, `*-fixture-off-build.log`, 그리고 Android UI 문구 수정 후 재빌드한 `*-after-ui-fix.log`다. Android DEX는 `unzip -p <apk> classes*.dex | strings`, native 파일은 `strings`, Android archive symbol은 `nm -g`로 확인했다. iOS 문자열은 `strings`, archive symbol은 Rust LLVM object 형식과 호환되지 않는 Xcode `nm` 경고를 보완해 `strings`로 확인했다. 두 검색 모두 활성·비활성 산출물에서 기대한 대조 결과를 냈다.

## 범위와 한계

- fixture 비활성은 C11.4 fixture flag를 끈 Debug 앱 및 Rust release static-library 산출물이다. 최종 App Store/Play 배포용 Release 크기나 전체 제품 fixture 표면을 측정한 것은 아니다.
- Android 실행 근거는 API 37 ARM64 AVD이고 iOS 실행 근거는 iPhone 17 Pro/iOS 26.2 Simulator다. 이전 opt-in 앱 실행 log와 화면은 상위 `android-avd/` 및 `ios-simulator/`에 있다. 이는 화면·runtime smoke이며 hardware GPU나 surface pixel readback이 아니다.
- 이 artifact 검사는 일반 CSS `calc()` 호환성, WPT 적합성 또는 C11.4/C11 완료를 뜻하지 않는다.
