# 0112 · 높이가 다른 긴 문서 목록

**계약 버전** `0.1.0-draft` · U07·U08

[동작 근거](evidence/u07-document-list-2026-12-28/README.md) · [예제](../../packages/cli/examples/list/App.jsx) · [구현](../../packages/react/src/virtual-list.mjs)

## 앱

```jsx
import { VirtualList } from '@spinon/react/virtual-list';

const heights = [80, 112, 80];
export default function App() {
  return <VirtualList heights={heights} overscan={2}
    renderRow={i => <button>기록 {i + 1}</button>} />;
}
```

- [문서 앱](../api/cli.md#긴-목록)의 Vite와 Rspack 빌드에서 제공한다. 목록은 문서 맨 위에서 시작한다. body 여백을 0으로 놓고 행 바깥 div와 앞뒤 빈 div에 별도의 여백·테두리·높이를 주지 않는다.
- heights는 각 행이 차지하는 CSS 픽셀 높이의 배열이다. 양의 정수이며 합은 최대 16,777,215다. 배열을 직접 수정하지 말고 새 배열을 넘긴다. 목록이 변할 때 누적 위치를 다시 계산한다. 높이를 주지 않은 콘텐츠 측정이나 스크롤 기준점 고정은 제공하지 않는다.
- renderRow(index)는 0부터 시작하는 인덱스를 받는다. itemKey(index)는 기본으로 인덱스를 사용한다. 삽입·재정렬이 있으면 데이터의 안정적인 키를 준다. 같은 키로 계속 화면에 남은 행은 인스턴스를 유지한다. 범위를 벗어난 행은 해제하며 나중에 돌아올 때 필요한 상태는 앱에서 키별로 보관한다.
- 화면 상단보다 아래에서 끝나고 하단보다 위에서 시작하는 행을 이진 탐색으로 찾는다. 앞뒤에 여유 행 overscan(기본 2)을 추가한다. 화면 밖 나머지 높이는 두 div로 보존한다. 빈 배열은 행을 생성하지 않는다. 높이·여유 개수 오류는 RangeError, 배열이 아니거나 현재 창의 문자열 키가 중복되면 TypeError다.
- [문서 어댑터](0102-react-document.md)의 한 커밋은 기존대로 최대 256개 연산을 허용한다. 한 번에 생성하는 행이 너무 많거나 복잡해 이 제한을 넘으면 커밋이 거부된다. 예제는 72·96픽셀의 행 10,000개 중 한 행을 누르면 높이를 48 늘린다. 중첩 스크롤·다단 목록·모든 뷰포트 크기의 임의 자식 비용을 보장하지 않는다.

## 호스트

- 웹은 React DOM을 쓰며 scroll·resize에서 위치와 창 높이를 읽고 해제 시 두 구독을 없앤다. 모바일은 [앱 호스트](../../packages/cli/native/app.h)가 레이아웃과 입력 뒤 draw 전에 `spinon_runtime_gpu_host_sync_viewport(host, timeout_ms, output, capacity)`를 호출한다. [0109](0109-document-controls.md)의 렌더 큐와 호출 중 유효한 버퍼 수명 규칙을 따른다. 제한 시간은 CSS 계산 대기에 적용한다. 성공은 0이다. null 포인터, 0인 제한 시간·용량, 현재 장면 불일치, JS·레이아웃 실패는 0 이외 오류다.
- [동기화](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)는 현재 장면에서 물리 스크롤을 배율로 나눈 위치와 CSS 뷰포트 높이를 읽는다. div의 onViewportChange가 등록되면 내부 표식 data-spinon-viewport를 둔다. [V8](../../native/v8/src/spinon_v8.cc)은 예약 번호 0과 숫자 두 개를 전달한다. 위치는 0 이상, 높이는 0 초과의 유한한 수다. 분리된 콜백은 호출하지 않는다. 문서가 갱신되면 스크롤을 보존해 새 장면을 발행하고, 그대로면 기존 장면을 그린다.
- Android의 VelocityTracker와 iOS의 UIPanGestureRecognizer에서 손을 뗄 때의 세로 속도를 얻는다. [공통 계산](../../packages/cli/native/momentum.h)은 속도에 초당 지수 감쇠 계수 5를 적용하고 누적 이동량의 반올림 차이를 보낸다. 앞선 제출이 끝나면 다음 프레임을 예약한다. 경계, 긴 중단(250ms 초과), 새 터치, 비활성화와 표면 변경에서 정지한다. 멈춘 터치는 행을 누르지 않는다. 시스템 여백을 제외한 보이는 사각형에서만 버튼의 접근성 동작 지점을 고른다.
