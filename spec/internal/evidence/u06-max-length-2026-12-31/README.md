# U06 · 한 줄 입력의 길이 제한 관찰

2026-12-31 · 0.1.0-draft · [비교 계획](../../../../plan/u06-max-length.md) · [편집기 계약](../../0109-document-controls.md#사용자가-입력하는-길이) · [사용 예](../../../api/html-observations.md#한-줄-입력의-길이-제한)

## 비교 대상

- [Chrome 159.0.8154.113](chrome.json)에서 [19개 입력](../../../../packages/cli/scripts/max-length/cases.mjs)을 같은 브라우저의 새 프로필로 두 번 실행했다. 두 JSON이 바이트 단위로 같았다. DevTools의 insertText, imeSetComposition과 Backspace를 썼다. 두 번 모두 브라우저 종료와 임시 프로필 제거를 확인했다.
- 일반 React 문서 앱은 [Android 17 AVD와 Vite](android.json), [iOS 26.2 Simulator와 Rspack](ios.json)에서 실행했다. 각 빌드의 앱 번들 파일을 검증하고 최종 DEX와 실행 파일에 편집기 구동 표시 두 개가 없는지 검사했다. 같은 입력란에 OS로 73을 보냈다. 빈 입력의 접근성 값은 안내 문구도 포함하므로 바로 아래 앱 상태 문구로 본문과 처리기 횟수를 함께 확인했다.
- [Android 편집기](android-editor.json)와 [iOS 편집기](ios-editor.json)는 별도의 검증 사본에만 구동 코드를 넣었다. 같은 편집기의 유지, 현재 한도와 조합 구간, 커서, OS가 보유한 값, 앱이 돌려준 값과 처리기 횟수를 기록했다. Android는 화면 입력기가 별도 연결의 조합을 종료하지 않도록 포커스 없는 EditText의 InputConnection을 사용했다. iOS는 첫 응답자인 UITextField에 입력했다. 실제 사용자 키보드의 후보 선택과 클립보드, 실기기 검사는 남아 있다.

## 일반 앱에서 73을 입력한 결과

| 앱 상태 | 입력 뒤 값 | 변경 처리 횟수 |
| --- | --- | --- |
| 길이 1 | 7 | 1 |
| 길이 0 | 빈 값 | 0 |
| 길이 1에 앱이 AB를 설정 | AB | 0 |
| 길이 3과 읽기 전용 | 빈 값 | 0 |
| 잠금 해제와 길이 1 | 7 | 1 |
| 한도 제거 | 73 | 2 |

## 편집기에서 확인한 차이

19개 최종 값과 11개 조합 중간 값이 두 모바일 편집기에서 Chrome과 같았다. 한 칸만 남은 위치에 💙를 넣으면 쌍의 앞부분도 들어가지 않았다. 기존 선택을 지우면 그만큼의 여유를 다시 사용했다. 한도를 넘는 조합은 확정할 때 조합 범위만 줄였다. 같은 한글을 그대로 확정할 때 Chrome은 입력 이벤트가 한 번 더 있었고 두 모바일 앱은 조합 중의 두 번만 처리했다.

문자열 가운데에서 삽입이 잘리거나 거절된 여섯 경우에는 커서가 달랐다. 표는 UTF-16 시작점에서 잰 위치다. 두 모바일 편집기는 실제로 반영한 부분의 끝에 커서를 뒀다.

| 사례 | 최종 값 | Chrome | Android와 iOS |
| --- | --- | --- | --- |
| middle | abXcd | 5 | 3 |
| selected | a한글b | 4 | 3 |
| full | ab | 2 | 1 |
| overflow | ABDE | 3 | 2 |
| shorter | A한E | 3 | 2 |
| suffix | a한BC | 3 | 2 |

## 수정 전후

- 기존 세 어댑터에서는 [길이 제한 검사](before.txt)가 지원하지 않는 속성 오류로 멈췄다. 공통 렌더러에서 정수 범위와 중복을 검사하고 속성을 전달한 뒤 세 검사가 통과했다.
- Android 첫 구현은 한도 2인 기존 값 ABCDE의 1~4 구간에 조합 표시만 붙였다가 떼면 [AE로 줄었다](region-before.txt). 실제로 편집된 조합 구간을 추적한 뒤에는 region 단계에서 ABCDE가 유지되고 처리기가 호출되지 않았다. 그 다음 2~3 구간을 교체하면 ABDE가 되고 한 번 호출됐다.

## 이전 실행 기록과의 경계

입력 설정을 분리하고 두 편집기를 수정한 뒤 X16에서 이전 화면 연결과 터치 기록이 현재 소스 지문과 달라 네 검사가 실패했다. Git의 83876390d, b93dde653, 3e3c70469에서 각각 Android 묶음 이동, iOS 보류 탭, Android 표면 연결의 원본을 대조했다. 세 기록에만 당시의 해당 파일 지문을 사용한다. 복제한 기록의 변조 검사에는 명시적으로 `--recorded`를 전달한다. 새 경로는 기본적으로 현재 파일을 대조한다. 이전 앱의 실행 결과와 화면 자료는 유지했다.

## 재현

[CLI 검증 스크립트](../../../../packages/cli/scripts/max-length/verify.mjs)를 저장소 루트에서 실행한다. 새 출력 경로와 별도로 준비한 전용 AVD와 Simulator, 해당 Simulator의 idb 소켓을 사용한다. SPINON_SIM_DEVICE_SET과 SPINON_V8_DIR은 각 환경의 전용 기기 세트와 고정 V8 경로를 가리킨다.

```sh
s=packages/cli/scripts/max-length
node "$s/verify.mjs" spec/internal/evidence/u06-max-length-2026-12-31 --current
work=$(mktemp -d)
node "$s/capture.mjs" "$work/chrome.json"
node "$s/prepare.mjs" "$work/copy"
node "$s/build.mjs" "$work/a" android vite
node "$s/build.mjs" "$work/i" ios rspack
node "$s/build.mjs" "$work/ae" android vite "$work/copy"
node "$s/build.mjs" "$work/ie" ios rspack "$work/copy"
node "$s/collect.mjs" "$work/a" "$work/android.json" "$AVD"
node "$s/collect.mjs" "$work/i" "$work/ios.json" "$SIM" "$IDB_SOCKET"
node "$s/collect.mjs" "$work/ae" "$work/android-editor.json" "$AVD"
node "$s/collect.mjs" "$work/ie" "$work/ios-editor.json" "$SIM" "$IDB_SOCKET"
node "$s/verify.mjs" "$work" --current
```
