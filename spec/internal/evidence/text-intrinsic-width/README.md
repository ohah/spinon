# 텍스트와 버튼의 내재 너비

[기본 HTML 계약](../../0081-c04-12-root-html-default-runtime.md#텍스트와-버튼의-내재-너비) · [계획](../../../../plan/c14-11-text-intrinsic-width.md) · [검사 기록](checks.log)

[첫 버튼](../../../../tests/fixtures/css/c14/text-intrinsic-width.html)의 너비만 [V8에서 변경](../../../../tests/fixtures/css/c14/text-intrinsic-width-update.js)한다. 내용은 항상 `HHH HH HH`다. 좁을 때는 세 줄에 걸쳐 놓이고 너비를 늘리면 한 줄이 된다. 24px 높이의 줄이 두 개 줄어 두 번째 행이 48px 올라간다. 주황색 사각형은 오른쪽으로 옮겨 간다.

![Android와 iOS에서 첫 버튼의 너비를 바꾼 전후](compare.png)

| 환경 | 변경 전 | 변경 후 | 두 번째 행의 이동 |
| --- | --- | --- | --- |
| Chrome 159, Ahem | [68 × 84](chrome-initial.png) | [164 × 36](chrome-changed.png) | 위로 48px |
| Android API 37 ARM64 에뮬레이터 | [54.1 × 83.8](initial/android.png) | [107.4 × 35.8](changed/android.png) | 위로 126물리 픽셀 |
| iPhone 17 Pro, iOS 26.2 시뮬레이터 | [54.7 × 84](initial/ios.png) | [109.7 × 36](changed/ios.png) | 위로 144물리 픽셀 |

크기는 CSS px 단위다. 모바일은 바깥 테두리를 포함한 물리 픽셀 수를 배율로 나누고 소수 첫째 자리까지 표시했다. Chrome의 영문 글리프가 네모인 것은 고정 폭을 검증하는 Ahem 글꼴의 특성이다. 96px로 제한한 다섯째 행의 글자는 Chrome 고정 글꼴에서 세 줄, 두 모바일 시스템 글꼴에서 두 줄이다.

## 비교 방법

- [Chrome 재측정](../../../../tools/css-reference/verify-text-intrinsic-width.mjs)은 고정 글꼴 두 개를 임시 문서에만 넣는다. [좌표](../../../../tests/fixtures/css/references/text-intrinsic-width.json)에서 상태별 상자 26개를, [조건별 결과](../../../../tests/fixtures/css/references/text-intrinsic-width-cases.json)에서 태그 2개 × 부모 배치 6개 × 너비 4개 × 부모 너비 4개 × 스타일 8개를 비교한다. 호스트의 [Rust 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/intrinsic_width.rs)는 상자의 위치와 크기, 글자 시작점과 줄 수, 줄별 진행 길이, 터치 대상을 확인한다. 좌표와 길이의 허용 오차는 0.5 CSS px다.
- 가로와 세로 Flex의 역방향 및 세로 늘림을 추가하면서, 부모의 확정 너비로 먼저 높이를 재는 오류를 검출했다. 예를 들어 너비 52px인 세로 Flex의 `max-content` 버튼은 164 × 36px여야 하는데 수정 전에는 164 × 84px였다. 크기가 자동일 때만 정렬에 따라 늘리도록 바꿨다.
- [화면 검사](../../../../tools/css-reference/text-intrinsic-width.test.mjs)는 화면의 테두리와 주황색 표식의 위치, 줄마다 글자가 보이는지, 같은 문구의 버튼과 일반 블록 너비가 일치하는지 검사한다. 위치와 크기는 원본에서 1물리 픽셀까지 차이를 허용한다. Android는 [변경 전](initial/android.json)과 [변경 후](changed/android.json) 배율 2.625, iOS는 [변경 전](initial/ios.json)과 [변경 후](changed/ios.json) 배율 3이다.
- 모바일 두 상태는 각자 앱을 설치하고 시작해 캡처했다. 변경 후 앱은 기본 스크립트 직후 같은 문서에서 버튼의 스타일을 바꾼다. 설치한 앱의 HTML과 스크립트, 실행 파일 해시를 빌드 산출물과 대조했다. 기본 예제도 다시 빌드하고 실행했다.

## 검증 범위

Android의 ANGLE과 SwiftShader, iOS 시뮬레이터의 Metal로 확인했다. 물리 기기의 성능, 실제 손가락 입력과 접근성, 기본 버튼의 UA 스타일, 중첩 인라인과 모든 내재 크기 속성은 이 결과에 포함하지 않는다. 전체 런타임 검사는 기존 Grid의 대규모 조합 실행 중 중단했다. 통과 건수는 별도로 끝까지 실행한 범위만 기록한다. Android는 SDK XML 버전과 Gradle 플러그인 8.13.2의 검증 범위(36.1)를 넘는 compile SDK 37.2에 대한 경고, iOS는 중복 디버그 맵 경고가 남았다.
