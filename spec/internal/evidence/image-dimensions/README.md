# HTML 이미지의 너비와 높이 비교

[계획](../../../../plan/c14-4-image-dimensions.md) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#html-이미지의-너비와-높이) · [공통 HTML](../../../../tests/fixtures/css/c14/image-dimensions.html) · [V8 속성 변경](../../../../tests/fixtures/css/c14/image-dimensions-update.js) · [Chrome 좌표](../../../../tests/fixtures/css/references/image-dimensions.json) · [화면 검사](../../../../tools/css-reference/image-dimensions.test.mjs)

첫 이미지의 너비를 72에서 108로 늘리자 높이가 원본 비율에 따라 48에서 72로 바뀌었다. 세 환경에서 아래 행과 마지막 막대가 24 CSS px씩 내려갔다.

| 상태 | Chrome 159 | Android API 37 ARM64 에뮬레이터 | iPhone 17 Pro, iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| 너비 72 | [화면](chrome-initial.png) | [화면](initial/android.png) · [기록](initial/android.json) | [화면](initial/ios.png) · [기록](initial/ios.json) |
| 너비 108 | [화면](chrome-changed.png) | [화면](changed/android.png) · [기록](changed/android.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 어떤 값을 비교했는가

동일한 24 × 16px PNG를 21곳에 사용했다. Chrome에서 뷰포트를 360 × 780 CSS px, DPR 1로 맞추고 이미지 디코드 후 문서 순서대로 `div`와 `img` 30개의 위치와 크기를 기록했다. 첫 이미지의 좌상단은 (16, 16)이다. 변경 후 너비를 다시 72로 복원했을 때 처음과 좌표와 화면 파일이 같았다.

| 입력 | 결과 크기(CSS px) | 확인할 동작 |
| --- | --- | --- |
| `width="72" height="30"` | 72 × 30 | 두 축을 모두 지정한 경우 |
| 위 입력에 CSS `height:auto` 추가 | 72 × 48 | 계산된 비율은 `auto 72 / 30`이고 배치는 원본 비율을 따른다. |
| 너비 14에 스타일시트로 54px 지정 | 54 × 36 | CSS가 속성보다 우선한다. |
| 288 × 64 블록 안에서 너비 37.5%, 높이 75% | 108 × 48 | 백분율을 포함 블록에 맞춰 계산한다. |
| 너비 88, 높이 10, 테두리와 안쪽 여백 각 4px, `border-box`, `height:auto` | 88 × 64 | 내용 영역 72 × 48에 양쪽 여백과 테두리를 더한다. |

Rust에서 두 상태와 초기 크기로 복원한 입력의 모든 좌표 및 계산 비율이 기준과 일치했다. 너비나 높이가 0인 두 이미지와 숨겨진 한 이미지는 배치만 검사했다. 그려진 18개는 원본 크기와 포인터 판정도 확인했다. 별도 입력으로 CSS 우선순위, 두 크기 속성이 있어도 손상된 PNG나 지원하지 않는 주소를 거부하는지 검사했다.

초기 비교에서 Grid의 `align-items:start`, `justify-items:start`가 지원 범위를 벗어나 해당 선언을 뺐다. Chrome에서 제거 전후의 좌표와 화면이 같았다. Grid에 들어간 두 이미지에는 고정 길이와 자동 크기만 사용했다.

## 모바일 환경과 재검사

기본 앱의 `examples/bootstrap/index.html`에 공통 HTML을 넣고 두 상태를 별도로 실행했다. 초기 상태는 기본 `root-app.js`를 사용했다. 변경 상태는 그 뒤에 개행 하나와 속성 변경 스크립트를 붙였다. V8에서 첫 이미지에 높이 30과 너비 108을 설정한 뒤 높이를 지웠고 인라인 스타일이 생기지 않았는지 검사했다. 두 플랫폼에서 각각 문서와 렌더 트리의 리비전이 초기 실행에서는 2, 변경 실행에서는 5였다. 두 실행 모두 상자 30개, 이미지 18개, 텍스트 1개를 표시했다.

| 환경 | 화면 배율 | 콘텐츠 시작 y | 마지막 막대의 위쪽 y(물리 px) |
| --- | ---: | ---: | ---: |
| Chrome | 1 | 0 | 450 → 474 |
| Android GL, ANGLE 및 SwiftShader | 2.625 | 128 | 1,309 → 1,372 |
| iOS Metal | 3 | 186 | 1,536 → 1,608 |

기기마다 화면 폭이 달라 고정 크기의 행과 블록 안에서 비교했다. 좌표에 배율과 원점을 적용한 뒤 물리 1px, 단색 부분은 RGB 채널별 2까지 허용했다. 각 실행 기록에 입력, 스크립트, 번들, 설치한 앱 파일과 캡처의 SHA-256 값을 남겼다. 실기기 속도와 변경 도중의 중간 프레임은 측정하지 않았다. 검사가 끝나고 양쪽에 기본 앱을 복원해 비교용 HTML과 변경 스크립트가 빠진 것을 확인했다.

저장소 루트에서 다음 명령으로 Rust 동작과 보존한 화면을 다시 검사할 수 있다. 새 화면을 촬영하려면 위와 같이 두 입력으로 앱을 각각 실행해야 한다.

```sh
cargo test --locked -p spinon-style -p spinon-runtime --lib -- image_dimensions inline_png grid_png image_edges aspect_ratio
node --test tools/css-reference/image-dimensions.test.mjs
```
