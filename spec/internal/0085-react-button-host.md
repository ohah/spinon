# 내부 인터페이스 0085 · React 버튼의 문서 커밋

**0.1.0-draft** · R03, S05.2 실험 · [비교 계획](../../plan/s05-react-button-host.md) · [실행 원본](evidence/s05-react-button-2026-12-27/README.md)

[예제 번들](../../spikes/js-compat/renderer.jsx)은 React 19.2.8의 [공통 카운터](../../spikes/js-compat/counter.jsx)를 사용한다. 웹의 기준은 같은 소스의 React DOM이다. 모바일은 [내부 어댑터](../../spikes/js-compat/button-host.mjs)로 만든 단일 버튼의 문서 동작을 검증한다. 공개 패키지·타입·이벤트 API는 미정이다.

```jsx
const root = createButtonRoot();
root.render(<Counter />);
root.unmount(); // 제거도 스케줄러를 통해 요청한다.
```

## 소유권과 변경

- 초기 입력은 비어 있는 RuntimeSession 문서다. 신뢰한 초기화 코드가 먼저 `spinon.__internal.claimRenderer()`를 호출한다. 세션당 한 번만 성공한다. 반환한 함수는 어댑터의 닫힌 범위에 보관한다. 두 번째 요청과 세션 작업 큐가 없는 단발 경로는 거부한다. 이 경로는 같은 JS 환경 안의 신뢰 경계가 아니며 적대적인 코드나 초기화 순서 가로채기를 격리하지 않는다.
- [내부 C++ 헤더](../../native/v8/include/spinon_v8.h)의 문서 변경 콜백은 `user_data` 다음에 묶음 전체의 `int32_t writer`를 받는다. 이전 정적 라이브러리와 섞지 않고 두 쪽을 함께 빌드한다. 값 0은 DOM 작성 문맥(OwnerId 1), 1은 렌더러(OwnerId 2)이고 나머지는 -2로 거부한다. JS가 작업 객체로 writer를 지정할 수 없다. [Rust 브리지](../../crates/spinon-runtime/src/host/document/callback.rs)가 소유자를 선택하고 [코어](0003-shared-host-contract.md)가 변경마다 검사한다.
- 입력은 단일 button, 숫자·문자열 자식과 선택적인 함수 onClick으로 제한한다. commit 전에는 React가 준비한 상태를 입력에 공개하지 않는다. 최초 생성은 요소·텍스트 생성, 자식과 루트 연결을 한 번에 처리한다. 같은 인스턴스의 글만 바뀌면 기존 텍스트 노드에 쓴다. 인스턴스 교체는 기존 노드 분리와 새 노드 생성을 한 묶음으로 처리한다.
- [실제 React commit](../../spikes/js-compat/button-host.mjs)에서 호스트 변경이 성공한 뒤 현재 노드와 핸들러를 함께 교체한다. 핸들러만 바뀌면 Rust에 변경을 보내지 않는다. unmount는 해당 노드를 분리하고 처리기를 지운다. 새 인스턴스는 이전 식별자를 재사용하지 않는다. 사용 중인 DOM 래퍼는 분리 뒤에도 읽을 수 있다.
- 커밋 실패 시 마지막 Rust 문서를 유지하고 입력을 차단한다. 해당 루트는 새 세션으로 복구한다. 조사용 `inspect()`는 현재 대상, 성공한 커밋 횟수, 마지막 두 revision 문자열, 실패 여부와 직전 입력 결과를 복사해 반환한다. 한 세션에 다른 이벤트 등록을 동시에 하지 않는다.

## 입력의 범위

[노드 입력 검사](../../spikes/js-compat/renderer-checks.inc)는 Rust 세션에 **이미 선택한 외부 노드 ID**를 직접 전달한다. 대상이 교체·분리됐으면 `target_detached`, 처리기가 없으면 `handler_missing`, 커밋이 실패했으면 `commit_failed`로 기록하고 호출하지 않는다. 일치하면 현재 등록된 함수를 인수 없이 한 번 호출한다. 예외는 `callback_exception` 및 JS 오류 -4로 전달하며 재시도하지 않는다.

[0023](0023-s05-event-delivery.md)의 표시 확인 frame, 런타임·문서·표면 세대와 노드 매핑, 비차단 UI 접수·포화, 큐에 있는 동안의 핸들러 교체, UI 입력 순번·좌표, DOM 이벤트 전달과 앱 화면 표시는 이 경로에서 검증하지 않았다. 일반 NodeId를 그대로 넘겨 플랫폼 클릭 처리에 사용하면 안 된다.
