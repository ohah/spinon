# 기본 HTML 상자의 비율

[계획](../../../../plan/c07-4-root-html-aspect-ratio.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#상자의-비율) · [검사 기록](checks.log)

너비가 144px인 첫 상자의 비율을 `16 / 9`에서 `4 / 3`으로 바꾼다. 높이가 81px에서 108px로 늘고 아래의 상자가 모두 27px 내려간다.

![첫 상자의 비율을 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 비율·크기·부모 조합 2,000개 | 1,883 | 0 |
| 무작위 문서 600개 | 531 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전에 다른 조건은 모두 레이아웃 오류로 끝났다.

- 첫 행의 둘째 상자는 `flex:1`로 너비를 정하고 비율이 2인 높이를 얻는다. 셋째 상자는 높이 48px에서 너비를 구한다.
- 둘째 행은 Grid다. 오른쪽 상자는 비율이 1 대 2라 두 줄을 합친 높이가 되고, 이 높이가 Grid의 행을 늘린다.
- 셋째 행의 상자는 최소·최대 크기가 비율을 거쳐 반대쪽 축에도 적용된다. 너비가 72px이고 `max-height`가 40px인 상자는 비율이 1이어도 높이가 40px이다.
- 넷째 행의 첫 상자는 비율로 구한 높이가 18px이지만 내용이 36px이라 36px로 늘어난다. 둘째 상자는 `overflow:hidden`이라 24px로 남고 넘친 내용을 자른다. 셋째 상자의 자식은 너비와 높이가 모두 50%인 28px이다.
- 다섯째 행의 두 상자는 안쪽 여백이 8px이다. `aspect-ratio:2`는 여백을 포함한 80px에서 높이 40px을, `auto 2`는 내용 너비 64px에서 32px을 구해 여백을 더한 48px이 된다.
- 여섯째 행의 이미지는 CSS 비율 `1`을 쓰지만 `auto 1`이면 원본의 비율을 쓴다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 10만 곳 넘게 비교했다. RGB 값의 차이는 모두 3 이하였다. 본문 글자와 이미지 안쪽은 이 비교에 넣지 않았다.
- [HTML](../../../../tests/fixtures/css/c07/root-html-aspect-ratio.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c07/root-html-aspect-ratio-update.js)로 첫 상자의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 39개, 이미지 2개와 텍스트 1개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-aspect-ratio.mjs`를 실행하면 Chrome으로 [두 상태의 상자 34개](../../../../tests/fixtures/css/references/root-html-aspect-ratio.json)와 [조건 2,600개](../../../../tests/fixtures/css/references/root-html-aspect-ratio-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/ratio-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_aspect_ratio`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_aspect_ratio.rs)를 실행한다. 상자와 부모, 안쪽의 모든 상자와 줄의 기준선을 0.1 CSS px 이내에서 비교하고 두 상태의 입력 대상을 확인한다. 비율 규칙 아홉 가지를 하나씩 틀리게 바꾸면 모두 이 검사가 실패한다.
3. `node --test tools/css-reference/root-html-aspect-ratio.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-aspect-ratio.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 중복 조건과 달라진 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

저장하지 않은 무작위 문서 4,000개도 비교했다. 크기가 정해지지 않은 Flex에 백분율 간격을 준 문서 135개는 오류로 끝났고, 나머지 가운데 7개의 좌표가 달랐다.

## 남은 차이

- 비율로 높이를 정한 Grid에서 `align-content:space-evenly`나 `space-around`를 쓰면 Chrome 159는 행 사이의 공간을 두 번 더한다. 명세와 다르므로 따라 하지 않는다.
- 내용으로 너비를 정하는 상자 안에서 백분율과 비율이 서로를 기준으로 삼는 일부 문서는 Chrome과 다르다. Chrome은 측정한 순서에 따라 저장한 값을 다시 쓴다.
- `width:stretch`, `flex-basis:content`와 최소·최대 크기의 `min-content` 같은 키워드는 비율과 상관없이 오류로 보고한다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
