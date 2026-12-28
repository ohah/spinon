# J12 · 문서 노드의 이벤트 전파와 리스너 수명

2026-12-28 · 0.1.0-draft · [DOM 이벤트 전송](https://dom.spec.whatwg.org/#concept-event-dispatch) · [기존 수명 계약](../spec/internal/0021-s03-dom-node-lifecycle.md)

- 표준 모드 Chrome 159에서 같은 검사 함수를 실행해 이벤트 경로, 단계, 리스너 순서, 반환값, 오류와 최종 상태를 고정한다. Node 24.20.0, React 19.2.8 프로덕션, Vite 8.3.1·Rspack 2.2.7, 웹·Android 17 API 37 ARM64 AVD·iPhone 17 Pro iOS 26.2 Simulator에서 실제 버튼으로 두 번씩 호출해 모든 행이 같아야 한다. 사용자 정의 이름의 Event를 보낸다. OS 클릭을 합성 이벤트로 대신 판정하지 않는다.
- 문서에 연결한 요소의 globalThis·document·앱·대상 경로와 분리한 Text·Element 경로를 비교한다. 캡처·대상·버블 순서, 전송 중 노드 이동과 리스너 추가·제거, 재전송 오류와 전송 뒤 정리, 취소·passive·stopPropagation·stopImmediatePropagation·객체 리스너·중복·once·AbortSignal을 확인한다. 단독 EventTarget과 AbortSignal·전역 예외의 기존 회귀 묶음도 유지한다.
- 대상 JS 객체의 리스너는 약한 키로 관리한다. 문서에 연결된 대상만 문서에서 보관한다. 분리 트리의 형제 하나만 남기고 메모리 압력을 가해도 리스너를 찾을 수 있어야 하며 트리 전체를 놓으면 대상을 잡은 자체 순환도 사라져야 한다. 등록·해제와 성공한 문서·렌더러 변경 뒤 관계를 갱신한다. 거부된 커밋으로 수명이 바뀌면 실패다. V8 실제 세션에서 등록, 이동, 반복 압박과 해제를 평가 구간을 나눠 검증한다.
- 이번 범위는 JS에서 보낸 Event와 노드 수명이다. 실제 포인터·키보드·접근성 활성화의 연결, 기본 동작, 예외 보고 전체, Shadow DOM, 관찰자, 실기기 및 장기 메모리 측정은 별도다.
