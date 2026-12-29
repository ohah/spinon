# 0145 · 제출 장면의 크기와 교차 관찰

2026-12-28 · 0.1.0-draft · J12 일부 · [계획](../../plan/j12-observers.md) · [비교 기록](evidence/j12-observers-2026-12-28/README.md) · [배치 조회](0142-layout-read.md)

웹은 브라우저의 [ResizeObserver](https://drafts.csswg.org/resize-observer/)와 [IntersectionObserver](https://w3c.github.io/IntersectionObserver/)를 사용한다. 모바일은 플랫폼 프레임을 공급하는 비공개 V8 문서 앱에서 [제한한 관찰자](../../native/v8/src/spinon_dom_observers.inc)를 설치한다.

```js
const item = document.getElementById('sample')
const size = new ResizeObserver(([entry]) => {
  console.log(entry.contentRect.width, entry.borderBoxSize[0].blockSize)
})
const view = new IntersectionObserver(([entry]) => {
  console.log(entry.isIntersecting, entry.intersectionRatio)
}, {threshold: [0, 0.75]})
size.observe(item, {box: 'border-box'})
view.observe(item)
function stop() {
  size.unobserve(item)
  view.disconnect()
}
```

## 시점

1. 새 관찰 대상을 등록하면 프레임을 한 번 요청한다. [GPU 호스트](../../crates/spinon-ffi/src/runtime_gpu/renderer.rs)는 장면을 성공적으로 제출하고 잠금을 놓은 뒤 변경을 알린다. [프레임 요청](../../crates/spinon-runtime/src/session/frames.rs)은 대기 중인 신호를 모으고, 비활성일 때 보류한다. 등록을 유지하는 것만으로 다음 프레임을 계속 요청하지 않는다.
2. [V8 소유 스레드](../../native/v8/src/spinon_frames.inc)에서 이미 예약한 requestAnimationFrame과 해당 마이크로태스크 뒤에 대상을 읽는다. 한 묶음에서 문서 세대와 문서·트리·스타일·환경·내재 크기·스크롤 변경 번호가 달라지거나 유효한 장면을 얻지 못하면 이전 값을 유지한다. 연속 두 번까지만 추가 프레임을 요청하고 다음 제출이나 요청을 기다린다.
3. 변경된 항목을 관찰자 생성 순서와 대상 등록 순서로 모은다. 크기 콜백을 먼저 호출하고 교차 콜백은 별도 내부 작업으로 전달한다. this와 두 번째 인자는 관찰자다. 콜백 예외는 마이크로태스크에서 보고한다. 콜백이 바꾼 문서는 다음 제출에서 관찰한다. 브라우저의 페인트 직전 재배치 반복, 반복 제한 오류와 동일한 순서를 보장하지 않는다.
4. unobserve와 disconnect는 이후 수집을 중단한다. 이미 쌓인 교차 항목은 takeRecords로 꺼내 비울 수 있다. 관찰 대상과 콜백은 해제 또는 세션 종료까지 보관하므로 앱에서 해제한다. 분리되면 빈 크기와 교차하지 않음을 보고한다. 분리 시 루트 크기는 0으로 둔다.

## 값과 범위

- 가로쓰기의 단일 블록에 대해 content-box가 기본이고 border-box와 device-pixel-content-box도 선택할 수 있다. 선택한 크기가 바뀔 때 contentRect, contentBoxSize, borderBoxSize, devicePixelContentBoxSize를 함께 제공한다. contentRect의 원점은 왼쪽·위 패딩이다. 테두리의 기기 픽셀 정렬과 내부 정밀도에 따라 브라우저와 소수부가 다를 수 있다.
- 기본 루트의 교차 영역은 여백을 적용한 뷰포트, 사각형 잘림 영역과 테두리 상자의 교집합이다. 임계값은 기본 0이고 오름차순으로 정렬한다. 최초, 임계 구간 변경, 교차 여부 변경 시 알린다. 경계만 맞닿으면 교차하되 양의 면적을 가진 상자의 교차 비율은 0이다. time은 해당 프레임 시각이다. 표시하지 않는 요소와 분리된 요소는 교차하지 않는다.
- 잘못된 대상·콜백·상자 이름과 유한하지 않은 임계값은 TypeError, 0~1을 벗어난 값은 RangeError다. 가시성 추적과 정수 밀리초로 변환한 뒤 0이 아닌 지연은 NotSupportedError로 거부한다. 관찰자와 대상의 쌍 512개, 관찰자별 임계값 256개, 대기 교차 항목 1,024개를 넘기면 QuotaExceededError다. 작업 예약이 실패하면 해당 묶음의 마지막 전송값을 바꾸지 않는다.
- 변환·다단·여러 조각, 둥근 잘림, 세로쓰기와 가시 픽셀은 범위 밖이다. 지원하는 사각형이 없거나 둥근 잘림이 감지된 교차 대상에는 알림을 생략할 수 있다. 실기기와 장시간 작업량은 확인하지 않았다.

## 중첩 창의 교차

2026-12-29 · 0.1.0-draft · [계획](../../plan/j12-nested-intersection.md) · [예제](../../packages/cli/examples/clip/App.jsx) · [Chrome과 두 모바일 대조](evidence/j12-nested-intersection-2026-12-29/README.md)

- [배치 조회](../../crates/spinon-runtime/src/session/ua_cascade/dom_layout.rs)가 제출 장면에서 대상의 사각형 잘림과 각 조상 창의 경계를 읽는다. 창마다 자신을 옮기는 물리 픽셀 수를 배율로 나눠 CSS 좌표에서 뺀다. 각 축에서 시작점 중 최댓값과 끝점 중 최솟값을 구한다. 시작이 끝보다 크면 분리, 같으면 접촉이다.
- 내부 응답의 clip은 조상 창끼리 겹친 왼쪽·위·오른쪽·아래 좌표 네 개다. 제한이 없는 축은 null 두 개로 표시하고 두 축 모두 제한이 없는 대상은 생략한다. 둥근 잘림은 clipped로 구분하고 관찰하지 않는다. 교차 영역만 제한하며 rootBounds, boundingClientRect, 크기 관찰값은 자르지 않는다. 다른 요소가 앞을 덮는지 판정하지 않는다.
- 위치만 달라지거나 연속 스크롤 끝에서 같은 임계 구간에 머물면 이전 콜백의 값이 최종 위치와 다를 수 있다. 아래 예제에서 절반 이상 보이는 동안에는 위치를 매 프레임 알려 주지 않는다.

```js
const box = document.getElementById('sample')
const observer = new IntersectionObserver(([entry]) => {
  console.log(entry.intersectionRect.height, entry.intersectionRatio)
}, {threshold: [0, 0.5]})
observer.observe(box)
```

## 뷰포트 여백

2026-12-29 · 0.1.0-draft · [계획](../../plan/j12-viewport-margin.md) · [웹과 모바일에서 비교한 기록](evidence/j12-viewport-margin-2026-12-29/README.md)

```js
const row = document.getElementById('sample')
const near = new IntersectionObserver(([entry]) => {
  if (entry.isIntersecting) prepare(entry.target)
}, {rootMargin: '0px 0px 64px', threshold: 0})
near.observe(row)
// 화면을 닫을 때
near.disconnect()
```

- 기본 루트에서 rootMargin은 위·오른쪽·아래·왼쪽 순서다. CSS의 네 변 축약 규칙으로 한 값부터 네 값까지 받는다. 예제는 아래 경계를 64 CSS px 늘려 요소가 화면에 들어오기 전에 준비할 수 있다. 비어 있거나 생략한 값은 네 변 모두 0px이다. 생성 후 rootMargin을 읽으면 네 값이 공백으로 구분된다.
- 부호와 지수가 있는 px 또는 %를 받는다. 단위 없는 0, 지원하지 않는 단위, 잘못된 개수와 계산식은 SyntaxError다. Symbol 변환은 TypeError다. 모바일은 수치의 절댓값이 1,000,000을 넘으면 NotSupportedError로 제한한다. CSS 이스케이프 단위, 아주 작거나 큰 수의 직렬화와 모든 반올림 경계는 미검증이다.
- Chrome 159의 기본 루트에 맞춰 px는 아래쪽 정수로 내림한다. 백분율은 좌우에 너비, 상하에 높이를 쓰며 해당 축의 물리 픽셀 기준으로 계산한 뒤 소수부를 버리고 CSS px로 바꾼다. 매번 최신 제출 장면의 뷰포트와 배율을 사용한다. 음수로 영역을 줄이면 각 길이의 하한은 0이다.
- rootBounds에 여백이 반영된다. 그 영역과 조상 창의 교집합으로 intersectionRect를 구한다. 여백을 늘려도 중첩 스크롤 창에서 가린 부분은 나오지 않는다. 같은 요소를 여러 관찰자가 서로 다른 여백으로 읽을 수 있다. 이 계산은 boundingClientRect와 크기 관찰자의 값에 영향을 주지 않는다.

## 내용 영역의 기기 픽셀

2026-12-29 · 0.1.0-draft · [계획](../../plan/j12-device-pixels.md) · [배율별 비교](evidence/j12-device-pixels-2026-12-29/README.md)

```js
const observer = new ResizeObserver(([entry]) => {
  const size = entry.devicePixelContentBoxSize[0]
  console.log(size.inlineSize, size.blockSize)
})
observer.observe(document.getElementById('sample'), {box: 'device-pixel-content-box'})
```

- 가로쓰기 단일 상자에서 inlineSize는 기기 픽셀 너비, blockSize는 기기 픽셀 높이다. devicePixelContentBoxSize는 변경할 수 없는 목록이며 한 항목을 담는다. contentRect와 contentBoxSize, borderBoxSize는 여전히 CSS px다.
- Chrome 159에서 관찰한 규칙을 쓴다. 각 축에서 상자의 테두리 시작 좌표에 내용 길이를 더한 점과 시작 좌표를 각각 배율에 맞춰 가장 가까운 픽셀로 반올림하고 둘의 차이를 구한다. 같은 내용 길이여도 배율이나 상자의 위치가 달라지면 한 픽셀 차이가 날 수 있다. 변환을 적용한 여러 조각과 반올림 경계의 모든 브라우저 조합은 미검증이다.
- 관찰자마다 대상에 지정한 상자의 크기를 기준으로 변경을 판단한다. 이미 보고한 값이 같으면 알림을 생략한다. 관찰 종류를 바꾸면 다음 장면에서 새 기준으로 알린다. 인식하지 못하는 이름은 TypeError로 거부하고 이미 등록한 관찰 종류는 유지한다.

## 관찰 루트

2026-12-29 · 0.1.0-draft · [비교 기준](../../plan/j12-observer-root.md) · [실행 자료](evidence/j12-observer-root-2026-12-29/README.md)

```js
const list = document.getElementById('list')
const observer = new IntersectionObserver(entries => {
  for (const entry of entries) {
    console.log(entry.target.id, entry.intersectionRatio)
  }
}, {root: list, rootMargin: '0px 0px 24px', threshold: [0, 0.5, 1]})
observer.observe(document.getElementById('last'))
```

- root를 생략하거나 null을 넣으면 뷰포트를 기준으로 한다. 앱의 document도 같은 영역을 쓰며 root를 읽으면 지정한 객체가 돌아온다. 다른 객체나 텍스트 노드는 TypeError로 거부한다. HTML 요소를 지정하면 그 자손과의 교차를 관찰한다. 루트 자신, 다른 가지의 요소, 연결이 끊긴 대상은 교차하지 않으며 세 사각형이 모두 0이다.
- 가로쓰기의 단일 일반 블록에서 overflow로 잘리는 루트는 테두리를 제외한 패딩 상자, 그 외에는 테두리 상자를 사용한다. 그 영역에 rootMargin을 적용한 다음 루트와 대상 사이의 사각형 창을 축별로 겹친다. 루트 바깥의 스크롤 창과 화면은 교차율에 넣지 않는다. 따라서 실제 화면 밖의 요소도 지정한 목록 안에서는 교차할 수 있다.
- 한 번의 검사에서 같은 요소의 좌표와 부모를 재사용한다. 다른 제출 장면의 결과가 섞이면 알림과 임계값 변경을 보류한다. 이전 알림 소비와 재시도는 [기존 순서](#시점)를 따른다. 대상과 중간 상자가 절대 또는 고정 위치인 경우, 지원하지 않는 상자나 둥근 잘림은 교차 관찰을 보류한다. 변환, 다른 문서, 한 축만 잘리는 루트와 실제 합성 후 가시성은 검증하지 않았다.

## 스크롤 여백

```js
const watch = new IntersectionObserver(entries => {
  for (const entry of entries) {
    if (entry.isIntersecting) prepare(entry.target)
  }
}, {root: list, scrollMargin: '8px 4px', threshold: [0, 0.5]})
watch.observe(item)
```

- `scrollMargin`의 네 방향, 부호, 수치 제한과 예외는 [뷰포트 여백](#뷰포트-여백)과 같다. 네 값이 모두 0이면 단위와 무관하게 `0px 0px 0px 0px`를 읽는다.
- 뷰포트 또는 문서에는 항상 적용한다. 요소 루트와 그 아래의 중간 창은 계산된 overflow가 hidden, auto, scroll인 경우에 해당 창의 패딩 상자를 늘리거나 줄인다. visible에는 적용하지 않는다. 창마다 따로 적용한 뒤 교집합을 구한다. 각 창의 너비와 높이가 해당 축의 백분율 기준이다.
- 루트는 rootMargin을 먼저 반영하고 그 결과에 scrollMargin을 적용한다. rootBounds는 rootMargin까지만 반영한다. 대상의 원래 상자, 다른 관찰자의 상태와 실제 스크롤 위치는 바꾸지 않는다. 예제의 위·아래 여백은 8 CSS px, 좌우는 4 CSS px이다.
- [모바일 대조](evidence/j12-scroll-margin-2026-12-29/README.md)는 hidden과 visible의 일반 블록에 한정한다. [후속 문서 렌더링 대조](evidence/c13-document-clip-2026-12-29/README.md)에서 clip으로 바뀐 창은 자르면서 여백으로 늘리지 않는지 확인했다. 둥근 잘림, 실제 스크롤 중의 중간 프레임과 실기기는 검증 범위 밖이다.

## 교차 임계값과 옵션

- 생성자는 콜백을 먼저 검사하고 delay, root, rootMargin, scrollMargin, threshold, trackVisibility 순서로 옵션을 읽고 변환한다. 생략하거나 null인 옵션은 빈 사전과 같다. 정수가 아닌 유한한 지연 시간은 소수점 아래를 버린다. 지원 범위에서는 delay가 0, trackVisibility가 false다.
- threshold에 숫자 하나 또는 반복 가능한 값을 지정한다. 반복자를 한 번만 읽고 각 값을 유한한 수로 변환한다. 문자열 하나는 통째로 수로 바꾼다. 빈 목록은 기본값 하나로 바꾼다. thresholds를 읽을 때마다 중복을 유지한 새 배열을 동결해 반환한다.
- 단정밀도로 반올림한 임계값이 0~1 범위에 드는지 검사한다. 교차 면적을 전체 면적으로 나눈 값도 단정밀도로 반올림해 intersectionRatio로 제공한다. 비율이 임계값과 같으면 높은 쪽 구간에 포함한다. [10% 경계 양쪽에서 이동한 결과](evidence/j12-observer-options-2026-12-29/README.md)를 비교했다.
- ResizeObserver.observe는 대상을 검사한 뒤에 옵션 사전에서 box를 읽는다. 두 종류 모두 옵션에 null과 undefined 외의 원시값을 전달하면 TypeError가 발생한다.

## 크기 알림 도중의 등록 변경

같은 장면의 크기 알림을 여러 관찰자에게 보낼 때 먼저 호출한 콜백에서 뒤에 호출할 관찰자의 등록을 바꿀 수 있다.

- 뒤 관찰자의 콜백 직전에 수집 당시와 동일한 등록만 남긴다. 일부만 해제하면 나머지를 순서대로 전달하고, 모두 해제하면 빈 배열로 호출하지 않는다. 이미 호출한 콜백의 배열은 바꾸지 않는다.
- 같은 대상과 같은 관찰 상자로 다시 observe하면 순서와 직전 값이 유지된다. 해제 후 등록하거나 상자를 바꾸면 맨 뒤에 새로 등록한다. 취소한 항목의 값은 전달하지 않고 다음 장면에서 새 기준으로 수집한다. 상자 변경은 관찰 수를 늘리지 않는다.
- 이 규칙은 ResizeObserver에 적용한다. 대기 중인 IntersectionObserver의 항목은 관찰 해제 후에도 takeRecords로 읽을 수 있다.

[첫 전달, 다음 전달, 너비 변경과 복원](evidence/j12-resize-batches-2026-12-29/README.md)에서 비교했다. 콜백이 직접 크기를 계속 바꿀 때 페인트 전에 다시 배치하는 횟수와 반복 제한 오류는 포함하지 않는다.
