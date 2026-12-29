# U06 · 입력 중인 위치와 사용자가 옮긴 커서

2026-12-30 KST · 0.1.0-draft · [사전 비교](../../../../plan/u06-selection-read.md) · [예제](../../../api/html-observations.md#한-줄-선택-읽기) · [수명과 전달 순서](../../0109-document-controls.md#선택-위치의-관측)

## 일반 앱에서 한 글자씩 입력

a68123754의 Rspack 앱은 [Android](before-android-rspack/key-left.png)와 [iOS](before-ios-rspack/key-left.png)에서 커서를 왼쪽으로 움직일 수 있었지만 앱이 읽은 선택은 Missing이었다. 이전과 이후의 Rspack 앱은 [JS, 소스 맵과 셸 파일](payload.json)이 같았다. Android 17 ARM64 AVD와 iOS 26.2 ARM64 Simulator에 설치한 일반 앱에서 입력란을 한 번 누르고 adb 또는 idb로 입력했다. 웹은 macOS ARM64 Chrome 159에서 같은 키 순서를 사용했다.

[React 입력 앱](../../../../packages/cli/scripts/selection-read/App.jsx)은 onChange 안에서 읽은 위치를 Input, setSelectionRange 호출 직후의 값을 Request, 그 뒤 타이머에서 관측한 범위를 Live로 표시한다. 편집 횟수와 본문은 State에 나타난다.

| 키 | 값 | 편집 횟수 | Input | Live |
| --- | --- | --- | --- | --- |
| 처음 | 빈 문자열 | 0 | 미입력 | 0~0 |
| 0 | a💙bc | 1 | 1~1 | 1~3 |
| 7 | a7bc | 2 | 2~2 | 2~2 |
| 왼쪽 | a7bc | 2 | 2~2 | 1~1 |
| 2 | a27bc | 3 | 2~2 | 1~2 |
| 9 | a97bc | 4 | 2~2 | 2~2 |

[웹](after-web-vite/key-left.json), [Android](after-android-vite/key-left.png), [iOS](after-ios-vite/key-left.png)의 화살표 이동 이후 값은 표와 같다. Rspack에서도 [웹](after-web-rspack/key-2.json), [Android](after-android-rspack/key-2.json), [iOS](after-ios-rspack/key-2.json)의 다음 편집이 바뀐 위치에 들어갔다. 첫 선택 요청 직후 세 플랫폼은 모두 backward였다. 그 후 [iOS](after-ios-rspack/key-0.json)에서는 방향을 none으로 읽었다. 두 위치는 그대로였다.

[Chrome 표본 24개](chrome.json)는 분리된 입력과 포커스 있는 입력에서 같은 속성 쓰기 순서를 비교했다. 분리된 입력의 value 속성을 더 짧게 바꾼 후 Chrome은 이전 끝 위치를 유지했다. 모바일의 일반 DOM 입력은 값 속성이 변경되면 위치를 초기화한다. [검증 앱](../../../../packages/cli/scripts/selection-read/Editor.jsx)의 Checked는 분리된 입력에서 세 속성의 읽기와 쓰기, 복제, 다른 수신 객체와 지원하지 않는 입력 종류의 오류 검사를 통과했다는 표시다.

## 두 편집기의 한글 조합

Android의 포커스 없는 EditText와 iOS의 포커스를 받은 UITextField를 구동한 별도 앱을 사용했다. 위치 속성에 직접 대입하고 한, 2, 끝으로 편집했다. 한을 다시 조합할 때 앱에서 두 번 새 범위를 요청했다. [Android](editor-android/mark.json)와 [iOS](editor-ios/mark.json)에서 조합 위치는 3~4였고 Live는 커서 4를 표시했다. [Android](editor-android/finish.json)와 [iOS](editor-ios/finish.json) 모두 종료 직후 첫 표본에서는 커서 4, 540ms 대기 후에는 선택 1~2가 관찰됐다. 이 간격으로 앱 지연 시간을 판정하지 않는다. 이어진 Q 입력은 aQ끝한이 됐다.

사용자가 선택을 2~3으로 바꾸면 Tick으로 다른 상태를 바꿔도 유지된다. Repeat으로 다시 역방향 선택을 지정했을 때 [Android](editor-android/repeat.json)는 기준점 1, 커서 0과 backward를, [iOS](editor-ios/repeat.json)는 처음 0, 끝 1과 none을 기록했다.

## 재현

[수집 도구](../../../../packages/cli/scripts/selection-read/run.mjs)는 before 또는 after, 플랫폼, 빌드 출력, 새 기록 폴더와 전용 기기 ID를 받는다. iOS에는 전용 소켓도 전달한다. 입력 앱의 App.jsx와 [공통 CSS](../../../../packages/cli/scripts/keyboard/App.css)를 사용한다. spinon.json은 schemaVersion 1, renderer document, entry App.jsx다. [비교 함수](../../../../packages/cli/scripts/selection-read/bounds.mjs)는 전용 브라우저에서 실행한다.

[편집기 사본 생성](../../../../packages/cli/scripts/composition/fixture.mjs)에는 range, [빌드](../../../../packages/cli/scripts/composition/build.mjs)에는 read, [수집](../../../../packages/cli/scripts/composition/collect.mjs)에는 range를 전달한다. [패키지 검사](../../../../packages/cli/scripts/input-range/payload.mjs)는 저장 경로와 --selection-read 다음에 Android와 iOS 각각 변경 전 Rspack, 변경 후 Vite와 Rspack, 편집기 앱의 출력 경로를 받는다. 앱에 들어간 JS와 HTML을 대조하고 편집기 구동 코드가 일반 앱에 없는지 확인했다.

```sh
node packages/cli/scripts/selection-read/verify.mjs spec/internal/evidence/u06-selection-read-2026-12-30
```

이 검사는 화면 68개를 기록과 함께 읽는다. 실기기, 다른 입력기, 선택 이벤트 순서와 다른 프레임워크는 검증하지 않았다.
