# U10·U13 · 앱을 외부 주소로 열기

2026-12-28 KST · 0.1.0-draft · [계획](../../../../plan/u13-incoming.md) · [앱](../../../../packages/cli/examples/incoming/App.jsx) · [실행기](../../../../packages/cli/scripts/check-incoming.mjs) · [라우터 계약](../../../api/router.md#앱-링크-받기)

React 19.2.8 문서 앱의 비개발 빌드다. 새 프로젝트 복사본에 실행마다 다른 스킴을 지정했다. 웹 서버는 상세 URL로 HTML을 제공하고 상대 번들 경로도 연결했다. Chrome 159에서 새로고침 뒤 history.state와 주소가 같았다. 모바일은 설치 직후 일반 실행을 확인하고 프로세스를 끝낸 다음 Android의 VIEW 인텐트와 iOS의 simctl openurl을 사용했다. 각 환경의 build.json은 앱 JS와 소스맵, 문서 해시를 포함한다.

| 빌드 | Chrome 159 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| Vite 8.3.1 | [직접](vite/web-direct.json) · [새로고침](vite/web-reload.json) | [시작](vite/android-cold.json) · [재진입](vite/android-warm.json) · [복귀](vite/android-final.json) | [시작](vite/ios-cold.json) · [재진입](vite/ios-warm.json) · [복귀](vite/ios-final.json) |
| Rspack 2.2.7 | [직접](rspack/web-direct.json) · [새로고침](rspack/web-reload.json) | [시작](rspack/android-cold.json) · [재진입](rspack/android-warm.json) · [복귀](rspack/android-final.json) | [시작](rspack/ios-cold.json) · [재진입](rspack/ios-warm.json) · [복귀](rspack/ios-final.json) |

두 빌드에서 각각 웹 2단계, 모바일 각 9단계의 화면과 요소를 저장했다. 앱이 방문 키를 처음 볼 때 매긴 번호로 같은 방문을 구별했다. 모바일은 일반 홈 1, 링크로 시작한 상세 2, 목록 3, 같은 주소를 다시 연 목록 3, 뒤로 간 상세 2 순이었다. 홈 버튼을 누른 다음 미등록 링크는 오류 4, 복귀는 2, 인코딩된 상위 경로는 오류 5, 마지막 복귀도 2였다. 시작 상세에는 뒤로 가기 버튼이 없었다. Android는 시스템 키, iOS는 왼쪽 가장자리 쓸기로 복귀했다.

첫 iOS 시도에서 [시스템 확인 화면](ios-first.png)이 떠 [앱 요소](ios-first.json)가 없었다. 전용 시뮬레이터에서만 앱 이름과 취소·열기 두 버튼이 일치할 때 열기를 선택하도록 고쳤다. [Vite 대화상자](vite/ios-cold-prompt.json)와 [Rspack 대화상자](rspack/ios-cold-prompt.json)를 확인했다. 실제 기기와 다른 시스템 언어, 스킴 충돌은 미검증이다.

[설정과 라우터 검사](focused.txt)는 잘못된 등록, 수신자 중복과 해제, 미등록 경로와 인코딩 경계를 포함한다. [C++ 입력 검사](../../../../packages/cli/scripts/incoming/check.cc)는 등록한 호스트 외의 전달을 거절하고 2,048바이트 경계와 따옴표를 포함한 경로를 검사한다. JS에 넘기기 직전 식을 별도로 받아 경로가 정확히 한 번 데이터로만 전달되는지 확인했다. 모바일 비교와 구분한다.

```sh
node --test packages/router/test/history.test.mjs packages/cli/test/settings.test.mjs
node packages/cli/scripts/incoming/check.mjs
node packages/cli/scripts/check-incoming.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-incoming.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
```

링크를 등록하지 않은 기존 history 예제도 Vite로 다시 빌드했다. [Android의 루트 이탈](and-default.json)과 [iOS의 중앙·짧은 이동 무시 및 가장자리 복귀](ios-default.json)를 확인했다.
