# C12.4 · 여러 줄 Flex와 묶음의 그리기 순서

[계획](../../../../plan/c12-4-flex-line-paint-order.md) · [내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/flex-line-order.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-flex-line-order.json) · [검사 기록](checks.log)

줄이 나뉜 Flex에서 겹친 항목 가운데 무엇이 위에 보이는지를 Chrome과 맞췄다. `overflow`를 쓰는 화면에서 Flex 항목의 자식이 부모 배경에 가려지던 문제도 함께 고쳤다.

## 화면에서 달라진 점

묶음마다 파랑, 빨강, 초록, 주황 상자를 차례로 적고 한 줄에 두 개씩 놓았다.

| Chrome 154 | Android API 37 에뮬레이터 | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| ![다섯 묶음의 맨 위 상자는 주황, 초록, 빨강, 파랑, 초록이다](chrome.png) | ![Chrome과 같은 순서로 겹친 다섯 묶음](android.png) | ![Chrome과 같은 순서로 겹친 다섯 묶음](ios.png) |

| 묶음 | 맨 위 상자 | 수정 전 |
| --- | --- | --- |
| `row wrap` | 주황 | 같음 |
| `row-reverse wrap` | 초록 | 파랑 |
| `row wrap-reverse` | 빨강 | 주황 |
| `row-reverse wrap-reverse` | 파랑 | 같음 |
| `column-reverse wrap` | 초록 | 파랑 |

Chrome은 일반 항목을 배치한 순서로 그린다. 역방향 주축이면 줄 안에서만 뒤집고, `wrap-reverse`이면 줄의 순서를 뒤집는다. 수정 전에는 역방향이면 모든 줄의 항목을 한꺼번에 뒤집었고, `wrap-reverse`는 순서에 반영하지 않았다.

`overflow`를 다루는 프로필에서는 아래의 자식이 보이지 않았다. 항목의 배경을 자식보다 나중에 그렸기 때문이다.

```html
<div style="display:flex">
  <div style="background-color:#2866f6">
    <!-- 부모 배경에 가려지던 자식 -->
    <div style="width:40px;height:20px;background-color:#e5484d"></div>
  </div>
</div>
```

## 비교 결과

그리기 순서와 좌표의 입력 대상을 함께 비교했다.

| 장면 | 개수 | 수정 전에 다른 장면 | 수정 후 |
| --- | ---: | ---: | ---: |
| 두 줄로 나뉜 네 항목 | 6,144 | 540 | 0 |
| 중첩된 Flex · `z-index` 프로필 | 144 | 80 | 0 |
| 중첩된 Flex · `overflow` 프로필 | 144 | 144 | 0 |
| 한 줄에 겹친 항목 · [이전 기준](../c12-4-flex-paint-order-2026-12-22/README.md) | 7,596 | 0 | 0 |

- Chrome for Testing 154.0.8037.98, 배율 1에서 맨 위 상자를 픽셀로 읽고 숨기기를 반복했다. 이 순서는 모든 장면에서 `elementsFromPoint`와 같았다.
- 네 항목에는 일반, 정수 `z-index`, `relative`, `absolute`를 모두 조합했다. 중첩 장면은 한 쌓임 맥락에 Flex 세 개를 두고 방향과 줄바꿈을 바꾼다.
- 순서를 정하는 코드 여덟 곳을 하나씩 잘못 바꾸면 [Rust 검사](../../../../crates/spinon-style-to-render/src/stacking/tests/c12_4_flex_line_order.rs)가 모두 실패한다.

```sh
SPINON_CHROMIUM_BIN=<Chrome 154 실행 파일의 절대 경로> \
  node tools/css-reference/capture-c12-4-flex-line-order.mjs
cargo test --locked -p spinon-style-to-render --lib flex_line_order
```

## 중첩 구조 비교

블록과 Flex를 세 겹까지 무작위로 겹친 문서 12,000개도 두 프로필에서 한 번씩 비교했다. 측정 지점이 상자를 벗어난 4개는 뺐다. 이 문서들은 저장하지 않았다.

| 문서 | 개수 | 다른 문서 |
| --- | ---: | ---: |
| `order`가 모두 0 | 5,999 | 0 |
| `order`를 섞음 · 한 맥락의 위치 지정·`z-index` 상자가 모두 같은 부모 | 2,354 | 0 |
| `order`를 섞음 · 부모가 다른 상자가 한 맥락에 섞임 | 3,643 | 1,175 |

마지막 줄은 [이전에 다르게 두기로 한 경우](../c12-4-flex-paint-order-2026-12-22/README.md#chrome과-다르게-둔-경우)다. Chrome은 부모가 다른 상자가 섞이면 `order`를 무시하고 문서 순서로 그릴 때가 있다. 스피논은 규격대로 `order`를 따른다.

## 모바일 앱

- Android는 `SurfaceView`를 PixelCopy로, iOS는 Metal 표면을 직접 읽었다. 다섯 묶음의 색과 상자 27개의 위치, 그리기 순서가 모두 Chrome과 같았다. [Android 기록](android.log) · [iOS 기록](ios.log) · [측정값과 앱 해시](mobile-summary.json)
- 기존 장면을 합한 표면 비교는 Android 29개 장면 41점, iOS 24점이 모두 일치했다.
- 위 iOS 이미지는 시뮬레이터 화면을 잘라 낸 것이라 색이 조금 밝다. 색은 Metal 표면의 값으로 비교했다.
- iOS 통합 로그는 1,024바이트가 넘는 줄을 자른다. 상자가 많은 장면의 기록은 여러 줄로 나눠 적고, 비교 도구가 빠진 줄이 없는지 확인한 뒤 이어 붙인다.
- `overflow` 프로필에서 고친 순서는 macOS 호스트 검사로만 확인했다. 두 앱에서 따로 그리지 않았다.
- 실기기 GPU와 실제 터치 입력은 확인하지 않았다.
