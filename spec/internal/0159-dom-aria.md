# 0159 · 접근성 문자열 속성

2026-12-29 · 0.1.0-draft · J10, U08 일부 · [계획](../../plan/j10-aria-reflection.md) · [앱과 Chrome 대조](evidence/j10-aria-reflection-2026-12-29/README.md)

## 속성과 프로퍼티

웹에서는 브라우저가 제공하는 Element를 사용한다. 모바일 [문서의 Element](../../native/v8/src/spinon_dom_aria.inc)는 아래 표의 44개 문자열 프로퍼티를 제공한다. role은 같은 이름, aria로 시작하는 프로퍼티는 접두어 뒤의 철자를 소문자로 바꿔 aria-에 붙인 속성을 사용한다. 예를 들어 ariaValueNow는 aria-valuenow로 연결된다.

| 구분 | 이름 |
| --- | --- |
| 역할과 설명 | role, ariaLabel, ariaDescription, ariaRoleDescription, ariaBrailleLabel, ariaBrailleRoleDescription, ariaKeyShortcuts, ariaPlaceholder |
| 상태 | ariaBusy, ariaChecked, ariaCurrent, ariaDisabled, ariaExpanded, ariaHidden, ariaInvalid, ariaModal, ariaPressed, ariaReadOnly, ariaRequired, ariaSelected |
| 입력과 표시 | ariaAutoComplete, ariaHasPopup, ariaMultiLine, ariaMultiSelectable, ariaOrientation, ariaSort |
| 알림 | ariaAtomic, ariaLive, ariaRelevant |
| 위치와 크기 | ariaColCount, ariaColIndex, ariaColIndexText, ariaColSpan, ariaLevel, ariaPosInSet, ariaRowCount, ariaRowIndex, ariaRowIndexText, ariaRowSpan, ariaSetSize |
| 값 | ariaValueMax, ariaValueMin, ariaValueNow, ariaValueText |

```js
const button = document.createElement('button')
button.ariaLabel = '메모 저장'
button.ariaPressed = false
console.log(button.getAttribute('aria-pressed')) // "false"
button.setAttribute('aria-label', '메모 갱신')
console.log(button.ariaLabel) // "메모 갱신"
button.ariaLabel = null
console.log(button.hasAttribute('aria-label')) // false
```

- 읽을 때 속성이 없으면 null, 있으면 빈 문자열과 공백을 포함해 현재 값을 그대로 돌려준다. 문자열의 의미에 맞는 역할과 상태인지 판정하지 않는다.
- null 또는 undefined를 대입하면 해당 속성을 제거한다. 나머지는 DOMString으로 변환한다. Symbol은 TypeError이고 사용자 변환의 예외는 그대로 전달한다. 변환 도중 이미 제출한 변경은 보존한다.
- Element 이외의 수신자에는 TypeError를 던진다. 잘못된 수신자는 값의 문자열 변환 전에 거부한다. 다른 DOM 속성과 마찬가지로 작성 권한과 변경 묶음 제한을 적용하며 프레임워크가 소유한 요소에는 렌더러를 통해 변경을 요청한다.
- 요소를 참조하는 접근자와 ariaNotify는 포함하지 않는다. [공통 렌더러](0102-react-document.md)가 받는 속성, OS에 전달하는 이름과 상태, 화면 읽기와 접근성 동작은 별도 범위다. 이 표만으로 모바일 역할 지원이나 발화를 보장하지 않는다.
