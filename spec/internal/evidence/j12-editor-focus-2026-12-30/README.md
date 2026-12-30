# J12·U06 · 한 줄 입력 사이의 포커스 이동

2026-12-30 KST · 0.1.0-draft · [사전 비교](../../../../plan/j12-editor-focus.md) · [내부 계약](../../0109-document-controls.md#입력-사이의-포커스-이동) · [앱 예제](../../../api/html-observations.md#한-줄-입력의-포커스) · [적합성 검사](../x16-editor-focus-2026-12-30/README.md)

## 실제 앱

macOS ARM64의 Chrome 159 헤드리스, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 React, Vue, Svelte와 Vite, Rspack을 조합한 앱 18개를 실행했다. 추가로 React·Vite에서 이전 df178dcca의 두 모바일 앱과 전파만 연결한 중간 앱 두 개를 실행했다. [앱 소스](../../../../packages/cli/scripts/editor-focus/source.mjs)와 [수집 절차](../../../../packages/cli/scripts/editor-focus/collect.mjs)는 공통이다. 이전 모바일 앱에는 FocusEvent가 없어 React에서 새 처리기를 등록하지 않았다. DOM 리스너는 모두 같은 방식으로 등록했다.

첫 입력 A의 값은 a, 읽기 전용 B는 b다. 화면의 입력란 오른쪽을 눌렀다. 첫 입력을 다시 누를 때 iOS가 보여 준 선택, 전체 선택, 자동 완성 메뉴도 [트리](react-vite-ios/same.json)에 보존했다. 초기 수집에서는 이 세 항목을 앱 항목 수에 포함해 중단했다. 시스템 메뉴를 별도로 검사하고 처음부터 다시 수집했다.

| 단계 | 활성 입력 | 대상의 이벤트 | 이동 상대 | 앱 처리기 | 문서 캡처·버블 | 입력 A의 값 |
| --- | --- | --- | --- | --- | --- | --- |
| [시작](react-vite-web/ready.json) | 없음 | 없음 | 없음 | 없음 | 0·0 | a |
| [A 누르기](vue-vite-android/first.json) | A | FI | -- | F | 2·1 | a |
| [A 다시 누르기](svelte-rspack-ios/same.json) | A | FI | -- | F | 2·1 | a |
| [7 입력](react-rspack-web/edit.json) | A | FI | -- | F | 2·1 | a7 |
| [B 누르기](svelte-vite-android/second.json) | B | FIBOfi | --BBAA | FBf | 6·3 | a7 |
| [A로 복귀](vue-rspack-ios/back.json) | A | FIBOfiboFI | --BBAAAABB | FBfbF | 10·5 | a7 |
| [입력 밖 누르기](react-vite-android/leave.json) | 없음 | FIBOfiboFIBO | --BBAAAABB-- | FBfbFB | 12·6 | a7 |

[관찰 코드](../../../../packages/cli/scripts/editor-focus/trace.js)는 A를 대문자, B를 소문자로 기록한다. F는 focus, I는 focusin, B는 blur, O는 focusout이다. 이동 상대에서 -는 null이다. State에는 활성 입력과 문서의 캡처 수, 버블 수, 앱 편집 횟수와 오류 수를 순서대로 표시한다. 활성 입력이 없으면 -, 조회할 수 없으면 ?다. 수정 후 위 18개 앱에서 오류 수는 계속 0이었다. 문서 캡처, 대상 및 버블에서 신뢰와 전파 속성, 현재 활성 입력을 확인했다. 앱이 만든 이벤트와 잘못된 relatedTarget도 검사했다. Chrome에서는 활성 요소를 직접 읽었고 Android에서는 두 입력의 실제 포커스를 대조했다. iOS는 입력 결과와 앱 관찰로 비교했다.

## 발견한 차이

- [이전 Android](before-react-vite-android/leave.json)와 [이전 iOS](before-react-vite-ios/leave.json)는 7을 받았지만 포커스 전파가 0건이고 활성 입력을 읽지 못했다.
- [중간 Android](unpaired-react-vite-android/back.json)와 [중간 iOS](unpaired-react-vite-ios/back.json)는 이벤트 10건의 상대가 모두 null이었다. 기존 입력의 해제부터 처리해 두 입력 사이의 이동이 외부 이탈과 재진입으로 나뉘었다. 같은 UI 차례에서 새 포커스의 관찰을 먼저 전달하고 뒤늦은 해제로 새 입력을 지우지 않도록 했다.
- 중간 앱과 수정 후 React·Vite 모바일 앱에서 JS, 소스 맵, HTML은 일치했다. 보관한 [실행 파일 정보](payload.json)에서 Android의 두 공유 라이브러리는 같고 DEX는 다르다. 이전 빌드와 중간 빌드의 DEX는 같다. iOS의 실행 파일은 각각 다르다.

[패키지 검사](../../../../packages/cli/scripts/editor-input/payload.mjs)에 이 폴더와 `--editor-focus`, 모바일 앱 출력 경로 16개를 전달했다. 앱 코드와 HTML의 실제 포함 여부, 편집기와 실행 파일의 해시, 시험용 드라이버와 진단 코드가 들어가지 않았는지 대조했다. [검사기](../../../../packages/cli/scripts/editor-focus/verify.mjs)는 22개 앱의 154개 화면을 확인한다.

```sh
node packages/cli/scripts/editor-focus/verify.mjs spec/internal/evidence/j12-editor-focus-2026-12-30
```

한 UI 차례의 입력 전환을 관찰했다. 앱이 입력을 강제로 제거하거나 창이 비활성화될 때의 순서, 실제 키보드와 보조 기술의 이동, 물리 기기에서의 결과까지 일반화하지 않는다.
