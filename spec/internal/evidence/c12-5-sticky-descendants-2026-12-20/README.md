# C12.5 · 고정 블록 안의 자손과 잘림

2026년 12월 20일 [계획](../../../../plan/c12-5-sticky-descendants.md)과 [내부 계약 0082](../../0082-c12-5-sticky-positioning.md)의 세로 `top` 고정 장면을 비교했다. Chrome 159가 그린 [HTML](../../../../tests/fixtures/css/c12/position-sticky-descendants.html)을 기준으로 두 앱이 V8에서 문서를 구성하고 렌더링 스냅샷에 스크롤 값을 적용했다. 자손을 추가해도 고정 블록 안의 상대 위치와 잘림이 유지됐다.

| Chrome 159 | Android API 37 ARM64 AVD | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| <img src="chrome.png" alt="Chrome에서 스크롤 160픽셀" width="290"> | <img src="android.png" alt="Android PixelCopy 결과" width="290"> | <img src="ios.png" alt="iOS에서 손자와 부모 색상 확인" width="178"> |

## 비교 결과

[Chrome 관찰값](../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json)은 360×260 CSS px, DPR 1에서 수집했다. 각 앱에서 스크롤 상태 14개마다 상자 7개의 x, y, 너비, 높이 총 392개 값을 0.5 CSS px 이내로 비교했다. 입력 지점 9개씩 총 126개의 대상 ID가 일치했다. 스크롤과 입력은 스냅샷에 직접 적용했다. 손가락으로 스크롤하거나 화면을 탭하는 경로는 측정하지 않았다.

| 바깥 스크롤 | 안쪽 스크롤 | 고정 블록 상단 (CSS px) | 확인한 동작 |
| ---: | --- | --- | --- |
| 0 | 0 | 118 | 초기 위치와 원점 복귀 |
| 0 | 27, 28, 29 | 91, 90, 90 | 고정 시작 경계 |
| 24 | 96 | 66 | 바깥 스크롤에 따른 이동 |
| 0 | 162, 163, 212 | 90, 89, 40 | 부모 콘텐츠 하단에서 위로 밀림 |

[Android 로그](android.log)와 [iOS 로그](ios.log)는 장면별 그리기와 표면 표본, 잘못된 실행 인자 검사를 발췌했다. 각 실행의 최종 화면에서 다음 두 색을 직접 읽었다. Android는 SwiftShader의 PixelCopy 945×683, iOS는 화면 합성 전 Metal drawable 1080×780에서 모두 불투명 RGBA가 일치했다.

| 최종 화면 | 상자 수 | 스크롤 리비전 | 첫 표본 | 둘째 표본 |
| --- | ---: | ---: | --- | --- |
| 자손 추가, 안쪽 160px | 16 | 13 | (52, 100) 손자 `#3355dd` | (200, 100) 부모 `#db3344` |
| 기존 장면, 안쪽 212px · [Android](android-leaf.png) · [iOS](ios-leaf.png) | 13 | 5 | (200, 78) 부모 영역 `#f5f5f5` | (240, 100) 다음 형제 `#ccddee` |

자손 장면에서 [캡처 비교기](compare.mjs)가 고정 지점 9개와 고정 블록의 네 색이 어느 한쪽이라도 나타나는 CSS 픽셀 중심 5,040개를 플랫폼별로 대조했다. Android에서는 위의 PixelCopy를, iOS에서는 전체 화면 캡처 중 (63, 921)에서 시작하는 1080×780 영역을 사용했다. 각각 기존 장면을 넣으면 (52, 100)에서 실패했다. 전체 화면이나 모든 중간 프레임의 픽셀 일치는 판정하지 않았다. 앱과 Chrome은 그리지 않은 영역의 배경색이 다르다.

## 재현

저장소 루트에서 다음 명령으로 저장된 캡처를 다시 비교할 수 있다.

```sh
node spec/internal/evidence/c12-5-sticky-descendants-2026-12-20/compare.mjs
shasum -a 256 -c spec/internal/evidence/c12-5-sticky-descendants-2026-12-20/sources.sha256
```

앱은 기존 V8 빌드와 플랫폼 SDK가 준비된 환경에서 다음 옵션으로 하나씩 빌드한다. 각 앱을 해당 가상 기기에 설치한 뒤 실행한다. 기존 장면을 확인할 때는 마지막 자손 옵션을 뺀다.

```sh
export SPINON_ENABLE_C04_RUNTIME_GPU=1
export SPINON_ENABLE_C04_RUNTIME_GPU_FIXTURE_TEST=1
export SPINON_ENABLE_C12_5_STICKY_FIXTURE_TEST=1

mise exec -- platforms/android/gradlew -p platforms/android --offline --max-workers=1 --no-daemon :app:assembleDebug
adb shell am start -S -n dev.spinon.bootstrap/.MainActivity --ez spinon_c125_sticky_fixture true --ez spinon_c125_descendants true

mise exec -- bun run build:ios-sim
xcrun simctl launch --terminate-running-process booted dev.spinon.bootstrap --spinon-c125-sticky --spinon-c125-descendants
```

[빌드 기록](builds.json)에는 앱과 설치본의 해시 및 캡처 해시를 남겼다. 두 플랫폼에서 검증 옵션을 끄면 진입점과 자손용 문자열 등 표식 다섯 개가 모두 빠지고, 켜면 모두 나타났다. [변경 소스 목록](sources.sha256)은 최종 테스트 파일도 포함한다. 모바일 실행 후 Rust 테스트 한 개를 공통 모듈로 옮겨 양쪽 설정에서 다시 실행했다. 앱에 포함되는 코드는 이 이동으로 달라지지 않았다.

## 회귀 검사와 남은 범위

- 렌더러 124개, 스타일 변환 기본 115개와 검증 옵션 118개, FFI 200개, 빌드 플래그와 모듈 경계 50개가 통과했다. 호스트 V8 실행이 필요한 기존 FFI 검사 3개는 제외됐다.
- `spinon-runtime`에서 동일한 옵션으로 [기준 커밋](https://github.com/ohah/spinon/commit/75705ba21eabc2e0d2a04bc43a02b2c09b91c6e4)과 400개를 대조했다. 양쪽 모두 387개 통과, 3개 제외, 10개 실패였다. Grid 9개와 opacity 1개의 오류 또는 비교 값이 같았다. 전체 실행은 17,280개 장면을 처리하는 Grid 검사 도중 중단했다. [실패 값과 미비교 목록](runtime-diff.json)에 나머지 17개도 구분했다.
- Rust 포맷과 렌더러·스타일 변환의 Clippy는 통과했다. 경고를 오류로 처리한 전체 검사에서 `raw_style.rs:75`, FFI 검사에서 `c13_2_surface_pixels.rs:78,98`의 기존 지적이 남았다. iOS 옵션 해제·활성화 빌드에 모두 `RawWindowMetalLayer` 중복 심볼과 AppIntents 메타데이터 경고가 있었다.
- 실기기, 배포용 빌드, 여러 sticky의 겹침, 텍스트, 독립 스크롤 자손, 가로와 하단 고정은 이 결과로 판정하지 않는다. [C12.5](../../../STATUS.md)는 계속 미완료로 둔다.
