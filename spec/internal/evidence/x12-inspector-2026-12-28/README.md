# X12 · 모바일 V8 Inspector

2026-12-28 · 0.1.0-draft · [비교 계획](../../../../plan/x12-inspector.md) · [사용법과 한계](../../../api/cli.md#모바일-v8-inspector)

## 실행

Node 24.20.0, Bun 1.4.2, React 19.2.8, V8 [고정 리비전](../../../../tools/v8/v8-revision.txt), Android ARM64 API 37 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 같은 [문서 앱](../../../../packages/cli/scripts/inspector/App.jsx)을 실행했다. 연결용 ws는 8.23.4다.

| 번들러 | Android | iOS | 원본 3행 중단점의 생성 좌표 |
|---|---|---|---|
| Vite 8.3.1 | [기록](vite-android.json) | [기록](vite-ios.json) | 982, 2 |
| Rspack 2.2.7 | [기록](rspack-android.json) | [기록](rspack-ios.json) | 21833, 4 |

1. 예제 폴더를 임시 폴더로 복사해 개발 명령에 `--inspector --json`을 지정했다. 표준 출력은 소유자만 읽는 전용 파일로 저장했다. [검사기](../../../../packages/cli/scripts/check-inspector.mjs)는 그 파일을 표준 입력으로 받는다. 첫 실행은 인자 없이 CDP로 직접 조사했다. 생성 좌표는 0부터 센다. 원본은 1부터 센다. 앱 실행 전의 주석 행을 보정한 인라인 맵, V8의 실행 가능 위치, 실제 중단 프레임을 비교했다.
2. 41을 전달해 spinonProbe 프레임에서 지역 변수 answer가 42인지 확인했다. 계속 실행한 뒤 반환값과 한글·이모지 로그를 확인했다. spinonLoad를 부르며 CPU 프로필을 네 번 연속 수집했다. 다음 중단 중 클라이언트를 종료하고 다시 접속해 중단 뒤에 쓰는 문자열을 읽었다.
3. 임시 프로필의 Chrome 159.0.8154.113을 headless로 실행하고 위 검사기에 해당 Chrome의 로컬 디버그 포트 번호 하나를 전달했다. 실제 내장 DevTools의 js_app을 열어 프런트엔드의 소스맵, DebuggerModel의 선택 프레임과 지역 변수, 계속 실행, 콘솔 화면 문자열, CPU 프로필 노드와 표본을 검사했다. 프런트엔드 자동화에 Chrome 내부 모듈을 썼다. 마우스로 각 메뉴를 누르는 검사는 하지 않았다.
4. 접속 후 전역 sentinel에 876을 쓰고 App.css의 200px을 210px로 변경했다. style-update 뒤 같은 연결에서 876이 남았다. App.jsx의 value + 1을 value + 2로 바꿨다. 이전 연결 종료와 주소 거부를 확인했다. 새 주소에서 sentinel은 undefined이며 41의 결과는 43이었다. CLI logs에는 연결 주소와 원문 인수가 없었다. 기록에는 실행기 출력과 필요한 개발 이벤트 필드만 담았다. mapMs는 이 실행의 연결 시작부터 Debugger.enable 응답까지의 관찰값이다.

## 실패와 재검사

- iOS의 첫 4초 검사에서는 원본 맵 수신 전에 연결을 닫았다. 15초 대기에서는 Runtime 활성화 후 약 4.02초에 1,573,437자의 맵 주소를 받았다. 로컬 스트림 기본 송신 버퍼는 8,192바이트였다. Simulator 송신 버퍼를 256 KiB로 요청하고, 남은 출력이 있으면 다음 처리 간격을 16ms에서 2ms로 줄였다. 최종 두 iOS 실행의 mapMs는 각각 82와 70이었다. 성능 보장값은 아니다.
- Android에서 [첫 프런트엔드 실패](before.txt)가 있었다. 직접 프로필에서는 spinonLoad가 있었으나 후속 호출에서 익명 프레임과 now만 보였다. 함수를 새로 생성하면 첫 호출에 이름이 다시 나타나고 후속 두 번에는 빠졌다. 고정 V8의 src/logging/log.cc의 EnumerateCompiledFunctions는 피드백 벡터에만 있는 최적화 코드의 누락 가능성을 밝힌다. 원인을 그 경로로 단정하지 않는다. Android Inspector에서만 `--no-use-osr`을 적용한 뒤 같은 함수가 직접 프로필 16건 및 프런트엔드 4건에서 모두 식별됐다.
- 개발 진단은 App.jsx 3행, 인수 2개로 유지됐다. [경계 검사](../../../../packages/cli/test/inspector.test.mjs)는 경로·Host·Origin·중복·바이너리·잘못된 JSON·과대 요청 거부, 분할 수신, 초기화, 빌드 조합과 해시를 검사한다.
- [빌드 대조](artifacts.json)는 외부 환경 변수 SPINON_CLI_INSPECTOR에 1을 주고도 CLI 인자가 없을 때 dev와 비개발 네 앱에서 소켓 경로 표식이 빠지는지 확인했다. 양성 네 앱에서만 Android의 .cdp·루프 플래그, iOS의 .socket·임시 경로 접두사가 발견됐다. Android의 APK 내부 arm64-v8a 라이브러리는 심볼이 제거돼 문자열을 비교했고 aapt dump permissions로 인터넷 권한이 없음을 확인했다. iOS 실행 파일은 LLVM 23 nm으로 spinon_preview::Inspector 심볼도 비교했다. V8 라이브러리 전체에서 Inspector 관련 코드가 제거됐다는 뜻은 아니다.
- 통신은 신뢰하는 개발자 전용이다. 물리 기기, 시작 전 중단, 장시간 프로파일링·무한 실행 종료, 배포 패키지는 검사하지 않았다.
