# J12 · 한 줄 편집의 대상과 전파

2026-12-30 KST · 0.1.0-draft · U06, S05, X06 · [사전 기준](../../../../plan/j12-editor-input.md) · [실행 코드](../../../../packages/cli/scripts/editor-input/trace.js) · [호출 예](../../../api/html-observations.md#편집-중인-입력과-이벤트) · [계약](../../0109-document-controls.md#편집-이벤트-전달)

## 다음 키가 대체한 문자

817afafbf에서 [Android](before-react-vite-android/2.json)와 [iOS](before-react-vite-ios/2.json)의 React 앱은 target으로 선택을 지정할 수 없었다. 1 다음에 2를 입력하면 12였다. 같은 앱 소스를 변경한 호스트와 어댑터에서 빌드해 다시 실행했다. 모바일의 JS 번들에는 어댑터가 포함되므로 변경 전후의 해시가 다르다.

React·Vue·Svelte를 Vite와 Rspack으로 빌드했다. macOS ARM64 Chrome 159, Android 17 ARM64 AVD와 iOS 26.2 ARM64 Simulator에서 각각 여섯 앱을 실행했다. 웹은 브라우저의 inserttext, 모바일은 전용 환경에서 adb와 idb로 숫자를 한 글자씩 넣었다. 표의 위치 단위는 UTF-16 코드 유닛이다.

| 키 | 처리 중인 값 | 처리 중 커서 | 요청 직후 범위 | 앱 값 | 순서 |
| --- | --- | --- | --- | --- | --- |
| 1 | 1 | 1 | 0~1 | 1 | CTABF |
| 2 | 2 | 1 | 0~0 | 2 | CTABF |
| 3 | 32 | 1 | 0~1 | A💙B | CTABF |
| 4 | A💙B4 | 5 | 1~3 | A💙B4 | CTABF |
| 5 | A5B4 | 2 | 2~2 | A5B4 | CTAF |
| 6 | 처리기 미호출 | 해당 없음 | 해당 없음 | A5B4 | CTF |

- C는 문서 캡처, T는 대상의 캡처, A는 앱 처리기, B는 문서 버블이다. F는 전송 후에 원래 이벤트의 currentTarget과 경로를 정리한 상태다. 5에서는 앱이 전파를 막고 6에서는 대상 리스너가 즉시 중단한다. 첫 입력에서 두 번 범위를 바꿨다. [웹](react-vite-web/1.png), [Android](react-vite-android/2.png)와 [iOS](react-vite-ios/2.png)에서 마지막 선택이 다음 입력에 적용됐다.
- 앱이 값을 바꾼 뒤 다음 글자는 [Vue](vue-rspack-ios/4.json)와 [Svelte](svelte-rspack-android/4.json) 등에서 새 값 끝에 붙었다. [이모지를 숫자로 교체](react-rspack-android/5.json)한 뒤 마지막 입력을 차단했다. [웹 Svelte](svelte-vite-web/6.json)는 입력 칸에 A56B4가 남았다. 앱 상태는 A5B4였다. 나머지 조합은 둘 다 A5B4였다.
- 앱이 처음 보낸 합성 InputEvent의 호출 수는 [웹 Vue](vue-vite-web/0.json)와 [웹 Svelte](svelte-rspack-web/0.json)에서 1, 웹 React와 모바일에서 0이다. 앱의 DOM 리스너는 모든 조합에서 신뢰되지 않은 이벤트를 한 번 받았다. 웹과 모바일의 처리기 호출 차이는 남아 있다.

## 같은 문자열을 다시 조합하는 경우

[첫 Vue·Vite Android 실행](duplicate-vue-vite-android/6.json)에서는 6을 차단하고 A5B4를 복원한 뒤 일곱 번째 통지가 왔다. [진단 사본](diagnostic-vue-vite-android/6.json)의 TextWatcher에서 교체 직전과 직후 문자열, 앱이 다시 쓰는 중인지와 조합 시작 위치를 기록했다. [이 호출 기록](composing-logcat.txt)에서 A56B4를 복원한 뒤 BaseInputConnection.setComposingText가 같은 네 글자를 다시 지정했다. 당시 기본 입력기는 Gboard였다. 이 기록으로 발생 빈도는 알 수 없다.

[실험 순서](../../../../packages/cli/scripts/editor-input/steps.mjs)를 고정하고 Android는 포커스 없는 EditText의 별도 입력 연결을, iOS는 포커스를 받은 UITextField를 사용했다. 일반 앱에는 이 구동 코드를 넣지 않았다. [앱](../../../../packages/cli/scripts/editor-input/Editor.jsx)의 Input 마지막 열은 앱이 받은 편집별 isComposing 값이다.

| Android 입력 | 변경 전 횟수 | 변경 후 횟수 | 변경 후 조합 기록 |
| --- | --- | --- | --- |
| 한을 조합 | 5 | 5 | 00001 |
| 같은 한을 재지정 | [6](duplicate-editor-android/same.json) | [5](editor-android/same.json) | 00001 |
| 녕으로 교체 | [7](duplicate-editor-android/other.json) | [6](editor-android/other.json) | 000011 |

수정 후 [Vue·Vite](vue-vite-android/6.json)와 [Vue·Rspack](vue-rspack-android/6.json)의 일반 앱도 여섯 단계와 앱 호출 다섯 번으로 끝났다. [Android](editor-android/finish.json)와 [iOS](editor-ios/finish.json)는 조합 중에 요청한 선택을 종료 후 1~2로 표시했다. 그 뒤 Q를 넣으면 각각 한Q끝녕, 한Q끝한이 됐다. iOS에서는 같은 조합 문자를 재지정하는 두 단계를 실행하지 않았다.

## 재현

1. [수집기](../../../../packages/cli/scripts/editor-input/collect.mjs)에 비어 있는 새 출력 경로, 새 기록 경로, 프레임워크, 번들러, 플랫폼과 전용 기기 ID를 전달한다. iOS는 별도 기기 집합과 idb 소켓 경로를 사용한다. 웹은 agent-browser로 격리된 세션을 만든다.
2. [편집기 사본](../../../../packages/cli/scripts/composition/fixture.mjs)은 event 모드로 만든다. Android는 SpinonActivity.java, iOS는 ios.mm에 적용하고 해시는 사본 루트의 ime-플랫폼.json에 저장한다. [빌드](../../../../packages/cli/scripts/composition/build.mjs)와 [수집](../../../../packages/cli/scripts/composition/collect.mjs)에도 event를 전달한다.
3. [실행 파일 검사](../../../../packages/cli/scripts/editor-input/payload.mjs)는 기록 폴더와 모바일 빌드 출력 19개를 받는다. [대조 결과](payload.json)에 앱 ID별로 실제 포함된 JS, HTML과 실행 파일의 지문, 구동 코드와 진단 표시 유무를 기록했다. 기존 앱과 변경 중 발견한 실패는 보관 자료로 재검사한다.

```sh
node packages/cli/scripts/editor-input/verify.mjs spec/internal/evidence/j12-editor-input-2026-12-30
node --test packages/cli/test/editor-input.test.mjs
```

첫 검사는 보관된 화면 188개와 트리, 편집기 위치와 상태를 재검사한다. 두 번째는 Node의 격리된 실행 환경에서 호스트 JS의 생성자와 예외, 재전송과 캡처 중단을 확인한다. 실기기, 다른 키보드와 조합 이벤트 전체의 순서는 확인하지 않았다.
