# U06 · 한 줄 입력의 키보드 힌트와 문자열 유지

2026-12-29 · 0.1.0-draft · [구현 전 기준](../../../../plan/u06-input-mode.md) · [편집기 계약](../../0109-document-controls.md#키보드-힌트) · [입력 앱](../../../../packages/cli/scripts/keyboard/App.jsx)

## 재현과 조정

기존 어댑터에 입력 모드 검사를 적용하면 React의 inputMode와 Vue·Svelte의 inputmode가 모두 지원하지 않는 속성이라는 TypeError로 거부됐다. 수정 뒤 세 어댑터의 문서 검사 49개가 통과했다. 잘못된 이름과 값, 중복 지정, 같은 노드에서 변경·제거하는 경우도 포함한다.

첫 수집에서는 다음 버튼을 누르면 모바일의 기존 편집 종료 동작이 먼저 실행됐다. Android 입력기는 종류 0, 표시 꺼짐을 보고했다. [초기 입력](before/focused.json)과 [버튼 직후](before/blurred.json)를 남겼다. 최종 입력은 73을 입력하면서 같은 편집기의 힌트를 바꾸고 그 뒤부터는 버튼을 누를 때마다 입력란을 다시 연다.

## 확인 범위

macOS ARM64와 Node 24.20.0에서 React 19.2.8의 Vite 8.3.1·Rspack 2.2.7 프로덕션 앱을 실행했다. 앱마다 생략, NUMERIC, decimal, tel, email, url, search, text, numeric, 제거의 열 단계다. 입력값과 앱 출력이 함께 빈 문자열에서 73, A73으로 바뀌었다. 숫자 힌트를 다시 요청한 뒤에도 A73이 남았다.

- Chrome 159에서 같은 입력란의 원문 NUMERIC과 반영값 numeric, [제거 후](rspack/web/9.json) 속성 부재와 빈 반영값을 확인했다. 첫 전환은 입력 중이며 이후 각 단계는 입력란을 다시 선택한 뒤의 포커스를 본다.
- Android 17 API 37.1 ARM64 AVD에서 73은 adb 입력으로 전달했다. 현재 앱에 속한 편집기의 입력 종류·변형과 소수점 플래그, 동작 번호와 표시 여부만 기록했다. [숫자판](vite/android/1.png), [전화번호](vite/android/3.png), [검색 키](vite/android/6.png), [제거](vite/android/9.png)에서 포커스와 입력기 상태를 확인했다.
- iPhone 17 Pro iOS 26.2 Simulator에서 idb로 입력한 [73](vite/ios/1.json)과 [A73](rspack/ios/8.json)을 접근성 트리와 비교했다. [기본 화면](vite/ios/0.png)과 [전환 화면](vite/ios/1.png)에 소프트 키보드가 보이지 않았다. 시스템 설정을 유지하고 별도 사본에서만 [관찰 코드](field/inspect.diff)를 적용해 Vite 앱으로 실행했다. UITextField.keyboardType을 접근성 이름 뒤에 붙여 [숫자](field/1.json), [검색](field/6.json), [제거](field/9.json) 등 열 단계에서 0, 4, 8, 5, 7, 3, 10, 0, 4, 0을 확인했다. 이 이름은 배포용 코드에 들어가지 않는다.

[수집기](../../../../packages/cli/scripts/keyboard/collect.mjs)는 새 결과 폴더, 번들러, 플랫폼, 전용 가상 기기 식별자와 Simulator용 idb 소켓을 인자로 받는다. 아래 명령은 저장한 입력·결과와 화면 파일을 검사한다. 조합 중 변경, 화면 키 위치와 선택 범위, 실기기와 실제 입력 언어별 비교는 남아 있다.

```sh
node packages/cli/scripts/keyboard/verify.mjs spec/internal/evidence/u06-keyboard-2026-12-29
```

## 전체 시나리오 재검사

[비동기 앱 재수집](../u06-input-async-2026-12-29/README.md)을 포함해 13개 시나리오에서 2427개 파일과 검사 42건을 대조했다. [재현](replay.json)은 성공했고 [엄격 검사](strict.json)는 종료 코드 2다. 모바일 기본 글꼴 두 건과 웹의 기본 탭 대체 한 건이 달라 통과 27, 실패 3, 부분 3, 차단 5, 해당 없음 1이다.

[기존 터치 검사](../d01-local-page-2026-12-29/README.md)에서 두 호스트의 소스 지문이 달라졌다. a37992c80의 두 호스트 파일과 D01 당시 값이 각각 같았다. [검사기](../../../../packages/cli/scripts/gesture/check.mjs)가 D01의 보관 경로에서만 원래 지문을 쓰도록 구분했다. 두 번들러에서 원본 재검사는 통과했고 다른 경로에서 같은 두 지문을 내면 실패했다. 이 재검사로 새 호스트에서의 다중 접촉을 판정하지 않는다.
