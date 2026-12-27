# 실제 앱 창에서 React 카운터 입력과 표시 비교

2026-12-27 KST · [0099](../../0099-counter-app.md) · [시험 도구](../../../../spikes/js-compat/counter-app/) · [실행한 패키지 해시](build.txt)

React 19.2.8의 [같은 컴포넌트](../../../../spikes/js-compat/counter.jsx)를 사용했다. [Headless Chrome 159의 실제 DOM 클릭](web.txt)은 세 번 모두 초기 0, 바깥 0, 버튼 1·2·3이었다. 모바일에서는 Vite 8.3.1로 만든 같은 모바일 번들을 내장 V8과 react-reconciler 0.33.0에 전달했다. Android API 37 ARM64 에뮬레이터의 GLES와 iPhone 17 Pro iOS 26.2 시뮬레이터의 Metal에서 각각 세 번 새로 설치해 실행했다.

| 플랫폼과 로그 | 초기 | 첫 탭 | 두 번째 탭 | 같은 프로세스로 복귀 | 세 번째 탭 |
| --- | --- | --- | --- | --- | --- |
| [Android](android.txt) | [0](android-initial.png) | [1](android-first.png) | [2](android-second.png) | [2](android-resume.png) | [3](android-third.png) |
| [iOS](ios.txt) | [0](ios-initial.png) | [1](ios-first.png) | [2](ios-second.png) | [2](ios-resume.png) | [3](ios-third.png) |

표는 세 번째 실행의 원본 OS 캡처다. 매 실행에서 바깥 탭 직후 두 장까지 일곱 장을 확인했다. 독립 검사기는 sRGB 채널 오차 3 이내에서 버튼 전체·테두리·숫자·더하기·하단 표시 32칸을 검사한다. 여섯 실행에서 42장 통과, 같은 PNG에 숫자·세대·프레임을 하나씩 바꾼 126건 모두 불일치였다. 실행기는 성공한 캡처에 해당하는 확인만 정상 경로로 보내고 잘못된 확인은 별도로 주입한다.

`frame` 뒤는 세대, 프레임, 문서 revision, 표시 revision, 노드, 입력 순번, 숫자, 너비, 높이다. 매번 노드는 1, 두 revision은 1 → 2 → 3 → 3 → 4였다. 확인 전·오래된 확인 뒤의 입력과 누르기 도중 확인된 입력은 2로 거절됐다. 바깥 입력은 1로 끝났고 등록부 순번만 소비했다. 복귀 후 세대 1의 확인은 같은 프레임 번호를 보내도 거절됐다.

첫 Android 캡처는 전체 화면 사용 안내가 어둡게 덮어 검사에 실패했다. 전체 화면 요청을 제거했다. 첫 iOS 실행에서는 바깥 입력을 제외한 순번을 예상한 시험이 실패해 등록부가 부여한 순번 2·3·4로 수정했다. 확인 도중 누른 입력의 경계 검사를 추가한 뒤 양쪽 모두 다시 세 번씩 실행했다. [등록부 30건과 런타임 입력 6건](tests.txt), Rust 서식·전체 Clippy·시험 feature Clippy가 통과했다. [모바일 정적 라이브러리 대조](isolation.txt)에서 시험 심볼 6개와 표식은 시험 빌드에만 있었다.

정해진 버튼 한 개와 격자 숫자를 그렸다. 실제 OS 입력은 adb와 idb로 주입했다. 앱 자체의 표시 콜백, CSS·플랫폼 폰트 조판, 물리 기기, 사용자 입력 지연, 화면 주사 완료는 확인하지 않았다.
