# 0102 · React 문서 어댑터

**계약 버전** `0.1.0-draft` · 내부 검증용 · R01·S05

[구현](../../packages/react/src/document.mjs)은 [Vue](../api/vue.md)와 같은 [명령 생성기](../../packages/renderer/src/document.mjs)를 사용한다. React는 V8 세션의 renderer 소유권을 한 번 획득한다. [기존 버튼 경로](0085-react-button-host.md)와 세션을 공유하지 않는다. 모바일에서 아래와 같이 사용한다.

```jsx
const root = createDocumentRoot();
root.render(<div>검색<button onClick={submit}>찾기</button></div>);
root.unmount();
```

- 한 줄 입력의 [길이 제한](0109-document-controls.md#사용자가-입력하는-길이)은 maxLength 또는 maxlength로 지정한다. 사용자 편집을 UTF-16 기준으로 제한한다. 앱의 value는 유지한다.
- 한 줄 입력의 [읽기 전용](0109-document-controls.md#읽기-전용-입력)은 readOnly로 지정한다. 활성 상태로 선택할 수 있고 사용자 편집은 앱으로 전달하지 않는다.
- 한 줄 입력의 [키보드 힌트](0109-document-controls.md#키보드-힌트)는 inputMode 또는 inputmode로 지정한다. 문서 속성 이름은 inputmode이며 문자열 대소문자는 유지한다.
- 세 문서 어댑터가 공유하는 [사용자 데이터 속성](0158-dom-dataset.md)은 문자열을 전달한다. 값이 null이나 undefined로 바뀌면 속성을 제거한다.
- 빈 문서 또는 한 루트 요소와 그 아래 텍스트·혼합 자식을 허용한다. div, button, span, input, img, p, a, ul, li의 id·className·aria-label·[aria-labelledby](0109-document-controls.md#다른-요소를-가리키는-이름)와 input의 type·value·placeholder, img의 src·alt, a의 href와 [rel](0109-document-controls.md#링크의-관계와-본문)은 문자열이다. img의 [width와 height](0142-layout-read.md#이미지의-자연-크기와-표시-크기)는 문자열 또는 유한 숫자를 받는다. 숫자는 문자열로 바꾸어 속성에 넣으며 두 형식의 문자열이 같으면 다시 쓰지 않는다. null과 생략은 해당 속성을 제거한다. input·button의 disabled는 불리언이다. div와 p의 [dir](../api/cli.md#문단의-방향)은 ltr과 rtl을 받는다. button에 `data-spinon-back="true"`를 지정하면 [Android 시스템 뒤로 가기와 iOS 가장자리 입력](../api/router.md#android-시스템-뒤로-가기)의 대상이 될 수 있다. null과 undefined는 속성을 제거한다. img와 input은 자식을 받지 않는다.
- React가 커밋할 때 새 노드를 만들고 기존 노드의 속성·문자열·순서를 바꾸는 명령을 Rust에 한 묶음으로 보낸다. 같은 키와 타입으로 유지된 인스턴스는 ID를 유지한다. 성공해야 처리기를 게시한다. 함수만 바꾸면 문서 revision은 유지한다.
- button·a의 onClick은 [승인된 화면 입력의 Event](0144-button-click.md#내부-링크와-처리기-인자)를 받고 input의 onChange는 [편집 중인 요소와 값이 있는 InputEvent](0109-document-controls.md#편집-이벤트-전달)를 받는다. 비활성 버튼과 분리된 대상은 무시한다. 숫자 ID만 전달한 호출에는 인자가 없다. 플랫폼 기본 동작과 포커스는 이 경로에서 제어하지 않는다.
- [목록](0112-document-list.md)에서 div의 style.height는 0~16,777,215 범위의 정수 CSS 픽셀을 받는다. [사용자 속성](../api/cli.md#앱-상태와-css-변수)과 함께 지정할 수 있다. 모바일 div의 onViewportChange(top, height)는 내부 렌더러 콜백이며 inspect의 탭·편집 대상에는 포함되지 않는다.
- 다른 이름·값 타입, 자식 제약 위반과 잘못된 문서 루트는 TypeError다. 문서 검증이나 Rust 커밋이 실패하면 루트를 폐쇄하고 이후 입력을 막는다. 새 세션이 필요하다. inspect()로 성공한 변경 묶음 수, 문서·렌더 트리 revision 문자열 쌍, 처리기 대상 ID와 실패 여부를 읽는다.
- 웹은 React DOM을 사용한다. [비교 기록](evidence/r01-react-document-2026-12-28/README.md)은 Android·iOS의 논리 문서 경계를 다룬다. CLI의 [문서 빌드와 GPU 화면](0108-react-gpu.md), 공개 React API와 [제품 적합성](../0003-web-surface.md)은 별도로 검증한다.
