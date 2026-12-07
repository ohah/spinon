# C11.4 Root HTML `fit-content(calc())` 현재 소스 검증

- **기준 커밋:** `46763dc90254c7d04aae50707822ad736bf1202a`
- **대상:** `feat/c11-4-fit-content-calc-runtime` 작업 트리의 제한 slice
- **소스 manifest:** [pass26 현재 소스 파일 해시](source-manifest.txt) · [pass25 기준 해시](source-manifest-pass25.txt) · [재생성 스크립트](record-source-manifest.sh)
- **Chrome 기준:** [고정 Chrome 158 입력·geometry](../chrome-reference.md) · [원시 capture](../chrome-capture.json)

## pass26 진단 수정 및 재검증 (2026-12-08)

pass25 검토 후 row `fit-content(calc())`를 Root HTML 밖에서 거부할 때 projection과 layout 오류가 모두 `grid-template-columns`로 보고되는 결함을 확인했다. 실제 실패를 재현해 축별 property 선택으로 수정하고, 두 축 모두 calc인 경우에는 열을 첫 오류로 고정하는 테스트를 추가했다. 이 수정은 허용되는 CSS shape나 track admission을 넓히지 않는다. [구현/runtime 검토 pass26의 20개 관점](implementation-runtime-review-20-pass26.md)과 [현재 계획 hash pass08 검토](../../../../../plan/c11-4-cyclic-fit-content-calc-root-html-runtime-plan-review-20-pass08.md)를 별도로 보존한다.

- pass26 focused Rust 검증은 layout 9/9, direct content child profile 5/5, projection 4/4, 축 진단 1/1, cascade 1/1, RuntimeSession geometry 1/1, Root HTML 밖 profile 거부 1/1, rustfmt와 diff check 통과다. 재현 스크립트와 원본 출력은 [실행 스크립트](run-focused-tests-pass26.sh) 및 `pass26-*.log`에 있다.
- Android API 37 ARM64 AVD와 iPhone 17 Pro / iOS 26.2 Simulator에서 기본·opt-in Debug 앱을 다시 빌드했다. 두 기본 앱에서 fixture marker 부재, opt-in 앱에서 marker 존재를 확인했고, 각 Simulator 실행은 4개 scene과 같은 RuntimeSession의 revision `1 → 2(거부) → 3(복구)`를 통과했다. [Android 실행](pass26-android-app.log) · [iOS 실행](pass26-ios-app.log) · [기기·화면 hash](pass26-platform-summary.txt).
- 최종 캡처: [Android](pass26-android-app.png) · [iOS](pass26-ios-app.png). 처음 Android 실행은 기존 foreground Activity에 intent를 보내 fixture route를 열지 못했다. 실패 로그를 보존하고 cold launch로 다시 실행한 캡처만 최종 이미지로 사용했다. [초기 실패 로그](pass26-android-launch-initial.log) · [초기 화면 로그](pass26-android-app-initial-no-marker.log) · [최종 캡처 절차](pass26-screenshot-capture.txt).
- `spinon-layout`·`spinon-runtime` scoped Clippy는 통과했다. `spinon-style-to-layout` strict Clippy는 이번 변경 밖 기존 `named_line/implicit.rs:59` lint 하나로 실패했고, 해당 lint를 명시 제외한 실행은 통과했다. [strict 결과](pass26-clippy-style-to-layout.log) · [제외 결과](pass26-clippy-style-to-layout-known-lint-suppressed.log).
- 앱 화면은 네이티브 fixture 진단 결과다. Release artifact, 실기기, 하드웨어 GPU, iOS surface pixel/compositor parity, WPT 적합성 또는 전체 CSS 지원 근거가 아니다.

## 확인한 내용

