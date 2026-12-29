# U06 · 한 줄 제어 입력의 조합 종료

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/u06-composition-end.md) · [계약](../../0109-document-controls.md#조합-종료) · [검증 앱](../../../../packages/cli/scripts/composition/App.jsx)

## 변경 전과 후

같은 입력에서 앱은 ㅎ을 H, 한을 K, 중을 M으로 바꾼다. 값이 K 또는 KM일 때 이메일 키보드와 완료 키를 요청한다. 입력기 조합이 살아 있는 동안에는 편집기에 원문이 남아야 한다. 기준 호스트는 0d5bb71c4다.

| 단계 | Android 17 AVD | iOS 26.2 Simulator |
| --- | --- | --- |
| ㅎ → 한 조합 중 | 한, 앱 K, 편집 2회 | 한, 앱 K, 편집 2회 |
| 변경 전 종료 | [한과 이전 키 설정 유지](before/marked/android/finish.json) | [K 반영, 같은 한을 3번째 편집으로 보냄](before/marked/ios/finish.json) |
| 변경 후 종료 | [K, 종류 33, 동작 6, 편집 2회](after/marked/android/finish.json) | [K, 종류 7, 동작 9, 편집 2회](after/marked/ios/finish.json) |
| 종료 직후 끝 추가 | [K중끝 수신, KM끝 표시](after/marked/android/race.json) | [K중끝 수신, KM끝 표시](after/marked/ios/race.json) |
| 값 유지, 키 설정만 변경 | [K 유지, 완료](after/marked/android/accept.json) | [K 유지, 완료](after/marked/ios/accept.json) |

변경 후에는 두 번째 조합 취소, 같은 입력 차례에 조합 시작과 종료, Reset으로 편집기를 교체한 뒤 이전 편집기에서 조합을 끝내는 경우도 대조했다. 변경 전 플랫폼별 4단계, 변경 후 각 15단계다. sample은 준비 신호가 켜진 첫 표본이며 종료 콜백에서 적용을 예약하면 직전 값이 보일 수 있다. field는 540 ms를 더 기다린 뒤 읽은 편집기 상태다. tree에는 OS가 읽은 입력란과 앱이 받은 마지막 원문, 제어 값, 편집 횟수가 들어 있다. png는 같은 단계의 화면 지문이다.

## 수집 범위

- marked는 Vite 검증 사본에서 Android의 InputConnection 또는 iOS의 UITextInput을 구동했다. Android에서 탭한 채 별도 연결을 만들면 영문 Gboard가 ㅎ의 조합을 먼저 끝내는 실행이 있었다. 비교에서는 포커스를 주지 않고 실제 EditText의 연결을 사용했다. iOS에서는 입력란을 탭해 포커스를 줬다. 이 과정은 한글 자판을 직접 누르거나 실기기를 시험한 기록과 구분한다.
- vite와 rspack은 구동 코드를 넣지 않은 일반 앱이다. 변경 전후 두 플랫폼에서 Code 탭, OS를 통한 73 입력, Reset, 다시 73 입력을 확인했다. 8개 빌드에서 각각 4단계다. 빌드할 때 Android DEX와 iOS 실행 파일에서 구동 코드의 이름과 단계 파일 표지가 일반 앱에 없는지 확인하고 지문을 남겼다.
- 수정 전후 앱 파일, 검증 사본과 일반 앱의 Vite 산출물, 두 플랫폼의 번들러별 산출물이 일치했다. 검증 코드로 얻은 키보드 종류와 동작 값은 OS 키보드의 실제 키 이름을 뜻하지 않는다.

## 다시 검사하기

저장소 루트에서 다음 명령으로 70단계의 상태와 화면을 대조한다. 기기 실행을 반복하지 않는다.

```sh
node packages/cli/scripts/composition/verify.mjs spec/internal/evidence/u06-composition-end-2026-12-29
```

새로 수집할 때는 [빌드](../../../../packages/cli/scripts/composition/build.mjs)에 새 출력 폴더, 준비된 소스 루트, 번들러, 플랫폼을 순서대로 전달한다. 일반 빌드는 원본을 사용한다. 검증 빌드는 격리된 사본에서만 [fixture](../../../../packages/cli/scripts/composition/fixture.mjs)에 플랫폼과 해당 호스트의 소스 문자열을 넘겨 반환된 text로 호스트를 교체한다. hashes는 사본 루트의 ime-android.json 또는 ime-ios.json으로 저장한다.

[수집기](../../../../packages/cli/scripts/composition/collect.mjs)에는 빌드 폴더, 새 기록 폴더, 전용 기기 식별자, idb 소켓, 모드를 전달한다. Android에서는 before-direct와 after-direct, iOS에서는 before와 after를 사용한다. 일반 앱 모드는 plain이다. iOS는 전용 Simulator 집합과 해당 소켓을 함께 사용한다. 수집기는 시험 앱을 설치하고 종료할 때 제거한다.
