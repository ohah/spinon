# U06 · 앱에서 한 줄 선택을 지정한 결과

2026-12-30 KST · 0.1.0-draft · [사전 기준](../../../../plan/u06-input-range.md) · [공개 예제](../../../api/html-observations.md#앱에서-선택-범위-지정) · [수명과 플랫폼 차이](../../0109-document-controls.md#앱에서-선택-범위-지정)

## 버튼을 누른 경우와 계속 편집한 경우

caca78c09의 Rspack 앱은 [Android](before-android/missing.png)와 [iOS](before-ios/missing.png)에서 Middle을 누르면 Missing을 표시했다. 같은 JS와 맵, HTML을 담은 변경 뒤 앱은 [Android](buttons/android-rspack/middle.png)와 [iOS](buttons/ios-rspack/middle.png)에서 Requested 1 3을 표시했다. 이 표시는 호출이 끝났음을 뜻한다. 버튼을 누르는 동안 입력 횟수는 0이었다.

기존 Android의 startPress와 iOS의 press는 입력 포커스를 해제한다. 첫 실험에서는 입력란을 탭하고 Middle과 Tick을 누른 뒤 숫자 7을 보냈으나 두 기기에서 값이 바뀌지 않았다. [버튼 앱](../../../../packages/cli/scripts/input-range/App.jsx)의 호출과 [편집을 계속하는 앱](../../../../packages/cli/scripts/input-range/Focused.jsx)의 실제 교체를 각각 검증했다. 웹 버튼 앱은 글자를 넣기 전에 입력란에 포커스를 다시 요청했다.

| 입력 | 앱이 반영한 값 | 웹에서 읽은 선택 | 다음 동작 |
| --- | --- | --- | --- |
| 0 | a💙bc | 1~3 | 다른 상태가 갱신된 뒤 이모지를 교체 |
| 7 | a7bc | 1~1 | 3~1을 요청해 위치 1에서 삽입 |
| 2 | a27bc | 2~5 | 2~99를 요청해 끝까지 교체 |
| 9 | a29 | 3~3 | 변경 처리 4회 |

React 프로덕션 앱을 Vite와 Rspack으로 각각 빌드했다. macOS ARM64의 [Chrome 159](focused/web-vite/4.json), [Android 17 ARM64 AVD](focused/android-vite/edit3.json)와 [iOS 26.2 ARM64 Simulator](focused/ios-vite/edit3.json)의 입력값과 앱 상태가 표의 순서와 일치했다. [Android](focused/android-rspack/edit3.png)와 [iOS](focused/ios-rspack/edit3.png)는 입력란에 한 번 탭한 뒤 adb 또는 idb로 숫자를 한 글자씩 보냈다. 일반 앱에서는 접근성 트리와 화면으로 값을 확인했다.

[Chrome의 경계 비교](buttons/web-vite/ranges.json)는 네 문자열에 분리·연결·포커스·읽기 전용·비활성 상태와 인수 13가지를 조합했다. 두 번들러 각각 260건이다. 선택 직후 동기적으로 관찰한 이벤트만 기록했다.

## OS 편집기에 직접 보낸 한글 조합

[별도 앱](../../../../packages/cli/scripts/input-range/Editor.jsx)에는 기존 편집기 구동 코드를 추가했다. [Android](editor-android/build.json)는 포커스 없는 EditText의 InputConnection, [iOS](editor-ios/build.json)는 포커스를 받은 UITextField를 사용했다. 구동 코드는 첫 네 입력에서 선택 범위를 쓰지 않는다. 앱이 지정한 범위를 읽고 입력을 이어 간다.

- a💙bc에서 한을 입력하면 a한bc, 2를 입력하면 a2한bc, 끝을 입력하면 a2끝이다. 위치와 실제로 교체한 부분이 [Chrome 버튼 앱](buttons/web-rspack/7.json)과 일치했다.
- 한을 조합하는 동안 앱에서 0~3을 요청하고 곧바로 1~2를 요청했다. 두 편집기 모두 조합 위치 3~4와 커서 4를 유지했다. [Android](editor-android/finish.json)와 [iOS](editor-ios/finish.json)는 조합 종료 후 1~2를 선택했다. iOS에서 종료 직후 첫 표본은 커서 4였고 540ms 대기 후 다시 수집한 표본은 1~2였다. 다음 Q는 aQ끝한을 만들었다. 이 대기 시간은 처리 지연 측정값이 아니다.
- 뒤로 선택한 0~1을 편집기에서 2~3으로 옮겼다. Tick으로 다시 그려도 유지했다. Repeat으로 앱이 다시 지정하자 [Android](editor-android/repeat.json)는 시작 1과 끝 0, [iOS](editor-ios/repeat.json)는 시작 0과 끝 1을 기록했다. 해당 버튼은 React 상태를 변경하지 않는다.
- 화면의 Checked는 객체 종류와 동일성, 잘못된 수신 객체와 인수, 복제와 분리된 입력, 인수 변환 순서 등 12개 검사를 통과했다는 뜻이다. 새 앱의 선택 요청과 사용자 편집, 기존 읽기 전용 및 조합 기록을 구분한다.

## 재현과 한계

[수집 도구](../../../../packages/cli/scripts/input-range/mobile.mjs)는 전용 기기 ID와 빌드 출력, 새 기록 경로를 받는다. App.jsx와 Focused.jsx를 각각 App.jsx로 복사하고 [공통 CSS](../../../../packages/cli/scripts/keyboard/App.css)를 둔다. spinon.json의 schemaVersion은 1, renderer는 document, entry는 App.jsx다. [웹 수집](../../../../packages/cli/scripts/input-range/web.mjs)은 전용 agent-browser 세션을 사용한다.

[편집기 사본 생성](../../../../packages/cli/scripts/composition/fixture.mjs)에 range를 지정해 플랫폼별 호스트의 사본과 ime-플랫폼.json을 준비한다. [빌드](../../../../packages/cli/scripts/composition/build.mjs)와 [수집](../../../../packages/cli/scripts/composition/collect.mjs)에도 range를 지정한다. [패키지 대조](../../../../packages/cli/scripts/input-range/payload.mjs)는 Android와 iOS 순으로 변경 전 Rspack, 버튼 Vite와 Rspack, 연속 입력 Vite와 Rspack, 검증용 앱 출력을 받아 [네이티브 본문과 편집기 지문](payload.json)을 남긴다. 일반 앱에는 검증용 명령 문자열이 없었다.

```sh
node packages/cli/scripts/input-range/verify.mjs spec/internal/evidence/u06-input-range-2026-12-30
```

이 검사는 화면 90개와 기록을 대조한다. 실기기, 다른 입력기, 다른 프레임워크와 결합 문자 경계의 OS별 보정은 이 결과에 포함하지 않았다.