- `fit-content(calc(50% + 4px))` 또는 `fit-content(calc(50% + 2px))`의 네 고정 Root HTML Grid 장면을 기본 `RuntimeSession`에서 실행했다. calc typed track, cascade/layout/render revision key, root/item/content frame이 Chrome 158 저장 기준과 일치했다.
- 같은 세션에서 추가 track이 든 이웃 입력을 실패 revision으로 거부한 뒤 원래 CSS를 복구했다. 실패 revision을 `Ready`로 노출하지 않고, 복구 revision에서 네 장면의 typed track과 geometry가 초기 결과와 같음을 확인했다.
- 적대적 검토 중 projection은 반대 축의 24px·37px track까지 candidate로 받아들이지만 layout 경계는 고정 20px만 받아들이는 차이를 찾았다. projection을 20px로 제한하고 두 축의 24px·37px 거부 테스트를 추가했다. [projection 테스트](projection-fixed-axis-admission.log)와 [layout 테스트](layout-fixed-axis-admission.log)가 모두 실제로 1개씩 실행되어 통과했다.
- focused 검사에서 fit-content layout 9/9, 1축 배치 호환성 5/5, projection 3/3, cascade 1/1, RuntimeSession Chrome geometry 1/1, Root HTML 밖 profile 거부 1/1, rustfmt와 diff check가 통과했다. [실행 스크립트](run-focused-tests.sh)와 각 테스트 로그를 보존했다. 스크립트는 이제 지정한 테스트 이름이 `ok`로 출력되는지 확인한다.

## 플랫폼 앱 근거

| 환경 | 기본 앱 fixture marker | opt-in fixture marker | 실제 실행 |
| --- | --- | --- | --- |
| Android API 37 ARM64 AVD (`sdk_gphone64_arm64`) | 6개 marker 모두 없음 | 6개 marker 모두 있음 | 4 scene, 같은 RuntimeSession, revision 1 → invalid 2 → recovery 3 |
| iPhone 17 Pro / iOS 26.2 Simulator | 4개 marker 모두 없음 | 4개 marker 모두 있음 | 4 scene, 같은 RuntimeSession, revision 1 → invalid 2 → recovery 3 |

Android APK SHA-256은 기본 `f9cf2e6bdd4bd91f66a1d86d87978ea380c9a63aba9a5543b8df3e9b8d1040f5`, opt-in `015598b6692f1b1ed351d363d88870e4648bbfeafb2904f0a39bda9420be44eb`이다. iOS Simulator 앱 실행 파일 SHA-256은 기본 `a831f2e3ab050c6abbb3abccbc7179623ec22bcf57ca404ac0ce51f26965e92a`, opt-in `7b370a25ab1b1afe2d34ad04870b3ba63110b76ce6b7922b160546c2fb32c6ae`이다. 각 스캔은 [Android 기본](android-product-artifact-scan.txt), [Android opt-in](android-fixture-artifact-positive-scan.txt), [iOS 기본](ios-product-artifact-scan.txt), [iOS opt-in](ios-fixture-artifact-positive-scan.txt)에서 확인할 수 있다.

![Android API 37 AVD의 최신 fixture 실행 화면](./android-app.png)

![iOS 26.2 Simulator의 최신 fixture 실행 화면](./ios-app.png)

화면은 진단용 PASS 요약이다. 상세 frame은 [Android Logcat](android-app.log)과 [iOS unified log](ios-app.log)에 기록했다. 캡처는 각각 fixture 앱을 새로 실행한 뒤 다시 생성했다.

## Tailnet 문서 미리보기

