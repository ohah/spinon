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
- heights는 각 행이 차지하는 CSS 픽셀 높이의 배열이다. 양의 정수이며 합은 최대 16,777,215다. 배열을 직접 수정하지 말고 새 배열을 넘긴다. 목록이 변할 때 누적 위치를 다시 계산한다. 기본값에서는 지정한 높이를 사용한다. 자동 측정은 아래 선택 사항이다. 스크롤 기준점 고정은 제공하지 않는다.
- renderRow(index)는 0부터 시작하는 인덱스를 받는다. itemKey(index)는 기본으로 인덱스를 사용한다. 삽입·재정렬이 있으면 데이터의 안정적인 키를 준다. 같은 키로 계속 화면에 남은 행은 인스턴스를 유지한다. 범위를 벗어난 행은 해제하며 나중에 돌아올 때 필요한 상태는 앱에서 키별로 보관한다.
- 화면 상단보다 아래에서 끝나고 하단보다 위에서 시작하는 행을 이진 탐색으로 찾는다. 앞뒤에 여유 행 overscan(기본 2)을 추가한다. 화면 밖 나머지 높이는 두 div로 보존한다. 빈 배열은 행을 생성하지 않는다. 높이·여유 개수 오류는 RangeError, 배열이 아니거나 현재 창의 문자열 키가 중복되면 TypeError다.
- [문서 어댑터](0102-react-document.md)의 한 커밋은 기존대로 최대 256개 연산을 허용한다. 한 번에 생성하는 행이 너무 많거나 복잡해 이 제한을 넘으면 커밋이 거부된다. 예제는 72·96픽셀의 행 10,000개 중 한 행을 누르면 높이를 48 늘린다. 중첩 스크롤·다단 목록·모든 뷰포트 크기의 임의 자식 비용을 보장하지 않는다.

## 화면에서 높이 재기

[자동 측정 예제](../../packages/cli/examples/measured/App.jsx) · [세 플랫폼 대조](evidence/u07-measured-2026-12-28/README.md)

```jsx
const estimates = Array(10_000).fill(80);
function App() {
  return <VirtualList measure heights={estimates}
    renderRow={i => <div className="row"><button>{'곡 ' + (i+1)}</button></div>} />;
}
```

- 0.1.0-draft에서 선택 속성 measure를 추가했다. 기본값은 false이며 불리언 이외의 값은 TypeError다. true이면 heights를 추정치로 사용하고 바깥 div에 고정 높이를 쓰지 않는다. 행의 가로 너비가 같고, 테두리 상자 높이가 양의 정수인 단일 블록에 한한다. 여백 상쇄, 변환, 세로쓰기, 여러 조각, display:none은 범위 밖이다. spinon-list-로 시작하는 목록 ID는 어댑터가 관리한다.
- 레이아웃 효과에서 앞뒤 공백을 제외한 행의 border-box를 [관찰](0145-layout-observers.md)한다. 너비가 달라지면 이전 측정치를 폐기한다. 한 묶음에서 잡은 모든 행의 높이를 적용하고 누적 위치를 계산한다. 되돌아왔을 때는 마지막으로 측정한 높이를 쓰며 아직 못 본 행은 추정치다. 행이 사라지거나 키·위치가 바뀌면 관찰을 해제하고 현재 행만 다시 등록한다. 해제된 콜백은 무시한다.
- 측정 결과는 추정치 배열의 인덱스별로 보관한다. 삽입·삭제·정렬이나 화면 밖 콘텐츠의 높이가 바뀌면 새 배열을 넘겨 측정값을 비운다. 화면에 남은 데이터의 키는 유지한다. 같은 범위의 행만 펼치거나 닫을 때는 배열을 그대로 두어야 기존 측정값이 유지된다.
- 부정확한 너비·높이와 합계 초과는 RangeError다. 콜백이나 다음 렌더에서 발견될 수 있다. 대상을 찾지 못하면 Error다. 관찰자 등록이 도중에 실패하면 먼저 등록한 항목도 해제하고 원래 오류를 전달한다. 웹은 브라우저 ResizeObserver로, 모바일은 제출 뒤 V8 관찰자로 동작한다. 처음에는 추정치로 그리므로 같은 프레임에서 측정이 끝난다고 가정하지 않는다.

## 호스트

- 웹은 React DOM을 쓰며 scroll·resize에서 위치와 창 높이를 읽고 해제 시 두 구독을 없앤다. 모바일은 [앱 호스트](../../packages/cli/native/app.h)가 레이아웃과 입력 뒤 draw 전에 `spinon_runtime_gpu_host_sync_viewport(host, timeout_ms, output, capacity)`를 호출한다. [0109](0109-document-controls.md)의 렌더 큐와 호출 중 유효한 버퍼 수명 규칙을 따른다. 제한 시간은 CSS 계산 대기에 적용한다. 성공은 0이다. null 포인터, 0인 제한 시간·용량, 현재 장면 불일치, JS·레이아웃 실패는 0 이외 오류다.
- [동기화](../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)는 현재 장면에서 물리 스크롤을 배율로 나눈 위치와 CSS 뷰포트 높이를 읽는다. div의 onViewportChange가 등록되면 내부 표식 data-spinon-viewport를 둔다. [V8](../../native/v8/src/spinon_v8.cc)은 예약 번호 0과 숫자 두 개를 전달한다. 위치는 0 이상, 높이는 0 초과의 유한한 수다. 분리된 콜백은 호출하지 않는다. 렌더 큐가 갱신 알림을 처리하기 전에 V8이 문서를 바꿨으면 유효한 장면에 한해 배치를 한 번 새로 준비한다. 이동량은 재적용하지 않는다. 새 문서의 범위에서 위치를 자르고 콜백을 한 번 호출한다. 콜백이 문서를 갱신하면 남은 배치 대기 시간 안에 새 장면을 발행한다. 장면이 없거나 이미 무효화됐거나 다시 바뀌어 일치하지 않으면 -12를 반환한다. 배치 대기 초과는 -10이다.
- Android의 VelocityTracker와 iOS의 UIPanGestureRecognizer에서 손을 뗄 때의 세로 속도를 얻는다. [공통 계산](../../packages/cli/native/momentum.h)은 속도에 초당 지수 감쇠 계수 5를 적용하고 누적 이동량의 반올림 차이를 보낸다. 앞선 제출이 끝나면 다음 프레임을 예약한다. 경계, 긴 중단(250ms 초과), 새 터치, 비활성화와 표면 변경에서 정지한다. 멈춘 터치는 행을 누르지 않는다. 시스템 여백을 제외한 보이는 사각형에서만 버튼의 접근성 동작 지점을 고른다.
