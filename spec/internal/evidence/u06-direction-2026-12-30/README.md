# U06 · 한 줄 선택 방향과 편집기 응답

2026-12-30 KST · 0.1.0-draft · [비교 기준](../../../../plan/u06-direction.md) · [계약](../../0109-document-controls.md#선택-위치의-관측) · [예제](../../../api/html-observations.md#선택-방향과-포커스) · [적합성 검사](../x16-direction-2026-12-30/README.md)

## 재현

macOS ARM64의 Chrome 159 헤드리스, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 [문서 앱](../../../../packages/cli/scripts/selection-direction/source.mjs)을 실행했다. React, Vue, Svelte와 Vite, Rspack을 조합했다. 수정 전 5f3baa69f의 두 모바일 앱은 React와 Vite로 만들었다. 수정 전후에 앱의 JS와 소스 맵, HTML이 같은지 확인했다.

[관찰 코드](../../../../packages/cli/scripts/selection-direction/trace.js)는 한 줄 입력에 300ms 간격으로 일곱 번 선택을 요청한다. 첫 범위 1–3을 forward로 두 번, backward로 두 번, none으로 한 번 지정한다. 이어서 커서 2에 backward를 지정하고 1–3을 backward로 선택한다. 첫 입력 abcde에는 포커스가 없다. 입력란을 누르고 0을 입력하면 앱이 a💙bc로 바꾼 뒤 같은 과정을 반복한다. 마지막에 7을 입력한다.

- Request는 요청 직후, Later는 다음 요청 전의 UTF-16 시작·끝과 방향 첫 글자다. 예를 들어 13b는 1–3의 backward다. Events의 두 자리는 각 단계의 select 횟수와 selectionchange 횟수다. 반복해서 같은 요청을 한 두 단계의 기대값은 00이다.
- [수집기](../../../../packages/cli/scripts/selection-direction/collect.mjs)는 앱의 표시와 실제 입력란의 값, 접근성 트리와 화면을 기록한다. Chrome에서는 선택과 활성 입력도 직접 읽는다. iOS의 포커스는 입력과 선택 동작으로 비교했다. 접근성 트리에서 직접 읽은 활성 입력은 Android에서 확인했다.

| 앱 | 입력 전 Later | 입력 후 Later | 두 과정 각각의 Events |
| --- | --- | --- | --- |
| [이전 Android](before-react-vite-android/blurred.json) | 13n 13f 13b 13b 13n 22n 13b | 13n 13f 13b 13b 13n 22n 13b | 22 11 11 00 11 12 11 |
| [이전 iOS](before-react-vite-ios/focused.json) | 13n 13n 13n 13n 13n 22n 13n | 13n 13n 13n 13n 13n 22n 13n | 22 22 22 22 00 12 22 |
| [Chrome](react-vite-web/focused.json) 및 수정 뒤 [Android](react-vite-android/focused.json)와 [iOS](react-vite-ios/focused.json) | 13f 13f 13b 13b 13n 22b 13b | 13f 13f 13b 13b 13n 22f 13b | 11 00 11 00 11 11 11 |

수정 전에는 양끝에서 방향을 복원할 수 없을 때도 none으로 덮어썼다. 이에 따라 앱이 알린 선택을 편집기가 바꾼 것으로 보아 다시 알렸다. 수정 후 18개 앱에서 Request와 Later가 일치했다. 모든 앱에서 마지막 글자 입력 후 [실제 값과 앱의 값](svelte-rspack-ios/replace.json)은 a7bc였고 커서는 2, 방향은 none이었다. 사용자가 같은 범위의 방향만 뒤집는 제스처, 조합 중인 문자열과 실기기 입력은 여기서 측정하지 않았다.

## 기록 검사

[실행 파일 검사기](../../../../packages/cli/scripts/editor-input/payload.mjs)에 이 폴더와 `--selection-direction`, 모바일 출력 경로 14개를 넘겼다. 실행 파일에 JS와 HTML이 각각 한 번 포함되는지 확인하고 [패키지별 해시](payload.json)를 남겼다. 시험 드라이버와 진단 코드가 없는 앱들이다. [검사기](../../../../packages/cli/scripts/selection-direction/verify.mjs)는 모바일 실행 파일과 편집기, 번들, 화면 60개와 위치를 대조한다.

```sh
node packages/cli/scripts/selection-direction/verify.mjs spec/internal/evidence/u06-direction-2026-12-30
```
