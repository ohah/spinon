# C11.4 two-fit mixed minimum 구현·검증 근거

## 범위와 상태

대상은 기존 parsed Root HTML two-fit repeated-text row-span profile에서 span item별 min-height 0px 또는 auto를 적용하는 제한 후보입니다. 새 zero-containing mixed-minimum 경로는 사전 비교한 fit-content cap 네 쌍과 각 역순만 허용합니다. 이 작업은 일반 CSS Grid 입력, 전체 C11.4, 전체 CSS 또는 WPT 적합성 완료를 뜻하지 않습니다.

구현 전 설계는 계획 SHA 0f0b1b7c8e45a194e80596f8735fd53a58af6f03d0a4a5d2b30087886c2dcdd8 기준으로 검토했습니다. 실행 후 상태 문장을 갱신한 계획 SHA 81eaf9c664eff1f32f4a20d0566559296d6e3fbcae2967f95b9c3617de8ce947는 [별도 20관점 상태 동기화 검토](../../../../plan/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-plan-review-pass04-20.md)에서 확인했습니다. 이 기록은 제한된 후보의 테스트 근거이며 PR 병합 상태를 판정하지 않습니다. 공식 완료 수 78/214, C11.4/C11 미완료, 내부 계약 0.1.0은 유지합니다.

## 비교 기준과 RuntimeSession 실행

Chrome 157.0.0.0의 고정 사전 oracle은 92,160 scenes와 480 track lists입니다. 원본 fixture, 압축 관측, capture metadata와 해시를 [사전 비교 기록](../c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/README.md)에서 확인할 수 있습니다.

최종 소스 매트릭스는 release mode, 4개 테스트 thread로 실행했습니다.

    mise exec -- cargo test --locked --release -p spinon-runtime --features c11-4-grid-track-sizing-fixture-test parsed_root_html_two_fit_mixed_minimum_chunk_ -- --test-threads=4 --show-output

8/8 chunk가 통과했고 92,160 scenes와 480 track lists를 모두 실행했습니다. 실패 0, 무시 0, 실행 시간 672.61초였습니다. RuntimeSession trace의 가장 큰 raw row delta는 0.020835876 CSS px로, fixture가 정한 0.03225 CSS px 한계 안입니다. 전체 원문은 [최종 release matrix 로그](./runtime-matrix-final-source.log)에 있습니다.

별도 debug 검증은 layout/style cap helper 7개, rejection 및 same-session recovery 2개, all-auto 경로의 미등록 직접 cap 양성 회귀 1개를 통과했습니다. 이 all-auto 회귀는 새 four-pair gate가 기존 경로를 제한하지 않는지 확인합니다. 최초 serial/debug 시도 로그는 중간 종료된 실행으로 보존했습니다. 그것은 최종 matrix 실패로 세지 않았습니다.

## Android와 iOS 앱 smoke

아래 실행은 Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator에서 고정 Root HTML mixed-minimum 및 zero-cap overflow fixture를 앱으로 열었습니다. 각 앱을 실행하기 전에 Android logcat을 비우고 iOS 로그는 해당 launch 시각 이후만 검색했습니다. 네 실행 모두 예상한 새 부팅 marker와 box 수를 기록했습니다.

| Fixture | Android API 37 AVD | iPhone 17 Pro / iOS 26.2 |
| --- | --- | --- |
| mixed minimum | [화면](./corrected-capture-pass02/mixed-minimum-android.png) · [marker](./corrected-capture-pass02/mixed-minimum-android-markers.log) · [상태](./corrected-capture-pass02/mixed-minimum-android-status.txt) | [화면](./corrected-capture-pass02/mixed-minimum-ios.png) · [marker](./corrected-capture-pass02/mixed-minimum-ios-markers.log) · [상태](./corrected-capture-pass02/mixed-minimum-ios-status.txt) |
| zero-cap visible overflow | [화면](./corrected-capture-pass02/zero-cap-overflow-android.png) · [marker](./corrected-capture-pass02/zero-cap-overflow-android-markers.log) · [상태](./corrected-capture-pass02/zero-cap-overflow-android-status.txt) | [화면](./corrected-capture-pass02/zero-cap-overflow-ios.png) · [marker](./corrected-capture-pass02/zero-cap-overflow-ios-markers.log) · [상태](./corrected-capture-pass02/zero-cap-overflow-ios-status.txt) |

화면은 재현용 narrow-width Grid의 실제 앱 캡처입니다. 이 결과는 전체 RuntimeSession matrix를 모바일에서 실행한 것이 아니며, Metal drawable readback, PixelCopy, compositor pixel parity, 하드웨어 GPU 또는 실기기 증거도 아닙니다. 앱 marker는 layout-ready를 확인하지만 모든 scene의 플랫폼 geometry 일치를 보증하지 않습니다.

캡처 도중 바뀐 examples/bootstrap/index.html과 root-app.js는 원래 SHA-256 값으로 복원했습니다. 각각 e7ecee32a5c5f645cc90ea7bd0c524caaf9da93fd4c780ff9dbb29d0894dd3b9, b87b53883ce838df86412657e1353f8dc90435049eb8ead6ba8fa478ca8a1c32입니다. iOS 시뮬레이터는 캡처 스크립트가 이번에 부팅했으므로 실행 후 종료했고, 기존 Android AVD는 유지했습니다.

초기 border reset 캡처 시도는 별도 폴더에 보존했습니다. 그때의 실패는 임시 진단 코드가 지원되지 않는 border-top-color를 포함한 데서 발생해 최종 fixture에서 border reset을 제거했습니다. 제품의 CSS border 지원을 넓히거나 완료로 판정하지 않았습니다.

## Rust 도구 검사

다음 검사는 통과했습니다.

- cargo fmt --all -- --check
- git diff --check
- 영향 crate all-targets Clippy. 단, 변경과 무관한 기존 경고 세 종류를 허용한 제한 실행입니다.

기본 -D warnings 실행은 변경 밖 파일의 기존 경고로 막혔습니다. needless_bool은 spinon-text-layout/src/normalize.rs와 spinon-style/src/stylesheet_registry/raw_style.rs에, unneeded_wildcard_pattern은 spinon-style-to-layout/src/projection/style_values/grid_placement_values/named_line/implicit.rs에 있었습니다. RuntimeSession 검사에서는 별도로 anonymous_text_hyphens.rs 및 anonymous_text_text_transform.rs의 기존 too_many_arguments 경고가 있었습니다. 해당 파일은 이번 변경에 포함하지 않았습니다. 세 lint를 명시적으로 허용한 scoped Clippy는 layout, style-to-layout, runtime 전체 target을 검사해 통과했습니다.

포맷과 Clippy 명령·예외 범위는 [도구 검사 기록](./quality-checks.md)에 정리했습니다.

## 구현/runtime 적대적 검토

[구현/runtime 20개 관점 기록](./implementation-runtime-review-20.md)은 계획 검토와 별도입니다. 검토 중 layout helper의 역순 cap 비교식에 결함을 발견해 비교를 고쳤고, 양방향 helper 단위 테스트를 다시 실행했습니다. 이 결함은 전체 release matrix 실행 전에 수정됐습니다.

실제 변경 diff의 별도 30개 관점 검토는 [PR diff 검토 기록](./implementation-pr-diff-review-30.md)에서 확인할 수 있습니다. 이 문서는 GitHub check나 병합 결과를 주장하지 않습니다.

최종 입력·소스·실행 로그·캡처 해시는 [source manifest](./source-manifest-final.json)에 고정했습니다.
