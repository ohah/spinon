# J10 · 이름공간을 구별하는 속성 조회와 제거

2026-12-29 · 0.1.0-draft · [DOM의 속성 조회](https://dom.spec.whatwg.org/#dom-element-getattributens) · [비교 입력](../packages/cli/scripts/dom/attrspace.js)

## 기준과 범위

Chrome 159의 HTML 문서에서 div에 일반 setAttribute로 TITLE, a:b, x를 쓰면 속성 이름은 title, a:b, x다. 이름공간에 null, 빈 문자열 또는 undefined를 전달하고 로컬 이름 title로 찾으면 제목을 얻는다. TITLE, HTML 요소의 이름공간, 별표로는 일치하지 않는다. a:b를 접두사와 로컬 이름으로 나누지 않는다. x의 값이 빈 문자열이어도 존재한다.

- 모바일은 현재 문서의 이름공간 없는 일반 속성만 다룬다. 다른 이름공간, 외부 속성 생성과 setAttributeNS는 범위에서 제외한다. 이름공간이 다른 조회나 제거가 같은 로컬 이름의 일반 속성에 닿으면 실패다.
- 기존 조회와 제거의 ASCII 소문자 변환을 그대로 쓰면 대문자가 잘못 일치한다. 이름을 바꾸지 않고 확인한다. 일치하지 않는 이름은 삭제를 요청하지 않는다. 없는 이름, 쌍이 맞지 않는 UTF-16, 긴 이름, 빈 값, 콜론, 문자열 null과 undefined를 검사한다.
- 수신자와 인수 개수를 먼저 확인하고 인자 변환에서 일어나는 삽입, 예외, 변환 순서를 대조한다. 객체 소유권 오류를 무시하거나 제거 전 값이 캐시에 남아서는 안 된다.
- 독립 Chrome과 Vite·Rspack 앱의 두 번의 탭 결과를 대조한다. Android AVD·iOS Simulator·웹에서 조회, 제거, 복제와 다른 속성 API의 동기화, 다음 작업의 순서까지 확인한다. 호출 수와 거절은 별도 호스트 모형으로 확인한다. 결과 누락과 변조를 주입한다.
