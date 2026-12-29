# U06 · 한 줄 선택 변경과 다음 입력

2026-12-30 KST · 0.1.0-draft · [사전 비교](../../../../plan/u06-selection-events.md) · [내부 계약](../../0109-document-controls.md#선택-변경-알림) · [앱 동작](../../../../packages/cli/scripts/selection-events/trace.js) · [적합성 검사](../x16-selection-events-2026-12-30/README.md)

## 앱과 입력

React, Vue, Svelte를 Vite와 Rspack으로 각각 빌드했다. macOS ARM64의 Chrome 159 헤드리스, Android 17 ARM64 AVD, iOS 26.2 ARM64 Simulator에서 [일반 앱](../../../../packages/cli/scripts/selection-events/collect.mjs) 18개를 실행했다. 변경 전 d935e99e3의 React·Vite 모바일 앱 두 개와 변경 후 앱의 번들을 대조했다. 별도의 편집기 시험 앱 두 개를 포함해 모바일 설치물 16개의 [실행 파일과 시험용 코드](payload.json)를 구분한다.

C는 selectionchange, S는 select, I는 input이다. 점으로 단계를 나누고 알림이 없으면 -를 쓴다. 연결된 입력에서 문서 캡처와 대상, 문서 버블을 거치는 동안 같은 이벤트와 입력을 유지하는지 확인한다. 대상의 리스너에서 선택을 읽는다.

1. a💙bc에서 이모지 범위 1–3을 선택하고 같은 요청을 반복한다. 한 작업에서 3–3으로 줄인 뒤 1–5로 넓힌다. 시작을 0으로, 끝을 3으로 바꾸고 전체 선택 후 커서를 끝에 둔다. 각 단계 사이에 210ms를 둔다.
2. 분리된 입력에서는 0–2 선택과 반복, 방향만 backward로 변경하는 과정을 함께 기록한다. 한 입력에 대기 중인 알림이 다른 입력을 막지 않아야 한다.
3. 입력 오른쪽을 누르고 왼쪽 키를 한 번 보낸 뒤 1을 입력한다. 위치 표시는 선택 알림에서만 갱신한다.

| 관찰 대상 | 연결된 입력 | 분리된 입력 | 왼쪽 키 | 1 입력 후 |
| --- | --- | --- | --- | --- |
| 변경 전 [Android](before-react-vite-android/ready.json)와 [iOS](before-react-vite-ios/insert.json) | `-.-.-.-.-.?!.-` | `-.-.-` | `- -` | `I -` |
| [Chrome](react-vite-web/ready.json) | `CS.-.CSS.CS.CS.SC.CS` | React는 `SC.-.SC`, 나머지는 `CS.-.CS` | `C 4-4` | `CIC 5-5` |
| [Android](vue-rspack-android/left.json)와 [iOS](svelte-vite-ios/insert.json) | `CS.-.CSS.CS.CS.CS.CS` | `CS.-.CS` | `C 4-4` | `CIC 5-5` |

이전 앱의 ?는 select()가 없다는 뜻이며 !는 요청한 범위와 실제 위치가 다르다는 뜻이다. 변경 후 18개 앱에서 마지막 값은 a💙b1c였다. 전체 선택에서 Chrome은 S를, 모바일에서는 C를 먼저 보냈다. 분리된 입력의 차이가 프레임워크 때문인지는 이 기록으로 판단하지 않는다.

초기 웹 검사에서 대상 처리기 안의 마이크로태스크가 버블 전에 실행돼 전파가 끝나지 않은 상태를 실패로 셌다. 별도 입력에서 각 단계와 다음 작업을 비교한 뒤 전파 종료 확인을 다음 작업으로 옮기고 다시 수집했다. 이전 모바일 앱의 누락은 같은 수정본으로 비교했다.

## 편집기에서 범위를 바꾼 경우

[시험 앱](../../../../packages/cli/scripts/selection-events/Editor.jsx)은 Android에서 포커스를 받지 않은 편집기의 InputConnection을, iOS에서 포커스를 받은 UITextField를 사용했다. OS의 편집기 API를 직접 호출한 결과다.

| 동작 | 범위 | 누적 알림 | 첫 관찰 번호 Android / iOS | 안정된 번호 |
| --- | --- | --- | --- | --- |
| 이모지 선택 | 1–3 | CS | 1 / 1 | 2 |
| [같은 범위](editor-android/same.json) | 1–3 | CS | 2 / 2 | 2 |
| [커서로 축소](editor-ios/caret.json) | 3–3 | CSC | 2 / 3 | 3 |
| 다시 확대 | 0–4 | CSCCS | 3 / 3 | 4 |
| Q 입력 | 1–1 | CSCCSIC | 5 / 5 | 5 |

[Android](editor-android/replace.json)와 [iOS](editor-ios/replace.json)에서 편집기와 앱 값이 모두 Qc였다. 화면 번호가 처음부터 같다고 가정하지 않는다. [검사기](../../../../packages/cli/scripts/selection-events/verify.mjs)는 첫 관찰과 안정된 상태, 화면 90개와 앱 원본을 함께 대조한다. 실기기, 키보드 표시, 문서 전체의 선택, 모든 입력 종류나 연속 입력의 시간 상한은 판정하지 않았다.
