# U06 · 한 줄 입력에서 요청하는 Enter 키 표시

2026-12-29 · 0.1.0-draft · [편집기](../spec/internal/0109-document-controls.md)

## 구현 전 비교

[HTML enterkeyhint](https://html.spec.whatwg.org/multipage/interaction.html#attr-enterkeyhint)와 HeadlessChrome 159에서 포커스를 둔 한 줄 입력을 기준으로 삼는다. 입력 모드는 search, 값은 A73으로 둔다. 일곱 키워드와 대소문자 혼합, 제거, 빈 문자열, 앞 공백, ASCII 밖의 문자를 대조한다. 속성 원문, 정규화 값, inputMode, 값과 포커스를 비교한다. 기존 모바일 렌더러에서 처음 거부한 속성도 확인한다.

- 지원할 힌트는 enter, done, go, next, previous, search, send다. 모바일은 input만 허용한다. React의 enterKeyHint와 HTML 표기 enterkeyhint, Vue와 Svelte의 소문자 표기를 확인한다. 두 표기를 중복 지정하거나 빈 문자열, 공백, 미지원 키워드, 비문자열을 주면 제출 전에 실패해야 한다. 제거하면 원래 입력 모드의 기본값으로 돌아간다.
- 명시한 힌트가 inputMode의 종류를 바꾸지 않아야 한다. Android의 [EditorInfo](https://developer.android.com/reference/android/view/inputmethod/EditorInfo)에서는 inputMode의 search보다 우선하고, iOS의 [UIReturnKeyType](https://developer.apple.com/documentation/uikit/uireturnkeytype)에서는 previous 대응값이 없어 기본 Return을 쓴다. 새 제출·탐색 동작이나 키 리스너는 추가하지 않는다.
- 같은 입력에 73을 입력하는 동안 첫 변경을 하고, 이후 A73으로 바꿔도 값이 유지되어야 한다. 조합 도중 입력기를 재시작하거나 편집 내용을 덮지 않는다. 조합이 끝난 뒤의 갱신에서 적용한다. 동시 변경은 한 번의 입력기 갱신으로 반영한다.
- 두 번들러의 웹, Android AVD와 iOS Simulator에서 값·편집·표시를 비교한다. Android는 현재 앱의 입력기 속성과 포커스를 읽고 iOS는 진단 사본에서 실제 UITextField 속성을 확인한다. 키보드 앱마다 다른 그림과 문구, 하드웨어 키, 실제 IME의 조합·보조 기술과 실기기에서의 동작은 별도다.

## 과거 기록을 검사하는 기준

맨 처음 전체 재현을 돌리자 SC-INPUT과 SC-A11Y에서는 저장된 호스트 원문 지문, SC-ASYNC에서는 당시 개발 번들과 새 번들의 차이를 감지했다. 각 검사의 원래 기준은 유지하고 새 실행과 구분한다.

1. 기록을 수집할 때의 호스트 두 파일과 68e0ffd2f의 지문을 먼저 대조한다. 접근성 갱신 전의 Android 지문은 이전과 같은 폴더에만 사용한다. 플랫폼, 폴더와 파일 이름이 정확하게 일치하는 기록에만 해당 시점의 지문을 사용한다. 새 위치와 복사본에는 현재 소스를 사용하고 다른 파일과 화면 지문, 상태 대조와 변조 검사는 유지한다.
2. 개발 번들은 새로 만든 여섯 앱에서 제출과 콜백, 이전 리비전 거부, CSS 변경 순서와 재생성 결과를 확인한다. 과거 번들은 보관한 내용과 기존 지문으로 대조한다. 새 수집 없이 이전 자료를 현재 실행 결과로 판정하지 않는다.