- pass26에서는 [공개 로드맵 화면](/spinon/roadmap.html), 상태 대장, pass08 계획 검토와 이 근거 페이지를 Tailnet에서 확인했다. 390×844 viewport에서 문서 폭은 390px로 유지됐고, 작은 화면에서 칸반·상단 메뉴·구조도는 각자 내부 가로 스크롤을 사용한다. 데스크톱은 1440×1000으로 확인했다. [로드맵 모바일](./tailnet-live-check-mobile-pass26.png) · [로드맵 데스크톱](./tailnet-live-check-desktop-pass26.png).
- pass26 초기 동기화는 139개 경로를 점검해 89개를 갱신하고, 덮어쓴 기존 파일 29개를 날짜별 backup에 보관했다. 삭제는 없었다. 이후 이 README와 화면 캡처를 포함해 다시 동기화했다. pass02는 147개 경로 중 23개를 갱신하고 기존 파일 15개를 backup했으며, 로컬 서버와 Tailnet 모두 147/147 경로에서 HTTP 200 및 source SHA-256 일치를 확인했다. pass03은 README 변경을 반영해 153개 경로 중 21개를 갱신하고 기존 파일 15개를 backup했다. 삭제 없이 로컬·Tailnet 153/153 경로에서 HTTP 200과 source SHA-256 일치를 확인했다. [초기 사전 검사](tailnet-preflight-pass26.json) · [초기 복사 결과](tailnet-copy-pass26.json) · [초기 served 검증](tailnet-served-verification-pass26.json) · [pass02 사전 검사](tailnet-preflight-pass26-pass02.json) · [pass02 복사 결과](tailnet-copy-pass26-pass02.json) · [pass02 served 검증](tailnet-served-verification-pass26-pass02.json) · [pass03 사전 검사](tailnet-preflight-pass26-pass03.json) · [pass03 복사 결과](tailnet-copy-pass26-pass03.json) · [pass03 served 검증](tailnet-served-verification-pass26-pass03.json).
- PR diff 검토 페이지를 더한 Tailnet pass04는 152개 source route를 확인하고 29개를 복사했으며 기존 파일 16개를 backup했다. 삭제 없이 확인된 152개 route는 로컬·Tailnet에서 HTTP 200과 source hash가 일치했다. 사후 route-set 대조에서 README가 참조하는 pass02 JSON 세 개가 pass04 manifest에서 빠진 것을 발견했다. 기존 Tailnet 파일은 삭제되지 않았지만 이 세 경로를 pass04 검증 집합에 포함하지 않았다.
- pass05는 README에 연결된 pass02·pass03·pass04 보고서 경로를 manifest에 명시해 163개 source route를 재검증했다. 23개를 갱신하고 기존 파일 15개를 backup했으며 삭제는 없었다. 로컬 서버와 Tailnet HTTPS 모두 163/163 route가 HTTP 200 및 source SHA-256 일치다. [pass04 사전 검사](tailnet-preflight-pass26-pass04.json) · [pass04 복사 결과](tailnet-copy-pass26-pass04.json) · [pass04 served 검증](tailnet-served-verification-pass26-pass04.json) · [pass05 사전 검사](tailnet-preflight-pass26-pass05.json) · [pass05 복사 결과](tailnet-copy-pass26-pass05.json) · [pass05 served 검증](tailnet-served-verification-pass26-pass05.json).
- pass06은 pass05 요약이 든 페이지까지 포함해 170개 경로 중 22개를 갱신하고 기존 파일 15개를 backup했으며 삭제 없이 170/170 경로를 로컬·Tailnet에서 HTTP 200 및 source hash로 확인했다. README 링크 검사에서 pass25의 과거 동기화 보고서 네 개가 explicit route manifest에서 빠진 것도 발견했다. 기존 Tailnet 파일은 삭제하지 않고 pass07 manifest에 누락된 pass25 보고서와 pass06 보고서를 명시했다. [pass06 사전 검사](tailnet-preflight-pass26-pass06.json) · [pass06 복사 결과](tailnet-copy-pass26-pass06.json) · [pass06 served 검증](tailnet-served-verification-pass26-pass06.json).
- pass07에서 README의 로컬 링크 65개를 manifest route와 대조한 결과 누락은 없었다. 총 181개 경로 중 26개를 갱신하고 기존 파일 15개를 backup했으며 삭제 없이 로컬·Tailnet 181/181 경로에서 HTTP 200과 source SHA-256 일치를 확인했다. [pass07 사전 검사](tailnet-preflight-pass26-pass07.json) · [pass07 복사 결과](tailnet-copy-pass26-pass07.json) · [pass07 served 검증](tailnet-served-verification-pass26-pass07.json).
- pass25의 이전 브라우저 캡처는 비교 이력으로 남겨 둔다: [로드맵 데스크톱](./roadmap-browser-pass25.png) · [로드맵 모바일](./roadmap-browser-mobile-pass25.png) · [근거 페이지 데스크톱](./evidence-browser-pass25.png) · [근거 페이지 모바일](./evidence-browser-mobile-pass25.png). pass05 사전 검사에서 RSPress 산출물에 직접 HTML `roadmap.html`과 `logo.svg`가 빠진 문제를 찾아 pass06에서 명시 복사로 고쳤다. [pass05 사전 검사](tailnet-preflight-pass25-pass05.json) · [pass06 사전 검사](tailnet-preflight-pass25-pass06.json) · [복사 결과](tailnet-copy-pass25-pass06.json) · [served 검증](tailnet-served-verification-pass25-pass06.json).
- 전체 `spec/`을 대상으로 한 RSPress 빌드는 기존 문서의 끊어진 링크·이미지, `rust,ignore` Shiki 언어 지정 및 과거 config 파일의 페이지 유입으로 실패했다. 미리보기는 필요한 문서만 담은 임시 root에서 RSPress `2.0.22`로 빌드했고, 전체 저장소에 걸친 링크·이미지 검사는 끈 뒤 현재 로드맵 카드와 선택한 문서 경로를 별도로 확인했다. 이것은 Tailnet 미리보기이며 전체 문서 빌드나 배포 검증은 아니다.

