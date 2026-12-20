# 기본 HTML의 이미지 위치

[계획](../../../../plan/c18-6-image-position.md) · [계약](../../0066-c18-3-object-fit-position.md#기본-html의-이미지-위치) · [공통 입력](../../../../tests/fixtures/css/c18/image-position.html) · [스타일 변경](../../../../tests/fixtures/css/c18/image-position-update.js) · [Chrome 상자와 예상 위치](../../../../tests/fixtures/css/references/image-position.json) · [런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/image_position.rs) · [화면 검사](../../../../tools/css-reference/image-position.test.mjs) · [검사 기록](checks.log)

왼쪽 세 화면은 초기 배치, 오른쪽 세 화면은 첫 그림의 위치를 바꾼 뒤다. 세 번째 줄의 마지막 칸은 그림 전체가 콘텐츠 밖으로 벗어나 배경만 보인다. 원본 21개 중 20개를 그린다.

![Chrome, Android, iOS에서 첫 그림이 오른쪽 아래에서 왼쪽 위로 이동한 모습](compare.png)

| 환경 | 초기 | 변경 | 화면 원점과 배율 |
| --- | --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) | (0, 0) · 1배 |
| Android API 37 ARM64 에뮬레이터, Gl · SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) | (0, 128) · 2.625배 |
| iPhone 17 Pro, iOS 26.2 시뮬레이터, Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) | (0, 186) · 3배 |

## 무엇이 달라졌나

기준 커밋 `4ff9f7aa2`는 첫 그림의 위치를 두 백분율로 읽지 못해 노드 23에서 `unsupported_root_html_default_render_style` 오류로 중단됐다. 수정 후에는 맞춤 크기와 콘텐츠 크기가 정해질 때 Stylo가 계산한 위치를 적용한다.

첫 그림은 원본 24 × 16px, 콘텐츠 80 × 56px다. 콘텐츠 원점 (24, 24)에 `right 12px bottom 8px`의 이동량 (44, 32)을 더하면 (68, 56)이다. 첫 그림에 `calc(25% - 6px) top`을 적용하면 (32, 24)로 옮겨진다. 뒤이어 쓴 `right 12px bottom`은 유효하지 않아 앞선 값이 남는다. 두 번째 그림의 `right 12px`은 가로 오른쪽 정렬과 세로 12px을 뜻한다.

- Chrome에서 이미지의 디코드를 기다리고 `getBoundingClientRect()`, `getComputedStyle()`과 원본 크기를 확인했다. 기준 파일의 `expectedObjectOffsetAndSize`는 콘텐츠 원점에 대한 이동량과 맞춤 크기를 CSS로 계산한 값이다. 실제 경계와 색은 각 화면 원본에서 따로 읽었다.
- Rust에서 다섯 가지 `object-fit`의 상자와 자르기 전 그림을 1/64 CSS px 이내로 대조했다. 같은 문서의 첫 노드에 스타일을 일곱 번 바꾸며 너비와 계산식이 달라져도 디코드한 픽셀을 재사용하는지 검사했다. 잘못된 위치 다섯 가지를 인라인과 스타일시트에 각각 넣어 앞선 값을 확인했다. 같은 규칙에 잘못된 `object-fit`을 추가하면 해당 오류는 계속 보고한다.
- 모바일에서는 임시 빌드의 `examples/bootstrap/index.html`에 공통 HTML을 넣어 초기 상태를 열었다. 변경 상태는 기본 `root-app.js` 끝에 줄바꿈과 스타일 변경 스크립트를 붙여 별도로 실행했다. 두 플랫폼 모두 상자 32개, 그림 그리기 20개, 텍스트 1개를 기록했다. 문서와 렌더 트리의 리비전은 초기 2, 변경 3이다.
- `node --test tools/css-reference/image-position.test.mjs`로 그림 경계 오차가 물리 픽셀 1개 이내이고 단색 표본의 RGB 채널별 차이가 2 이내인지 확인했다. 각 플랫폼에서 원점부터 340 × 722 CSS px까지 첫 콘텐츠 상자를 제외하고 변경 전후 픽셀을 비교했다. 운영체제 표시 영역은 비교에서 제외했다.
- 별도 복사본에서 리비전, 그리기 수, 변경 스크립트, 예상 위치, 완전히 잘린 그림의 위치를 하나씩 바꾸자 각각 검사가 실패했다. 변경 화면에 초기 화면과 그 해시를 함께 넣어도 픽셀 차이를 검출했다.

## 검증 범위

관련 Rust 라이브러리 8개의 테스트 2,209개와 Grid 자동 행 거부 검사 4개, 1,024단계 쌓임 그래프 검사 1개가 통과했다. 대규모 Grid 자동 행 묶음 73개 중 위 4개만 실행했고, 릴리스 전용 C05 벤치마크 2개는 제외했다. Flex와 이미지 관련 Node 검사 113개, Rust 서식과 워크스페이스 Clippy 검사, C11.4 전용 기능을 켠 런타임 컴파일도 통과했다.

기본 HTML과 스크립트로 두 앱을 복원한 뒤 상자 3개를 표시하는지 확인했다. Android APK와 iOS 앱에서 테스트 HTML, 기준 JSON과 갱신 수식이 검출되지 않았고 Rust 테스트 바이너리에서는 HTML과 기준 JSON을 찾았다. Android Gradle 플러그인의 SDK 37.2 호환 경고와 Xcode의 Metal 레이어 중복 기호 및 V8 디버그 맵 경고는 남아 있다. 실기기 성능과 전체 CSS 호환성은 이 비교의 범위에서 제외한다.
