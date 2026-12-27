# X03 · 두 번들러의 단일 앱 검사

[판정 기준](../../../../plan/x03-rspack-cli.md) · [명령과 제한](../../../api/cli.md#번들러-선택) · [플러그인](../../../../packages/cli/src/rspack.mjs) · [산출물 실행기](../../../../packages/cli/scripts/check-counter.mjs)

2026-12-28 KST, [S13](../s13-developer-cli-2026-12-27/README.md)의 Apple Silicon macOS·Node 24.20.0·React 19.2.8에서 Rspack 2.2.7과 Vite 8.3.1을 비교했다. `node verify.mjs`는 보존한 결과와 [S12의 Vite 실행](../s12-preview-2026-12-28/README.md)을 다시 대조한다.

| 대상 | Rspack 개발 로그 | 빌드 기록 | 비개발 Rspack | 비개발 Vite |
| --- | --- | --- | --- | --- |
| Chrome 159 | [로그](dev-web.json) | [시간·크기](profile-web.json) | [결과](rspack-web.json) | [결과](vite-web.json) |
| Android API 37 ARM64 에뮬레이터 | [로그](dev-android.json) | [시간·크기](profile-android.json) | [결과](rspack-android.json) | [결과](vite-android.json) |
| iPhone 17 Pro iOS 26.2 시뮬레이터 | [로그](dev-ios.json) | [시간·크기](profile-ios.json) | [결과](rspack-ios.json) | [결과](vite-ios.json) |

개발 빌드에서 S12 입력 5세대를 반복했다. 콘솔과 예외의 원본 위치, 실패한 빌드의 12 유지, JS 해시가 같은 소스맵 변경, 정상 코드의 8 → 12가 일치했다. [검사 14건](tests.txt)에는 Rspack 세션의 CLI·MCP 대조, 경로·모드 변경, 별도 청크·CSS·누락 모듈 거부, Node 전역 진단이 포함된다. 초기에 소스맵의 호스트 경로에 작업 폴더가 남아 절대 경로를 정규화하고 내부 모듈 이름으로 대체했다.

기본 예제를 CLI build로 각각 만들고 아래처럼 신뢰하는 자체 빌드만 검사한다. 웹은 agent-browser로 별도 세션을 연다. 모바일은 앱을 설치하고 탭 3회 후 제거한다. 기존 앱과 식별자가 같으면 중단한다. 활성 개발 세션이 없는 전용 가상 기기에서 실행한다. iOS는 별도 SPINON_SIM_DEVICE_SET과 해당 기기에 연결한 idb 소켓이 필요하다.

```sh
node packages/cli/scripts/check-counter.mjs "$WEB_OUT"
node packages/cli/scripts/check-counter.mjs "$ANDROID_OUT" "$EMULATOR_ID"
node packages/cli/scripts/check-counter.mjs "$IOS_OUT" "$SIMULATOR_ID" "$IDB_SOCKET"
```

각각 0 → 1 → 2 → 3을 확인했다. 웹은 버튼 본문과 접근성 이름, 모바일은 OS 화면 검사와 앱의 프레임 확인 응답을 사용했다. 검사 후 임시 캡처를 제거하며 로그에는 프레임 정보가 남는다. Rspack 웹 소스맵을 한 바이트 늘린 대조군은 실행 전에 거부됐다. 각각의 모바일 JS와 소스맵은 iOS와 Android 사이에서 동일했다. 네이티브 패키지의 바이트 재현성, 물리 기기, 서명 배포, 성능 순위는 검증 범위 밖이다.
