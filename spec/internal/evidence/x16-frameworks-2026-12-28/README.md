# SC-HTML-001 · Vue와 Svelte의 GPU 앱

2026-12-28 11:14 KST · [계획](../../../../plan/x16-frameworks.md) · [명령](../../../api/cli.md#vue와-svelte-프로젝트) · [입력과 결과의 해시](matrix.json)

[생성부터 설치·입력·제거까지](../../../../packages/cli/scripts/check-frameworks.mjs) Vite 8.3.1, Vue 3.5.48, Svelte 5.63.0으로 각 플랫폼의 프로덕션 앱을 만들었다. [결과](builds.txt)는 여섯 조합 모두 초기 비활성, 73 입력과 저장 활성화, 참가자 한 명 저장, 재탭 후 저장 1회 유지, 링크로 초기화 순서를 통과했다. React 비교의 [같은 다섯 단계](../x16-html-matrix-2026-12-28/README.md)를 사용했다.

| 실행 환경 | Vue | Svelte |
| --- | --- | --- |
| Headless Chrome 159 | [결과](vue/web-vite/result.json) · [화면](vue/web-vite/saved.png) | [결과](svelte/web-vite/result.json) · [화면](svelte/web-vite/saved.png) |
| Android ARM64 API 37.1 AVD | [결과](vue/android-vite/result.json) · [화면](vue/android-vite/saved.png) | [결과](svelte/android-vite/result.json) · [화면](svelte/android-vite/saved.png) |
| iPhone 17 Pro iOS 26.2 Simulator | [결과](vue/ios-vite/result.json) · [화면](vue/ios-vite/saved.png) | [결과](svelte/ios-vite/result.json) · [화면](svelte/ios-vite/saved.png) |

- [검사기](../../../../packages/cli/scripts/check-record.mjs)가 앱 JS·소스맵·HTML의 바이트와 컴포넌트 원문·CSS·PNG를 확인했다. 모바일의 실제 입력·탭과 OS 트리, 웹의 입력·클릭과 DOM을 사용했다. iOS의 목록 행은 해당 목록 중앙 좌표에서 추가로 조회했다. 화면 읽기 프로그램 사용과 실기기 검증은 남았다.
- [픽셀 비교](pixels.txt)는 플랫폼별로 같은 단계의 두 프레임워크를 대조한다. 최종 실행에서 Chrome과 iOS의 전체 화면이 각각 일치했다. Android 차이는 상단 상태 표시줄의 y=21~52 안에 있었다. 첫 실행에서는 두 모바일 입력 직후 커서 영역도 달랐다. 화면 캡처 시점마다 커서와 상태 표시줄이 달라질 수 있다. 웹의 상위 div 문자열에 공백 차이가 있었다. 모바일 트리에서는 단계별 이름·역할·값·배치가 같았다.
- [JS 검사 발췌](tests.txt)는 127건과 프로덕션 34건이다. 소스맵에 임시 작업 폴더가 들어가는 문제와 플러그인이 내장 모듈 오류 코드를 덮는 문제를 수정했다. 마지막 오류 코드 보완은 잘못된 입력 경로에서만 사용하며 [CLI 회귀 검사](../../../../packages/cli/test/cli.test.mjs)에서 재검증했다.

## 재현

전용 Android 및 iOS 가상 기기와 해당 Simulator의 idb 소켓을 사용한다. 첫 명령은 새 경로에 프로젝트와 앱을 만들고, 뒤 명령은 보존한 파일을 다시 확인한다.

```sh
node packages/cli/scripts/check-frameworks.mjs "$OUT" "$SERIAL" "$UDID" "$SOCKET"
d=spec/internal/evidence/x16-frameworks-2026-12-28
node packages/cli/scripts/check-frameworks.mjs "$d" --verify
xcrun swift "$d/compare.swift" "$d"
```
