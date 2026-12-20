# 문서에 포함된 PNG 디코드 캐시

같은 PNG를 참조하는 이미지 20개에 대해 Rust 디코더가 한 번 호출됐다. 화면에 그리는 18개가 공유하는 RGBA8 버퍼 수는 18개에서 1개로 줄었다. 두 요소는 크기가 0이라 그리지 않는다. 디코더 호출 수와 버퍼 공유는 Rust에서 측정했다. 화면 검사는 배치와 색이 바뀌었는지 확인한다.

[계획](../../../../plan/u05-2-inline-png-cache.md) · [내부 계약](../../0061-u05-png-image-decode.md#문서에-포함된-png-디코드-캐시) · [공통 입력](../../../../tests/fixtures/css/c14/grid-image-percent.html) · [이전 화면](../grid-image-percent/README.md) · [검사 기록 발췌](checks.log)

## 원본 교체와 레이아웃 변경

| 상태 | 첫 그림의 CSS 크기 | Chrome 159 | Android | iOS |
| --- | --- | --- | --- | --- |
| 초기 | 120px 열의 50%, 60 × 40px | [화면](../grid-image-percent/chrome-initial.png) · [좌표](../../../../tests/fixtures/css/references/grid-image-percent.json) | [화면](initial/android.png) · [기록](initial/android.json) | [화면](initial/ios.png) · [기록](initial/ios.json) |
| [열과 너비 변경](../../../../tests/fixtures/css/c14/grid-image-percent-update.js) | 144px 열의 75%, 108 × 72px | [화면](../grid-image-percent/chrome-changed.png) · [좌표](../../../../tests/fixtures/css/references/grid-image-percent.json) | [화면](changed/android.png) · [기록](changed/android.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |
| [첫 원본 교체](../../../../tests/fixtures/css/c14/inline-png-replace.js) | 120px 열의 50%, 60 × 30px | [화면](chrome-replaced.png) · [좌표](chrome-replaced.json) | [화면](replaced/android.png) · [기록](replaced/android.json) | [화면](replaced/ios.png) · [기록](replaced/ios.json) |

공통 HTML을 기본 앱의 `examples/bootstrap/index.html`로 넣었다. 상태별로 별도 실행했다. 초기에는 기본 `root-app.js`를 사용하고 나머지 두 상태는 각각 해당 스크립트를 한 줄 뒤에 추가해 V8에서 실행했다. 문서와 렌더 트리 리비전은 각각 2, 4, 3이다. 각 상태에서 상자 36개, 그림 18개와 텍스트 1개를 표시했다. 첫 원본은 24 × 16px에서 [녹색 PNG](../../../../tests/fixtures/resources/c18-4-async-c-slow.png) 4 × 2px로 바뀐다. 첫 그림의 시작점은 (16, 16)이다.

[화면 검사](../../../../tools/css-reference/grid-image-percent.test.mjs)는 Chrome 159의 360 × 780 CSS px, DPR 1 좌표를 사용한다. Android API 37 ARM64 에뮬레이터는 Gl과 ANGLE·SwiftShader, iPhone 17 Pro iOS 26.2 시뮬레이터는 Metal에서 실행했다. 좌표 원점과 배율은 Android (0, 128)과 2.625배, iOS (0, 186)과 3배다. 그림과 마지막 막대의 경계는 물리 1px 이내, 색은 RGB 채널별 2 이내로 비교했다.

- 초기와 너비 변경은 `ff190304d`의 동일한 입력과 번들을 사용해 기존 화면과 대조했다. 설치 파일의 해시는 달라야 한다. 원점부터 340 × 668 CSS px 영역을 물리 픽셀로 환산해 비교했다. 시스템 표시줄과 글꼴은 제외했다.
- 첫 원본 교체는 초기 화면과 비교해 첫 그림의 이전 사각형 밖이 그대로인지 검사했다. 안쪽은 새 경계와 녹색 RGB (32, 220, 80)을 검증했다.
- 검사기에서 좌표, 리비전, 이미지 수, 교체 스크립트, 색과 설치 파일 해시를 각각 틀리게 하자 실패했다. 교체 화면을 이전 화면으로 바꾸고 캡처 해시도 맞춘 경우 역시 실패했다.

## 재사용과 해제

[이미지 검사](../../../../crates/spinon-image/src/snapshot/inline_png/tests.rs)는 실제 디코더를 호출할 때마다 횟수를 기록한다. 최초 1회, 반복 0회, 한 요소만 새 원본으로 교체하면 1회, 나머지 요소가 계속 쓰던 원본으로 복귀하면 0회다. 같은 픽셀이라도 주소 표기가 달라지거나 문서 세대가 바뀌면 다시 디코드했다. 보관할 주소의 합이 1,048,576 UTF-16 코드 단위를 넘는 경우에도 현재 계산의 중복을 제거했다. 픽셀을 공유해도 요소별 비용은 그대로 계산했다. 64 MiB와 4,096개까지 허용하고 각각 그다음 요소를 거부했다.

[런타임 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_png_cache.rs)는 호스트 문서에 변경을 적용하고 이전 장면을 보유한 채 버퍼를 비교한다. 화면 너비를 360px에서 392px로 바꾸거나 첫 열과 너비를 바꾸면 새 배치가 같은 픽셀을 가리킨다. 다른 비율의 1 × 4px 원본으로 교체하면 첫 그림은 60 × 240px가 되고 나머지는 기존 픽셀을 쓴다. 손상된 원본에서 일부만 게시하지 않고 정상 입력에서 복구했다. 이미지가 모두 사라질 때의 해제와 늦게 끝나 폐기된 계산이 다음 계산에 캐시를 남기지 않는지도 확인했다.

```sh
cargo test --locked -p spinon-image --lib
cargo test --locked -p spinon-runtime --lib -- inline_png_cache
node --test tools/css-reference/grid-image-percent.test.mjs
```

검사 뒤 두 앱의 기본 HTML과 번들을 복원해 다시 설치하고 표시를 확인했다. 테스트용 HTML, 좌표와 검사 함수 이름이 기본 Android 공유 라이브러리 및 iOS 실행 파일에 들어가지 않았는지 검사했다. 빌드 중 Android의 compileSdk 호환 경고와 iOS의 중복 참조 및 V8 디버그 정보 경고가 있었다. 이번 결과로 실기기의 지연 시간, 전체 메모리 사용량, 외부 자원 로딩, 비동기 디코드 또는 GPU 텍스처 재사용을 판정하지 않는다.
