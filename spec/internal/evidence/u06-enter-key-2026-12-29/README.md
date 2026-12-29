# U06 · Enter 키 힌트의 변경과 제거

2026-12-29 · 0.1.0-draft · [계획과 범위](../../../../plan/u06-enter-key.md) · [편집기 계약](../../0109-document-controls.md#enter-키-표시) · [예제](../../../../packages/cli/scripts/keyboard/Enter.jsx)

## 변경 전

[Chrome의 13개 관찰값](chrome.json)은 inputMode가 search인 한 줄 입력에 값을 A73으로 지정하고 포커스를 둔 채 수집했다. 각 행은 enterkeyhint 원문, enterKeyHint, inputMode, 값, 포커스 여부다. 대소문자를 섞어도 알려진 값은 소문자로 읽고, 앞 공백이나 ASCII 밖의 문자를 포함한 미지원 값은 빈 문자열로 읽었다.

기존 모바일 입력에 새 시험을 적용하면 React는 input.enterKeyHint, Vue와 Svelte는 input.enterkeyhint를 지원하지 않는다고 거부했다. 변경 후 세 어댑터에서 이전 키보드 종류와 새 표시만 변경·제거하는 6개 검사가 모두 통과했다. React에서는 지원하지 않는 타입, 키워드, 중복과 다른 요소까지 대조했다.

## 실제 설정과 입력값

macOS ARM64, Node 24.20.0, Bun 1.4.2와 Rust 1.100.0에서 React 19.2.8 앱을 Vite 8.3.1, Rspack 2.2.7로 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 각 10단계를 확인했다. 합계 앱 6개, 60단계다. 별도 진단 앱의 편집기 속성 10단계를 추가로 대조했다.

0단계의 입력은 비어 있다. 첫 전환은 73을 입력할 때 일어난다. 다음 버튼을 누르면 2단계에서 값이 A73이 되고 이후 끝까지 유지된다. 첫 전환 뒤에는 버튼 탭으로 편집이 끝날 수 있어 입력란을 다시 선택한 시점에 확인했다. 웹에서는 같은 요소를 유지했고, 브라우저 포커스와 Android의 입력 포커스도 확인했다.

| 단계 | 입력 모드 | Enter 키 요청 | Android 동작 번호 | iOS 키보드 종류 | iOS Return 종류 |
| --- | --- | --- | ---: | ---: | ---: |
| 0 | search | 생략 | 3 | 10 | 0 |
| 1 | search | DONE | 6 | 10 | 9 |
| 2 | search | go | 2 | 10 | 1 |
| 3 | search | next | 5 | 10 | 4 |
| 4 | search | previous | 7 | 10 | 0 |
| 5 | search | enter | 1 | 10 | 0 |
| 6 | search | send | 4 | 10 | 7 |
| 7 | search | 제거 | 3 | 10 | 0 |
| 8 | email | search | 3 | 7 | 6 |
| 9 | 제거 | 제거 | 6 | 0 | 0 |

- [웹 원문과 소문자 값](vite/web/1.json), [제거 뒤 검색 모드](rspack/web/7.json)를 확인했다. 모바일에서는 잘못된 키워드를 렌더러가 거부한다.
- Android는 현재 앱의 입력기 정보에서 입력 종류, 동작과 표시 여부만 읽었다. [보내기 키](vite/android/6.png)에서 [검색 동작 복원](rspack/android/7.json), [기본 동작](vite/android/9.json)까지 확인했다. 마지막 단계에서는 앱이 지정한 UNSPECIFIED를 입력기에 6으로 전달했다.
- iOS는 기본 앱의 [입력값](rspack/ios/4.json)과 [화면](rspack/ios/4.png)을 확인했다. 별도 [진단 사본의 차이](field/inspect.diff)는 실제 UITextField의 keyboardType과 returnKeyType을 접근성 이름 뒤에 기록한다. [previous](field/4.json)는 기본값 0이고 [email과 search 조합](field/8.json)은 7과 6이다. 이 사본의 접근성 이름은 제품 동작에서 제외한다. Simulator 화면에 소프트웨어 키보드는 보이지 않았다.
- 키를 눌렀을 때의 제출·이동, 입력기별 표시, 조합 도중 전환, 하드웨어 키와 실기기 동작은 이 기록으로 판정할 수 없다.

## 재현과 변조 검사

[수집기](../../../../packages/cli/scripts/keyboard/collect.mjs)의 --enter 다음에 새 출력 경로, 번들러, 플랫폼과 전용 가상 기기 정보를 넘긴다. 진단 사본은 별도 체크아웃에만 적용한다. [검사기](../../../../packages/cli/scripts/keyboard/verify.mjs)는 입력과 앱 소스, 단계별 관찰값, 사진의 파일 지문을 대조한다. 임시 사본에서 [14가지 변형](mutations.json)을 각각 거부했다. 복원 후에는 같은 명령이 다시 통과했다.

```sh
node packages/cli/scripts/keyboard/verify.mjs --enter spec/internal/evidence/u06-enter-key-2026-12-29
node packages/cli/scripts/keyboard/verify.mjs spec/internal/evidence/u06-keyboard-2026-12-29
```

## 기존 기록과 전체 판정

[터치 기록의 호스트 대조](../../../../packages/cli/scripts/burst/recorded-host.mjs)에서는 7623dbb7e 직전의 Android 호스트와 68e0ffd2f의 Android·iOS 호스트를 당시 수집 경로에만 사용한다. 별도 임시 경로로 옮긴 iOS 취소와 Android 버튼 교체 자료는 이전 지문 때문에 거부됐다. 이 두 복사본에서 각각 현재 지문으로 바꿨을 때 통과했고, 공통 헤더 지문을 바꾸면 다시 실패했다. 기록을 재현하는 검사로 현재 앱에서 그 입력을 새로 수행했다고 판단하지 않는다.

[비동기 실행 30단계](../u06-enter-async-2026-12-29/README.md)를 추가해 [13개 시나리오 재현](replay.json)에서 64개 자료 폴더의 파일 3,943개와 검사 72건을 대조했다. [엄격 결과](strict.json)는 통과 28, 실패 3, 부분 2, 차단 5, 해당 없음 1이다. 기본 글꼴과 웹 버튼 교체 도중의 클릭 차이는 그대로 남아 있다.
