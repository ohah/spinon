# C23.2 · 돌리고 기울이고 뒤집은 상자

[질문 화면](../../../../tests/fixtures/css/c23/root-html-turned.html)에서 첫째 답을 접고 둘째 답을 펼치면 테두리 두 변으로 만든 화살표가 돌아간다. [V8 코드](../../../../tests/fixtures/css/c23/root-html-turned-update.js)로 클래스 7개를 바꿔 도장과 줄무늬의 기울기, 그림을 뒤집는 방향, 재생 표시와 말풍선의 꼬리도 바꿨다.

| 실행 | 처음 | 바꾼 뒤 |
| --- | --- | --- |
| Chrome 159 · 배율 2.625 | [처음](chrome-initial-2.625.png) | [변경](chrome-changed-2.625.png) |
| Android API 37 ARM64 AVD · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| Chrome 159 · 배율 3 · iOS 글꼴 | [처음](chrome-initial.png) | [변경](chrome-changed.png) |
| iPhone 17 Pro · iOS 26.2 Simulator · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

두 플랫폼에서 초기 화면과 변경한 화면을 각각 설치해 실행했다. 두 상태 모두 상자 36개와 글 10개를 그렸다. 문서와 렌더 트리 리비전은 2에서 9로 바뀌었다. 각 기록에는 HTML과 스크립트, 번들, 설치한 파일과 캡처의 SHA-256, 부팅과 화면 제출 결과가 있다. 기본 앱으로 복원한 뒤에는 상자 3개를 확인했다.

## 같은 배율의 Chrome 화면과 비교

360×530 CSS px에서 글자 영역을 뺀 픽셀을 비교했다. 각 픽셀에서 빨강·초록·파랑의 차이 가운데 가장 큰 값을 사용했다. 앞선 캡처를 보고 정한 [회귀 기준](../../../../plan/c23-2-root-html-turned-boxes.md)을 최종 앱에도 적용했다.

| 화면 | 비교한 픽셀 | 차이 3 초과 | 차이 24 초과 | 가장 큰 차이 |
| --- | ---: | ---: | ---: | ---: |
| Android 처음 | 1,007,739 | 708 | 17 | 37 |
| Android 변경 | 992,693 | 506 | 44 | 56 |
| iOS 처음 | 1,527,360 | 387 | 16 | 38 |
| iOS 변경 | 1,520,670 | 538 | 47 | 49 |

차이가 큰 곳은 테두리로 만든 화살표와 삼각형의 귀퉁이, 그림 가장자리다. 두 화면에서 해와 말풍선 꼬리, 줄무늬의 안쪽 색도 따로 확인했다.

## 회전한 목록을 끌기

[목록](../../../../tests/fixtures/css/c23/root-html-turned-scroll.html)은 너비가 180, 높이가 132 CSS px이고 높이 90 CSS px인 네 줄이 있다. 시계 방향으로 90도 돌리고 1.5배 키웠다. 문서도 화면보다 길다. Android는 ADB로 화면에서 오른쪽으로 315픽셀, iOS는 idb로 120포인트를 1.8초 동안 밀었다. 같은 거리와 시간으로 돌아왔다.

| 플랫폼 | 시작 | 오른쪽으로 민 뒤 | 다시 왼쪽으로 민 뒤 |
| --- | --- | --- | --- |
| Android | [화면](drag/android.png) · [기록](drag/android.json) | [화면](drag/android-right.png) · [기록](drag/android-right.json) | [화면](drag/android-left.png) · [기록](drag/android-left.json) |
| iOS | [화면](drag/ios.png) · [기록](drag/ios.json) | [화면](drag/ios-right.png) · [기록](drag/ios-right.json) | [화면](drag/ios-left.png) · [기록](drag/ios-left.json) |

- Android에서 목록 안의 세로 위치는 0 → 195 → 0픽셀, 화면의 파란 띠가 시작하는 가로 위치는 353 → 645 → 353픽셀이다. 195의 1.5배인 292.5픽셀과 화면에서 잰 292픽셀의 차이는 반 픽셀이다.
- iOS에서 세로 위치는 0 → 220 → 0픽셀, 파란 띠는 402 → 732 → 402픽셀이다. 220의 1.5배인 330픽셀만큼 움직였다.
- 문서와 목록 안의 가로 위치는 두 앱 모두 0에 머물렀다. 문서의 세로 위치도 0이다. 동작을 시작할 때 무시하는 거리가 있으므로 손가락의 이동 거리와 내용의 이동 거리를 구분한다.

## Chrome 기준과 재현

- `node tools/css-reference/verify-root-html-turned.mjs`로 [두 상태의 상자 33개](../../../../tests/fixtures/css/references/root-html-turned.json)를 다시 잰다. 고정 글꼴을 쓴다.
- `node tools/css-reference/verify-turned.mjs`로 [생성기](../../../../tools/css-reference/turned-samples.mjs)의 [문서 420가지](../../../../tests/fixtures/css/references/turned-pages.json)와 [배율 2.625에서 하나씩 거른 210가지](../../../../tests/fixtures/css/references/turned-pages-2.625.json)를 다시 읽는다. 스크롤한 문서 50가지는 [배율 1](../../../../tests/fixtures/css/references/turned-scrolled.json)과 [배율 2.625](../../../../tests/fixtures/css/references/turned-scrolled-2.625.json)에서 모두 읽는다. Chrome 159로 저장된 기준과 다시 잰 결과가 일치했다.
- `cargo test --locked -p spinon-runtime --lib -- flex_tests::turned:: flex_tests::transforms::`로 [장면과 기준](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/turned.rs)을 비교한다. 배율 1에서 경계의 불확실한 점을 뺀 입력 표본은 일반 문서 143,678점과 스크롤한 문서 17,727점이다. 표본은 Chrome이 반환한 요소 이름의 첫 글자를 대조하므로 이름이 같은 형제까지 구별하지 못한다. 문서 크기의 허용 차이는 축마다 1 CSS px다.
- 픽셀은 [기존 비교 방식](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/rounded_corners.rs)에 따라 색이 고른 곳의 채널 차이를 12 미만으로 제한한다. 일반 문서에서 글자와 도형의 가장자리로 표시한 부분은 130 미만, 나머지 섞인 픽셀은 30 미만이다. 스크롤한 문서에서는 섞인 픽셀에 130 미만을 허용한다. 섞인 픽셀의 평균 차이는 30 미만이다. 마지막 열은 빼고 고배율에서 가장자리로 표시된 픽셀은 비교하지 않는다.
- `node --test tools/css-reference/root-html-turned.test.mjs`로 [모바일 화면과 실행 기록](../../../../tools/css-reference/root-html-turned.test.mjs)을 검사한다. [검사 결과](checks.log)에는 수정 전 실패와 기존 검사에서 남은 실패도 적었다.

## 남은 차이

원근과 `preserve-3d`, 변환한 상자 안의 글 사이에 놓은 그러데이션은 거부한다. 비스듬한 목록의 끌기는 두 축의 끝을 따로 다루기 위해 가까운 직각으로 방향을 고른다. 돌린 글자와 밑줄의 끝, 삼각형과 색이 다른 테두리의 가장자리에서는 픽셀의 색이 다를 수 있다. 실기기와 모든 3차원 합성, 고배율의 입력 표본은 확인하지 않았다.
