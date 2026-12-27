# 로컬 CLI의 프로젝트 생성·실행·조회

2026-12-27 23:59 KST 실행 · [사전 기준](../../../../plan/s13-developer-cli.md) · [사용법과 결과 형식](../../../api/cli.md) · [테스트](tests.txt) · [도구 진단](doctor.json)

Apple Silicon macOS, Node 24.20.0, Vite 8.3.1, React 19.2.8로 진행했다. [세 대상의 검사 결과](verified.txt)는 create가 만든 App.jsx를 사용한 실제 실행이다. 웹은 agent-browser로 접근성 참조를 새로 읽어 클릭했다. Android는 adb의 입력, iOS는 idb의 탭을 사용했다. 모바일은 매 프레임을 OS 캡처로 대조한 뒤 승인했다.

| 대상 | 개발 실행 | 마지막 화면 | production 모드의 별도 빌드 |
| --- | --- | --- | --- |
| Chrome 159 | [DOM](web.txt) | [105](web.png) | [웹](build-web.txt) |
| Android API 37 ARM64 에뮬레이터 | [실행](android.txt) | [105](android.png) | [APK와 JS](build-android.txt) |
| iPhone 17 Pro iOS 26.2 시뮬레이터 | [실행](ios.txt) | [105](ios.png) | [시뮬레이터 앱과 JS](build-ios.txt) |

1. 초기값 0에서 1로 변경했다. 소스를 저장해 초기값을 8, 증가량을 4로 바꿨다. 두 모바일의 프로세스가 교체됐고 세 대상의 새 시작값은 8, 클릭 후 12였다.
2. JSX 종료 태그를 div로 바꾸자 세 대상 모두 App.jsx 5행 61열을 보고했고 기존 화면 12와 revision 4가 유지됐다.
3. 올바른 태그로 복구하면서 초기값을 98, 증가량을 7로 바꿨다. 98에서 105로 증가했다. inspect node 1은 최신 revision 6의 숫자를 반환했고 이전 revision 4는 종료 코드 8로 거절했다. profile에서 확인한 빌드는 대상마다 세 건이다.
4. 별도 build 명령의 Android와 iOS JS 및 소스맵은 각각 바이트 단위로 같았다. 개발 모드 앱으로 입력을 검사했다. production JS를 포함한 앱의 서명과 설치 대상 식별자는 빌드마다 다르다. [기본·시험 빌드에서 FFI 포함 여부](isolated.txt)도 확인했다.

첫 Android 리로드에서는 exec-in과 tee 조합이 650854바이트 중 20480바이트만 복사하고 성공을 반환했다. 같은 소스를 shell -T로 전달해 전체 해시가 일치함을 확인하고 작업자 종료와 SHA-256 확인 후에만 파일을 교체하도록 변경했다. 첫 빌드 비교에서는 Vite 출력에 현재 경로가 들어갔다. Rolldown의 모듈 경로 주석을 꺼서 다른 경로에서도 같은 JS를 생성했다.

이 결과는 로컬 개발 도구의 한 버튼 예제 실행이다. 실기기, 스토어 배포, 일반 DOM·CSS 지원, 상태 보존 HMR, 앱 콘솔 본문, Inspector나 GPU 지연은 검사하지 않았다.
