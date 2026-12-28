# J11 · 문서의 자식 컬렉션과 검색

2026-12-28 · 0.1.0-draft · [DOM](../spec/0007-dom-compatibility.md) · [기본 노드](../spec/internal/0020-s03-dom-facade.md)

- 기준은 [WHATWG DOM의 컬렉션](https://dom.spec.whatwg.org/#old-style-collections), [부모](https://dom.spec.whatwg.org/#interface-parentnode), [ID 검색](https://dom.spec.whatwg.org/#dom-nonelementparentnode-getelementbyid)과 [Web IDL의 인덱스·이름 속성](https://webidl.spec.whatwg.org/#legacy-platform-object-abstract-ops)이다. Chrome 159에서 먼저 입력별 결과를 보존한다. Node 24.20.0·Vite 8.3.1과 Rspack 2.2.7의 React 19.2.8 프로덕션 앱을 같은 브라우저, Android 17 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 실행한다.
- DOM이 만든 분리된 요소에서 Text·Element가 섞인 자식을 재정렬·제거·재삽입한다. 기존 childNodes와 children의 객체 정체성, 인덱스·item·반복, 길이, 경계, 직접 자식의 ID와 name 검색, 이름 중복·내장 속성과의 충돌, 마지막 자식·이전 형제·요소 관계, 오류 후 보존을 비교한다. 빈 노드와 인수 변환, 유효하지 않은 수신자, 반복 중 목록 변경을 포함한다.
- 렌더러가 만든 앱 루트의 ID와 직접 자식을 읽는다. 분리된 요소는 문서의 ID 검색에서 제외한다. 목록만 보관한 채 다음 타이머에서 다시 읽어도 살아 있는 소유자를 찾아야 한다. 기존 약한 wrapper 등록, 노드 소유권과 커밋 형식을 유지한다. 요소만 읽을 때 매번 하위 트리 전체를 복사하지 않는다.
- 사전 Chrome 결과의 순서·값·오류 이름을 모두 일치시켜야 한다. 숫자 인덱스와 관찰 가능한 변경을 지원하고 전체 플랫폼 객체의 속성 기술자, 별도 문서, 파싱, 선택자 엔진, 동기 레이아웃은 범위 밖이다. 결과 비교, 웹 및 두 모바일의 사용자 입력과 화면, 번들 해시를 각각 보관한다. JS 모의 호스트 검사는 실제 V8 동작과 구분한다.

## Chrome 기준의 두 차이

구현 전 Chrome 159에서 먼저 name이 있고 뒤에 같은 id가 있으면 id가 있는 요소가 반환됐다. 문서 순서상 첫 id 또는 name을 제시하는 표준과의 차이를 기록하고 이 비공개 모드에서는 Chrome의 id 우선을 비교한다. 숫자 인덱스의 Reflect.set과 기본 값 지정 Reflect.defineProperty는 true가 반환돼도 자식이 바뀌지 않았으며 현재 인덱스 삭제는 false였다. 한도 밖 unsigned long은 C++의 부호 있는 인덱스로 넘기지 않고 없는 항목으로 처리한다.