## 빌드와 lint

- Android 기본/opt-in debug APK 빌드가 모두 성공했다. iOS Simulator 기본/opt-in debug 앱 빌드도 모두 성공했다. iOS 빌드에는 기존 `raw_window_metal` duplicate-symbol 및 dSYM timestamp 경고가 남았지만 Xcode 빌드는 성공했다.
- 로그 텍스트에서 줄 끝 공백과 중복된 마지막 빈 줄만 정리했다. iOS fixture/product Xcode 빌드 로그의 원본 바이트는 `ios-fixture-build.raw.log.gz`, `ios-product-build.raw.log.gz`에 보존했다.
- pass26 iOS fixture/product Xcode 빌드 로그의 원본 바이트도 각각 `pass26-ios-fixture-build.raw.log.gz`, `pass26-ios-product-build.raw.log.gz`에 보존했다. 사람이 읽는 `.log` 사본은 이전 pass와 같은 방식으로 줄 끝 공백만 정리했다.
- `cargo clippy --locked --no-deps -p spinon-layout -p spinon-runtime --all-targets -- -D warnings` 통과: [로그](clippy-layout-runtime.log).
- 전체 workspace Clippy는 실패했다. 변경과 무관한 기존 경고가 `spinon-text-layout/src/normalize.rs:285` 및 `spinon-style/src/stylesheet_registry/raw_style.rs:75`에 있다: [로그](clippy.log). `spinon-style-to-layout` 포함 scoped Clippy도 변경하지 않은 `projection/style_values/grid_placement_values/named_line/implicit.rs:59`의 `unneeded_wildcard_pattern`에서 멈췄다: [로그](clippy-changed-crates-no-deps.log). 이 파일은 이번 제한 slice에서 수정하지 않았다.

초기 iOS artifact scanner에 Android 전용 Java class marker가 들어가 있던 검사 실수는 플랫폼별 marker로 고쳤고, 최종 iOS positive scan은 통과했다. 실패 기록은 [`ios-fixture-artifact-positive-scan-initial-wrong-marker-set.txt`](ios-fixture-artifact-positive-scan-initial-wrong-marker-set.txt)에 남겨 두었다. Android도 첫 화면 캡처가 기본 화면에 머문 것을 발견해 앱을 force-stop하고 opt-in extra로 다시 실행한 최종 화면만 위 결과로 기록했다.

## 지원 범위와 미검증 항목

이 결과는 네 고정 scene의 제한 구현 근거다. 일반 웹 CSS admission, 전체 Grid/C11.4, Spinon WPT 적합성, 모든 `calc()` 표현식, physical device, Release APK/IPA, Android hardware GPU, iOS Metal drawable pixel readback 또는 compositor 이후 pixel parity를 증명하지 않는다. 외부 CSS resource loading도 포함하지 않는다. C11.4/C11 체크 상태, 공식 `78/214`, 내부 계약 `0.1.0`은 그대로다.

## 구현/runtime 적대적 검토

[pass25 기준 구현/runtime 검토 20개](implementation-runtime-review-20.md) · [pass26 진단 수정 후 새 관점 20개](implementation-runtime-review-20-pass26.md)

## PR 변경 검토

[PR diff 실패 관점 검토 30개](pr-diff-review-30.md)
