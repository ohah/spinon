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
2. [V8 소유 스레드](../../native/v8/src/spinon_frames.inc)에서 이미 예약한 requestAnimationFrame과 해당 마이크로태스크 뒤에 대상을 읽는다. 한 묶음에서 문서 세대와 문서·트리·스타일·환경·스크롤 변경 번호가 달라지거나 유효한 장면을 얻지 못하면 이전 값을 유지한다. 연속 두 번까지만 추가 프레임을 요청하고 다음 제출이나 요청을 기다린다.
3. 변경된 항목을 관찰자 생성 순서와 대상 등록 순서로 모은다. 크기 콜백을 먼저 호출하고 교차 콜백은 별도 내부 작업으로 전달한다. this와 두 번째 인자는 관찰자다. 콜백 예외는 마이크로태스크에서 보고한다. 콜백이 바꾼 문서는 다음 제출에서 관찰한다. 브라우저의 페인트 직전 재배치 반복, 반복 제한 오류와 동일한 순서를 보장하지 않는다.
4. unobserve와 disconnect는 이후 수집을 중단한다. 이미 쌓인 교차 항목은 takeRecords로 꺼내 비울 수 있다. 관찰 대상과 콜백은 해제 또는 세션 종료까지 보관하므로 앱에서 해제한다. 분리되면 빈 크기와 교차하지 않음을 보고한다. 분리 시 루트 크기는 0으로 둔다.

## 값과 범위

- 가로쓰기의 단일 블록에 대해 content-box가 기본이고 border-box도 선택할 수 있다. 선택한 크기가 바뀔 때 contentRect, contentBoxSize, borderBoxSize를 함께 제공한다. contentRect의 원점은 왼쪽·위 패딩이다. 테두리의 기기 픽셀 정렬과 내부 정밀도에 따라 브라우저와 소수부가 다를 수 있다.
- 교차 영역은 기본 뷰포트와 테두리 상자의 교집합이다. 임계값은 기본 0이고 오름차순으로 정렬한다. 최초, 임계 구간 변경, 교차 여부 변경 시 알린다. 경계만 맞닿으면 교차하되 양의 면적을 가진 상자의 교차 비율은 0이다. time은 해당 프레임 시각이다. 표시하지 않는 요소와 분리된 요소는 교차하지 않는다.
- 잘못된 대상·콜백·상자 이름과 유한하지 않은 임계값은 TypeError, 0~1을 벗어난 값은 RangeError다. 장치 픽셀 크기, 지정 루트, 기본값 이외 여백·가시성 추적·지연은 NotSupportedError로 거부한다. 관찰자와 대상의 쌍 512개, 관찰자별 임계값 256개, 대기 교차 항목 1,024개를 넘기면 QuotaExceededError다. 작업 예약이 실패하면 해당 묶음의 마지막 전송값을 바꾸지 않는다.
- 변환·다단·여러 조각, 중첩 클립, 세로쓰기와 가시 픽셀은 범위 밖이다. 지원하는 사각형이 없거나 클립이 감지된 교차 대상에는 알림을 생략할 수 있다. 실기기와 장시간 작업량은 확인하지 않았다.
