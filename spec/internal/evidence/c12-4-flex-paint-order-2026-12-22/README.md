# C12.4 · 겹친 Flex 자식의 그리기 순서

[내부 계약](../../0058-c12-4-stacking-context.md) · [입력](../../../../tests/fixtures/css/c12/flex-paint-order.json) · [Chrome 기준](../../../../tests/fixtures/css/references/c12-4-flex-paint-order.json) · [측정 도구](../../../../tools/css-reference/capture-c12-4-flex-paint-order.mjs) · [Rust 검사](../../../../crates/spinon-style-to-render/src/stacking/tests/c12_4_flex_paint_order.rs)

같은 자리에 겹친 Flex 자식 가운데 무엇이 위에 보이는지를 Chrome과 맞췄다. 수정 전에는 7,596개 장면 중 1,092개의 순서가 달랐고, 수정 후에는 모두 같다.

## 무엇이 달랐나

세 자식에 모두 `z-index:0`을 준 예다.

```html
<div style="display:flex;position:relative">
  <div style="order:2;z-index:0">A</div>
  <div style="order:-1;z-index:0">B</div>
  <div style="order:-99;z-index:0;position:absolute">C</div>
</div>
```

| | 아래에서 위로 그린 순서 |
| --- | --- |
| 수정 전 | B → A → C |
| Chrome 154와 수정 후 | B → C → A |

C는 `position:absolute`이므로 `order:-99`를 무시하고 `order:0`으로 다룬다. 따라서 `order:2`인 A보다 아래에 놓인다. 수정 전에는 C를 문서에 적힌 자리에 그대로 두었다.

`row-reverse`와 `column-reverse`에서는 뒤집는 범위도 달랐다. Chrome은 `z-index:auto`인 일반 항목만 역순으로 그린다. 정수 `z-index`나 위치 지정으로 별도 단계에서 그리는 상자는 뒤집지 않는다. 수정 전에는 정수 `z-index` 항목과 `relative` 항목까지 함께 뒤집었다.

| 방향 | 장면 | 수정 전 불일치 | 수정 후 불일치 |
| --- | --- | --- | --- |
| `row` | 1,899 | 138 | 0 |
| `row-reverse` | 1,899 | 408 | 0 |
| `column` | 1,899 | 138 | 0 |
| `column-reverse` | 1,899 | 408 | 0 |

## 비교 방법

Chrome for Testing 154.0.8037.98, DPR 1에서 자식 종류 14가지의 모든 두 개 조합과 세 개 조합 5가지를 측정했다. 자식마다 `order`를 -1, 0, 1로 바꿨다. 종류에는 일반 항목, 정수 `z-index`, `relative`·`absolute`·`fixed`, 일반 항목 안의 `absolute` 자손이 있다.

맨 위 상자를 화면 픽셀로 읽고 숨기기를 반복해 가려진 상자의 순서까지 확인했다. 이 순서는 모든 장면에서 `elementsFromPoint`와 같았다. Rust 검사는 같은 입력으로 그리기 순서와 좌표의 입력 대상을 함께 비교한다. 180개 장면에서는 투명한 바깥 항목이 앞에 있어 칠한 상자 대신 그 항목이 입력 대상이 되며, 이 결과도 Chrome과 같다.

```sh
SPINON_CHROMIUM_BIN=<Chrome 154 실행 파일의 절대 경로> \
  node tools/css-reference/capture-c12-4-flex-paint-order.mjs
cargo test --locked -p spinon-style-to-render --lib flex_paint_order
```

첫 명령은 다시 측정한 값을 저장된 기준과 비교한다. 기준을 새로 쓰려면 `--write`를 붙인다.

## Chrome과 다르게 둔 경우

Flex 항목 안에 또 Flex 컨테이너가 있고 그 안의 항목이 정수 `z-index`를 가지면, Chrome 154는 바깥 항목의 `order`를 무시하고 문서 순서로 그린다.

```html
<div style="display:flex">
  <div style="display:flex;order:1"><div style="z-index:0">A</div></div>
  <div style="order:0;z-index:0">B</div>
</div>
```

Chrome에서는 B가 위에, 스피논에서는 A가 위에 보인다. 안쪽이 Flex 항목이 아니라 `absolute` 자손이면 Chrome도 바깥 `order`를 따르므로 이 경우만 예외다. [CSS Flexbox의 그리기 규칙](https://www.w3.org/TR/2025/CRD-css-flexbox-1-20251014/#painting)은 `order`를 반영한 문서 순서를 쓰도록 정한다. 스피논은 이 규칙을 따르고, 차이를 검사로 고정했다. Chrome이 이렇게 동작하는 이유는 확인하지 않았다. 이 예외는 `elementsFromPoint`로만 관찰했다.

## 실행한 검사와 남은 범위

- `spinon-style-to-render` 121개, 검증 기능 네 개를 켠 빌드에서 164개, 32 MiB 스택에서 따로 실행한 깊이 1,024 검사 1개가 통과했다.
- `spinon-render` 125개, `spinon-render-wgpu` 62개, `spinon-runtime` 572개, 검증 기능을 켠 `spinon-ffi` 194개가 통과했다.
- 서식 검사와 워크스페이스 전체 Clippy가 통과했다.
- 측정과 검사는 macOS arm64에서만 했다. **Android와 iOS 앱은 이 변경으로 다시 빌드하거나 실행하지 않았다.** 새 장면의 모바일 표면 픽셀도 비교하지 않았다.
- C12.4 전체는 미완료다.
