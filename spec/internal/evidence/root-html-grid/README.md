# 기본 HTML의 일반 Grid

[계획](../../../../plan/c11-7-root-html-grid.md) · [지원 범위](../../0081-c04-12-root-html-default-runtime.md#기본-html의-grid-배치) · [검사 기록](checks.log)

첫 사진의 자리를 `grid-column:span 1`에서 `span 2`로 바꾼다. 뒤의 사진이 한 칸씩 밀리고 넷째 사진은 다음 줄로 내려간다. 아래의 Grid 여섯 개는 그대로다.

![첫 사진의 자리를 바꾸기 전과 후의 Chrome, Android, iOS 화면](compare.png)

| 비교 조건 | 구현 전에 다른 조건 | 구현 후에 다른 조건 |
| --- | ---: | ---: |
| 열·행·Grid 설정 조합 1,728개 | 1,710 | 0 |
| 무작위 문서 800개 | 798 | 0 |

위 값은 고정 글꼴을 쓰는 호스트 런타임에서 비교한 결과다. 구현 전의 값에는 레이아웃 오류로 끝난 2,489개가 들어 있다.

- 둘째 Grid는 영역 이름으로 만든 화면 틀이다. 왼쪽 칸은 56px, 오른쪽 칸은 내용의 너비이고 가운데 칸이 나머지를 차지한다.
- 셋째 Grid는 `max-content` 열에 이미지와 상자를 놓았다. 가장 넓은 상자가 72px이라 첫 열도 72px이다. 마지막 줄의 상자는 `margin:0 auto`라 두 열의 가운데에 있다.
- 넷째 Grid의 오른쪽 상자는 `grid-row:1 / -1`이라 세 줄을 모두 차지한다. 주황색 상자는 `order:1`이라 같은 칸의 파란 상자 위에 그려진다.
- 여섯째 Grid는 `dense` 배치다. 문서에서 뒤에 있는 16px 상자가 첫 줄의 남은 칸에 들어간다.
- 모바일 화면에서는 색 경계에서 2 CSS px 넘게 떨어진 지점을 화면마다 10만 곳 넘게 비교했다. RGB 값의 차이는 모두 3 이하였다. 본문 글자와 이미지 안쪽은 이 비교에 넣지 않았다.
- [HTML](../../../../tests/fixtures/css/c11/root-html-grid.html)은 같고 변경 후 앱은 시작할 때 [V8 코드](../../../../tests/fixtures/css/c11/root-html-grid-update.js)로 첫 사진의 스타일을 바꾼다. 변경 전과 후는 각각 설치해 실행했다. 두 상태 모두 상자 47개, 이미지 1개와 텍스트 1개를 제출했다. 기본 앱으로 복원한 뒤에는 상자 3개가 그려졌다.

| 실행 | 변경 전 | 변경 후 |
| --- | --- | --- |
| Chrome 159 | [화면](chrome-initial.png) | [화면](chrome-changed.png) |
| Android ARM64 에뮬레이터 · ANGLE과 SwiftShader | [화면](initial/android.png) · [기록](initial/android.json) | [화면](changed/android.png) · [기록](changed/android.json) |
| iPhone 17 Pro 시뮬레이터 · Metal | [화면](initial/ios.png) · [기록](initial/ios.json) | [화면](changed/ios.png) · [기록](changed/ios.json) |

## 비교와 재현

1. 저장소 루트에서 `node tools/css-reference/verify-root-html-grid.mjs`를 실행하면 Chrome으로 [두 상태의 상자 43개](../../../../tests/fixtures/css/references/root-html-grid.json)와 [조건 2,528개](../../../../tests/fixtures/css/references/root-html-grid-cases.json)를 다시 측정한다. 무작위 문서는 [시드가 고정된 생성기](../../../../tools/css-reference/grid-tree-samples.mjs)로 만들어 실행할 때마다 같다.
2. `cargo test --locked -p spinon-runtime --lib -- flex_tests::root_grid`로 [호스트 비교](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/root_grid.rs)를 실행한다. Grid와 부모, Grid 안의 모든 상자와 줄의 기준선을 0.1 CSS px 이내에서 비교하고 두 상태의 입력 대상을 확인한다. 배치 규칙 아홉 가지를 하나씩 틀리게 바꾸면 여덟 가지는 이 검사가 실패한다. 남은 공간을 1/64px 단위로 버리는 규칙은 차이가 0.1px보다 작아 여기서는 드러나지 않고 [기록한 장면과 비교하는 레이아웃 검사](../../../../crates/spinon-layout/src/grid_recorded_row_span_tests.rs)가 실패한다.
3. `node --test tools/css-reference/root-html-grid.test.mjs`로 [모바일 화면과 제출 기록](../../../../tools/css-reference/root-html-grid.test.mjs)을 검사한다. 이전 화면 재사용, 다른 문서의 화면, 좌표 원점 변경, 리비전 불일치, 중복 조건과 달라진 무작위 문서를 별도 사본에 주입해 검사가 실패하는지 확인했다.

저장하지 않은 무작위 문서 11,200개도 비교했고 7개가 달랐다. 셋은 차이가 0.4px보다 작고, 나머지 넷에는 백분율로 정한 행이나 여백, 간격이 들어 있다.

## 전용 경로를 없애며 바뀐 결과

기본 HTML 전용 경로가 받던 장면은 모두 새 경로로 배치한다. 그동안 저장한 Chrome 장면 1,129,920개를 모두 다시 배치해 좌표가 같은지 확인했다. 전에는 거부하던 다음 입력도 이제 배치한다.

- 고정 행 뒤에 `grid-auto-columns`로 열을 더 만드는 `dense` 배치
- 줄 번호로 놓은 항목이 목록 밖으로 나가 행과 열을 함께 더 만드는 배치
- 계산식을 쓴 간격과 안쪽 여백, 테두리가 있는 Grid

값이 너무 커서 위치를 유한한 숫자로 나타낼 수 없는 간격은 계속 오류로 끝난다. Chrome은 이 값을 33,554,431px 근처로 줄인다.

## 배치 엔진에서 함께 고친 문제

- 자동 크기 상자를 깊이 겹치면 단계마다 측정 횟수가 두 배로 늘었다. 측정 결과를 저장하는 방식을 고쳐 깊이에 비례하게 했다. HTML 파서가 허용하는 252단계를 0.1초 안팎에 배치한다.
- 자동 크기 Grid를 1,022단계 겹치면 8 MiB인 CSS 작업 스레드의 스택이 넘쳤다. 이제 5.5 MiB 안에서 끝난다.

## 남은 차이

- `justify-items`와 `justify-self`의 `baseline`, 서브그리드는 오류로 보고한다. 절대·고정·`sticky` 위치 항목은 뒤에 [C12.7](../root-html-absolute/README.md)과 [C12.9](../root-html-sticky/README.md)에서 받게 되었다. 백분율 간격을 준 Flex의 크기가 정해지지 않은 경우도 같다.
- 세로 Flex 안에서 높이가 줄어드는 Grid는 Chrome과 열의 너비나 행의 위치가 다를 때가 있다. `auto-fill` 행이나 `minmax(길이, 길이)` 행이 있고, 부모의 최대 높이 때문에 처음 잰 높이와 마지막 높이가 다른 경우다. 이런 배치만 모은 문서 800개 중 3개가 달랐다.
- Chrome은 앞에서 잰 크기를 저장해 두고 다시 쓴다. 크기를 잰 순서에 따라 결과가 달라지는 일부 문서에서 Spinon과 다르다.
- 여러 열을 차지하는 항목이 있고 열을 최대 크기까지 늘릴 공간이 모자라면 Chrome은 공간을 남긴다. `justify-content:start`인 120px Grid의 첫 칸에 `H H`, 다음 두 칸에 걸쳐 `HHH H`를 놓으면 첫 열이 34.66px이고 5.34px이 빈다. 명세는 한도에 닿지 않은 열에 남은 공간을 나누도록 정하므로 Spinon의 첫 열은 40px이다.
- 비율이 있는 Grid를 서로 겹치면 단계마다 계산이 두세 배로 늘어난다. Chrome 159도 같다.

실기기와 하드웨어 GPU, 모바일 화면의 실제 터치 입력은 이번 범위에 포함하지 않았다.
