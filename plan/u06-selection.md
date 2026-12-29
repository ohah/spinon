# U06 · 제어 입력의 값과 선택

2026-12-29 · 0.1.0-draft · [문서 편집기](../spec/internal/0109-document-controls.md) · [고정 입력](../packages/cli/scripts/selection/App.jsx)

## 사전 조건

6201d7340에서 Android 편집기는 앱의 응답이 다르면 이전 선택 끝을 새 길이 안으로 잘라서 쓴다. iOS는 UITextField에 새 값을 넘기고 선택은 UIKit에 맡긴다. [HTML의 value 대입](https://html.spec.whatwg.org/multipage/input.html#dom-input-value)에 따르면 값이 실제로 바뀌면 선택을 해제하고 끝으로 이동한다. 입력 직후 이미 편집기에 있는 값과 응답이 같으면 기존 선택이 유지되어야 한다. 비교 대상은 한 줄 제어 입력이다. 바꾸기 전 같은 앱으로 관찰한다.

- Chrome 159의 React DOM에서 실제 입력란에 범위를 설정하고 텍스트를 넣는다. 두 번들러의 웹 빌드에서 앱이 받은 문자열과 편집 횟수, 입력값과 UTF-16 선택의 양끝을 수집한다.
- 1~3을 선택한 abcd에 다른 상태 갱신만 있으면 범위를 유지한다. x로 교체하면 앱은 axd를 받아 aXXd를 돌려준다. 다음 q는 aXXdq로 이어져야 한다. 영문자 하나의 대소문자 변경과 그대로 반환, 짧은 값, 빈 값과 이모지 교체도 구별한다. a💙c에서 커서는 4이고 이모지 가운데인 2는 실패다.
- Android 17 AVD의 [EditText 선택](https://developer.android.com/reference/android/widget/EditText#setSelection(int))과 iOS 26.2 Simulator의 [UITextInput 선택](https://developer.apple.com/documentation/uikit/uitextinput/selectedtextrange)을 시험 사본에서 읽는다. 이모지를 한으로 조합하는 동안 a한c와 표시 범위 1~2를 보존한다. 앱은 a한글c를 돌려준다. 조합만 끝내면 앱 값과 커서 4가 반영되고 입력 횟수는 늘지 않아야 한다. 이후 끝을 넣으면 a한글c끝이어야 한다. 웹에서는 한을 직접 넣은 뒤의 확정 값을 비교한다.
- 실제 OS 편집기와 앱 상태를 함께 관찰한다. Android의 별도 입력 연결과 포커스를 받은 iOS 편집기, 화면 키보드 조작, 실기기 입력은 구분한다. [기존 조합 시험](u06-composition-end.md)의 취소·경합·편집기 교체도 다시 검사하고 일반 빌드에 검증 코드가 없는지 확인한다. 변경 전 기록은 그대로 보존하고 X16에서 이전 결과와 현재 결과를 구별한다.
