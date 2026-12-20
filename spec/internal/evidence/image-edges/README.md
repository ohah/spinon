# 이미지의 테두리와 안쪽 여백

[계획](../../../../plan/c18-5-image-edges.md) · [계약 0066](../../0066-c18-3-object-fit-position.md#기본-html의-이미지-테두리와-안쪽-여백) · [공통 HTML](../../../../tests/fixtures/css/c18/image-edges.html) · [Grid 포함 HTML](../../../../tests/fixtures/css/c18/image-edges-grid.html) · [Chrome 좌표](../../../../tests/fixtures/css/references/image-edges.json) · [화면 검사](../../../../tools/css-reference/image-edges.test.mjs)

변경 전에는 정적 PNG에 테두리나 패딩을 주면 기본 HTML에서 `unsupported_root_html_default_render_style` 오류가 발생했다. 변경 후에는 아래 예시에서 진한 파란색 테두리와 연한 주황색 패딩을 남기고, 그 안에 그림을 맞춘다. 옆 글자 H의 기준선은 테두리 아래쪽에 맞춘다.

| 두 번째 이미지의 너비 또는 장면 | Chrome 159 | Android API 37 ARM64 에뮬레이터 | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| 72px | [화면](chrome-narrow.png) | [화면](narrow/android.png) · [실행 기록](narrow/android.json) | [화면](narrow/ios.png) · [실행 기록](narrow/ios.json) |
| 108px | [화면](chrome-wide.png) | [화면](wide/android.png) · [실행 기록](wide/android.json) | [화면](wide/ios.png) · [실행 기록](wide/ios.json) |
| Grid와 경계 조건 | [화면](chrome-grid.png) | [화면](grid/android.png) · [실행 기록](grid/android.json) | [화면](grid/ios.png) · [실행 기록](grid/ios.json) |

## 두 번째 그림의 높이가 바뀌는 경우

공통 HTML의 `.scaled` 너비만 72px에서 108px로 바꿨다. 원본 24 × 16px의 비율을 유지하므로 콘텐츠 높이는 48px에서 72px로 늘어난다. 가로 테두리와 패딩의 합은 32px, 세로 합은 26px이다. 첫 행은 그대로이고 두 번째 글자의 기준선과 이후 행은 24 CSS px 이동한다.

| 화면 | 아래 막대 시작 y 좌표(물리 px) | 배율 | 이동량(CSS px) |
| --- | ---: | ---: | ---: |
| Chrome | 582 → 606 | 1 | 24 |
| Android | 1,643 → 1,706 | 2.625 | 24 |
| iOS | 1,962 → 2,034 | 3 | 24 |

- Chrome의 첫 두 기준선은 원래 58px와 156px이고 너비 변경 뒤에는 58px와 180px이다. 너비를 되돌려 좌표와 화면이 복원되는지도 확인했다.
- `contain`은 96 × 80px 안의 아래쪽 96 × 64px에 그린다. `cover`는 108 × 72px로 확대한 그림 중 오른쪽 48 × 72px만 보인다. `none`과 `scale-down`은 같은 줄에서 크기와 위치를 확인한다.
- 콘텐츠 너비가 0인 이미지의 바깥 너비는 32px다. 배경과 테두리만 남는다. 마지막 블록은 투명 테두리 아래까지 배경색이 보인다. 두 모바일 앱에서 상자 22개, 그림 7개, 글자 묶음 6개를 그렸다.

## Grid와 경계 조건

첫 행의 이미지 상자 (16, 16, 56, 42) 안에 그림 (28, 26, 24, 16)을 그린다. 좌표 순서는 왼쪽, 위, 너비, 높이다. Grid 안팎 두 글자의 기준선은 모두 58px이다. 이어지는 행에서 `border-box`, 테두리와 패딩보다 작은 지정 너비, `visibility:hidden`, 소수 패딩과 `object-position:150% 100%`를 확인한다. 마지막 그림은 원본 왼쪽 12px만 보인다. 모바일에서 상자 23개, 그림 4개, 글자 묶음 8개를 그렸다.

## 재현과 판정 범위

- Chrome에서 360 × 780 CSS px, DPR 1과 Ahem을 사용했다. 디코드가 끝난 뒤 크기 0인 표식으로 기준선을 측정했다. Rust에서는 Chrome의 19개 또는 21개 상자 좌표와 이미지 배치, 기준선을 비교한다. 허용 오차는 1/64 CSS px다.
- 모바일에서는 각 HTML을 기본 앱의 `index.html`로 넣고 개별 빌드했다. Android는 GL과 ANGLE의 SwiftShader, iOS는 시뮬레이터 Metal로 실행했다. 앱 화면의 시작 y 좌표는 각각 128px와 186px다. 시스템 글꼴에 따른 줄 높이 차이를 고려해 각 행에서 테두리와 글자 획의 하단을 대조했다. 화면 경계의 오차는 물리 1px, 균일한 색은 RGB 채널별 2까지 허용했다. 글꼴 모양 전체나 화면의 절대 y 좌표가 일치한다는 의미는 없다.
- 기본 HTML을 복원한 뒤 두 플랫폼에서 다시 빌드해 실행했다. 기본 디버그 앱에서 비교 HTML, 비교 좌표 원문과 Ahem 데이터가 빠지고 Rust 단위 테스트 실행 파일에는 들어가는지 확인했다.
- 아래 명령으로 Rust 동작과 저장된 캡처를 다시 검사할 수 있다. 화면 캡처 명령은 포함하지 않는다. 모바일에서 동적으로 속성을 바꾸는 동작, 실기기 성능과 출시용 바이너리는 이번 판정 범위에 포함하지 않았다.

```sh
cargo test --locked -p spinon-runtime -p spinon-render -p spinon-render-wgpu --lib -- image_edges inline_png grid_png c18_3_object_fit geometry::image
node --test tools/css-reference/image-edges.test.mjs
```
