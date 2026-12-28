# X07 · Vue와 Svelte 개발 세션의 입력과 오류 복구

2026-12-28 KST · 0.1.0-draft · [사전 판정](../../../../plan/x07-frameworks.md) · [명령](../../../api/cli.md#vue와-svelte-프로젝트)

Vite 8.3.1 개발 서버에서 [비교 실행기](../../../../packages/cli/scripts/check-framework-dev.mjs)로 새 앱을 만들었다. 다음 명령에는 비어 있는 전용 Android AVD와 iOS Simulator, 같은 Simulator를 가리키는 idb 소켓이 필요하다. SPINON_SIM_DEVICE_SET이 있으면 그 안의 대상만 사용한다. 웹은 별도의 agent-browser 세션에서 열었다.

```sh
node packages/cli/scripts/check-framework-dev.mjs "$OUTPUT" "$AVD_SERIAL" "$SIM_UDID" "$IDB_SOCKET"
```

| 입력 | Chrome 159 | Android 37.1 ARM64 AVD | iOS 26.2 ARM64 Simulator |
| --- | --- | --- | --- |
| Vue 3.5.48 | [웹](vue-web.json) | [Android](vue-android.json) | [iOS](vue-ios.json) |
| Svelte 5.63.0 | [웹](svelte-web.json) | [Android](svelte-android.json) | [iOS](svelte-ios.json) |

- 빈 입력 → 73 → 배경색 교체 → 닫히지 않은 div 추가 → 제목을 바꿔 수정 → 스크립트 2행에서 예외 발생 → 원상 복구 순서다. 성공한 빌드는 5세대이며 구문 오류 중에는 두 번째 세대를 유지했다. 실행 예외는 네 번째 세대의 runtime-error 이벤트에서 원본 파일과 2행을 대조했다.
- 웹은 DOM과 페이지 시작 시각, 모바일은 OS 트리와 앱 프로세스 번호를 확인했다. 두 경우 모두 inspect tree에서 입력 노드 번호와 버튼 활성·배경을 읽었다. 색은 RGB 36·79·202에서 5·122·66으로 바뀌었다. 오류 동안 입력값은 유지되고 제목을 바꾼 후에는 새 인스턴스에서 초기화됐다. 모바일의 입력값은 따로 실행한 예제의 OS 관찰값이다. 개발 세션 로그에는 편집 내용을 넣지 않는다.
- 처음 iOS에서 OS가 입력을 반영한 직후 직전 CLI 프레임의 비활성 버튼이 잡혔다. 다음 revision에서 활성 상태까지 확인하도록 [검사](../../../../packages/cli/scripts/check-framework-dev.mjs)를 수정했다. 종료 직후 해당 프로젝트의 활성 세션이 없는지도 검사한다.
- [서버와 원본 위치 검사](../../../../packages/cli/test/framework-dev.test.mjs)는 CLI의 이전 코드 유지와 복구 후 오류 제거도 확인한다. 모바일 오류 화면의 픽셀, 실기기, 코드 변경 중 상태 보존, 요소 선택과 템플릿 표현식 전체의 원본 매핑은 검증 범위 밖이다.

[이전 기록의 검사기 원본](../x16-tools-2026-12-28/README.md)은 별도 보존했다.
