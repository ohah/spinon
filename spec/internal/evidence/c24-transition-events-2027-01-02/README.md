# C24.2 · 전환 이벤트

2027-01-02 · [비교 기준](../../../../plan/c24-2-transition-events.md) · [계약 0081](../../0081-c04-12-root-html-default-runtime.md#전환의-이벤트) · [앱 예제](../../../../packages/cli/examples/transition-events/App.jsx) · [검사 도구](../../../../packages/cli/scripts/transition/events.mjs)

## Chrome과 비교

[사례 41가지](../../../../tests/fixtures/css/c24/root-html-transition-events.json)를 Chrome 159에서 실제 시간으로 실행해 [받은 이벤트](../../../../tests/fixtures/css/references/root-html-transition-events.json)를 기록했다. 같은 시각에 문서를 바꾸고 60Hz로 계산한 이 엔진의 이벤트와 견줬다.

- `transitionend`의 순서와 전환마다 받은 순서, 대상, 속성 이름, 문서에 연결됐는지가 모두 같다.
- `elapsedTime`은 0.0001초까지 같다. 취소한 시각만 Chrome의 프레임에 따라 달라져 0.06초까지 허용했다.
- 함께 시작하거나 취소한 전환끼리의 순서는 비교하지 않았다. Chrome에서 사례마다 달랐다.
- `.3s`인 전환과 지연 `.1s` 뒤의 `.2s` 전환처럼 함께 끝나야 하는 경우에 f32의 오차로 순서가 바뀌던 것을 고쳤다. 기기 화면을 찍은 뒤의 수정이며, 아래 앱에는 함께 끝나는 전환이 없다.
- 생성자와 프로퍼티의 식 20개도 같다. 지원하지 않는 `animation`과 `pseudoTarget`만 뺐다.

## 앱에서 받은 기록

React 앱의 단추를 한 번 눌러 알림을 닫고, 늘어나는 상자를 되돌리고, 흐려지는 상자를 지우고, 가상 요소를 지연한 뒤 옮겼다. 전환마다 받은 이벤트를 `r`(run), `s`(start), `e`(end와 경과 시간), `c`(cancel)로 적었다.

| 한 일 | 기록 | 끝난 순서 |
| --- | --- | --- |
| 알림 닫기 | opacity `rse0.2`, transform `rse0.3` | opacity, transform |
| 가운데에서 되돌리기 | background-color `rscrse0.4`, width `rscrse0.3` | width, background-color |
| 흐려지는 중에 지우기 | opacity `rsc`, 분리된 요소에서 취소를 받음 | 없음 |
| 지연한 가상 요소 | `::after`의 margin-left `rse0.2` | margin-left |

React의 `onTransitionEnd`는 두 번, `ontransitionend`에 넣은 처리기도 두 번 불렸다. 알림은 transform이 끝난 뒤 문서에서 사라졌다. [세 환경의 기록](report.json)이 글자까지 같다.

| 실행 환경 | 처음 | 모두 마친 뒤 |
| --- | --- | --- |
| Chrome 159, 배율 1 | [화면](web-initial.png) | [화면](web-done.png) |
| Android 17 API 37 ARM64 에뮬레이터, 배율 2.625 | [화면](android-initial.png) | [화면](android-done.png) |
| iPhone 17 Pro iOS 26.2 시뮬레이터, 배율 3 | [화면](ios-initial.png) | [화면](ios-done.png) |

색이 고른 지점 18,694곳의 RGB가 Chrome과 모두 같다. 글자와 가장자리는 글꼴과 배율에 따라 달라 제외했다.

처음 실행에서는 모바일용 React 렌더러가 `onTransitionEnd`를 지원하지 않는 속성으로 거부했다. 세 프레임워크의 처리기를 모두 연결한 뒤의 결과가 위 표다. Vue와 Svelte는 [어댑터 검사](../../../../packages/vue/test/document.test.mjs)에서만 확인했다.

## 다시 검사하기

```sh
node tools/css-reference/verify-root-html-transition-events.mjs
node packages/cli/scripts/transition/events.mjs --verify spec/internal/evidence/c24-transition-events-2027-01-02
node --test packages/cli/test/transition-events.test.mjs packages/react/test/document.test.mjs
cargo test --locked -p spinon-runtime --lib -- transitions:: a_transition_recomputes
```

첫 명령은 Chrome 159와 `agent-browser`로 기준을 다시 읽는다. 앱을 다시 실행하려면 `events.mjs <새 폴더> <에뮬레이터> <시뮬레이터> <idb 소켓>`을 쓴다.

실기기, 앱을 멈췄다가 다시 연 때의 실제 이벤트, 전환 중 접근성 탐색은 확인하지 않았다.
