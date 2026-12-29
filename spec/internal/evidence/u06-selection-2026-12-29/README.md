# U06 · 한 줄 제어 입력의 값과 선택

2026-12-29 · 0.1.0-draft · [계약](../../0109-document-controls.md#제어-값이-달라질-때의-선택) · [검증 계획](../../../../plan/u06-selection.md) · [앱](../../../../packages/cli/scripts/selection/App.jsx) · [키보드 재검사](../x16-selection-2026-12-29/README.md)

## 변경 전

6201d7340에서 abcd의 bc를 선택하고 x를 넣었다. 앱이 axd를 aXXd로 바꿨을 때 Android는 이전 선택 끝 2를 새 길이 안으로 잘라서 썼다. iOS에서 입력란이 포커스를 잃은 뒤에는 UIKit이 이전 위치를 유지했다. 다음 q가 중간으로 들어갔다. 이모지가 들어 있는 a💙c에서는 위치 2가 서로게이트 쌍 안에 해당한다. iOS에서 입력란에 포커스를 다시 주면 수정 전에도 끝으로 이동했다.

| 관찰 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 포커스가 있는 Android에서 다음 q | [aXqXd](before-focus/android/next.json) | [aXXdq](after-focus/android/next.json) |
| 포커스를 잃은 iOS에서 다음 q | [aXqXd](before/ios/next.json) | [aXXdq](after/ios/next.json) |
| 포커스를 다시 받은 iOS에서 다음 q | [aXXdq](before-focus/ios/next.json) | [aXXdq](after-focus/ios/next.json) |
| Android의 이모지 변환 후 커서 | [2](before/android/emoji.json) | [4](rspack/android/emoji.json) |
| iOS의 한글 조합 종료와 후속 글자 | [a한끝글c](before/ios/tail.json) | [a한글c끝](rspack/ios/tail.json) |

## 입력과 비교

[Chrome 159](web/vite/expand.json)는 실제 React DOM 입력란에 선택을 지정하고 텍스트를 넣었다. 웹은 확정된 한을 넣어 [다음 입력](web/rspack/tail.json)을 확인했다. 웹의 한글 조합 순서는 측정하지 않았다. 두 번들러에서 각 14단계다.

[모바일 시험용 사본](../../../../packages/cli/scripts/selection/driver.mjs)은 Android 17 API 37 AVD의 InputConnection과 iOS 26.2 Simulator의 UITextInput을 사용했다. 앱에서 받은 원문, 제어 값, 편집 횟수와 함께 실제 편집기의 UTF-16 선택·조합 범위, 포커스, 제출 번호와 화면을 확인했다. 각 기록의 sample은 준비 신호 뒤 첫 표본이고 field는 540 ms 뒤 상태다. 조합 종료 직후에는 직전 문자열이 첫 표본에 남을 수 있다. 최종 상태에서는 반드시 변환이 끝나 있어야 한다.

- before와 after는 Vite, rspack은 Rspack이다. 수정 전 51단계, 수정 후 번들러별 51단계다. 각 빌드의 두 실행에서 같은 실행 파일을 재설치했다.
- 기본 실행은 Android에서 포커스 없는 연결을 사용한다. iOS에서는 첫 선택 후 Tick을 눌러 포커스를 해제한다. 각 14단계다.
- 이름 끝에 -focus가 붙은 실행은 두 플랫폼에서 먼저 입력란을 탭하고, Tick을 누른 뒤 다시 탭한다. iOS는 14단계를 확인했다. Android는 화면 입력기가 별도 연결의 조합 상태를 바꿀 수 있어 일반 편집과 이모지 변환까지 9단계를 확인했다. 실제 자판을 눌러 한글을 조합하거나 물리 기기를 검사한 기록은 아니다.
- [기존 조합 입력](../u06-composition-end-2026-12-29/README.md)도 현재 호스트로 다시 실행했다. 조합 종료, 취소, 새 입력과 교체를 검증 사본에서 30단계로 확인했다. 검증 코드가 없는 Vite·Rspack 앱에서는 OS 입력과 초기화·재입력 16단계를 별도로 관찰했다. 일반 빌드의 Android DEX와 iOS 실행 파일에 시험용 단계 파일명과 구동 메서드가 없는지 확인했다.

## 재현

```sh
d=spec/internal/evidence/u06-selection-2026-12-29
node packages/cli/scripts/selection/verify.mjs "$d"
node packages/cli/scripts/composition/verify.mjs "$d/composition" --current
```

새 실행은 [웹 수집기](../../../../packages/cli/scripts/selection/web.mjs)에 새 빌드·기록 폴더와 번들러를 전달한다. [조합 검증 사본 준비](../u06-composition-end-2026-12-29/README.md#다시-검사하기)에서 fixture의 세 번째 인자로 true를 전달하고 build.mjs의 마지막 인자에 selection을 추가한다. collect.mjs에 selection 또는 selection-focused 모드를 전달한다. 원래 조합 입력은 기존 방식으로 after에만 수집하며 --current로 현재 소스와 대조한다.
