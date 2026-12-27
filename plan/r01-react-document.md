# R01 · S05 · 첫 HTML 대상의 React 문서

2026-12-28에 확정한 첫 공식 릴리스의 HTML 대상은 div, button, span, input, img, p, a, ul, li 및 텍스트 노드다. 구현 단계에서 검증할 기준은 [0003](../spec/0003-web-surface.md)과 [0085](../spec/internal/0085-react-button-host.md)의 Rust 문서 변경 묶음이다. 공식 릴리스에서 지원할 세부 속성·기본 동작은 별도로 검증한다.

- 같은 JSX에 아홉 태그를 모두 넣고 혼합 텍스트, className, id, href, alt, src, value, disabled와 한국어를 읽는다. Chrome React DOM과 Android·iOS의 V8·Rust 세션에서 순서, 문자열, 속성의 존재와 삭제를 비교한다. HTML 파서 대신 React가 DOM을 만들게 한다.
- 동일 키를 가진 항목의 이동, 삭제와 새 항목 삽입, 텍스트 수정, 속성 변경, 구독된 함수 교체와 해제, 마운트 해제를 비교한다. 유지한 요소의 동일성, 화면과 무관한 함수만 바뀔 때 문서 revision 유지, 실패한 묶음의 이전 문서 보존과 오래된 대상 거부를 검사한다.
- 다른 태그와 모르는 속성, 두 루트, void 요소의 자식, 등록되지 않은 이벤트를 일반 상자로 대체하지 않는다. 이 변경은 React에서 HostDocument로의 연결이다. GPU 표시, 입력기, 링크 탐색, 이미지 디코딩, 접근성이나 실기기 지원을 판정하지 않는다. 현행 CLI의 숫자 버튼 화면은 분리한다.
