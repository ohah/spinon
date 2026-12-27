# Vite 개발·프로덕션 빌드로 실행한 카운터

2026-12-27 KST · [실행 계약](../../0101-counter-build.md) · [스크립트와 재현 절차](../../../../spikes/js-compat/counter-app/README.md)

Node 24.20, Vite 8.3.1, React 19.2.8, react-reconciler 0.33.0을 사용했다. 모바일은 모드별로 스크립트 한 개를 두 앱에 공통으로 넣었다. 기존 production 모바일 스크립트 및 C++ 포함 파일과 바이트 단위로 일치했다. 작업 디렉터리에 따라 Vite의 경로 주석이 달라지던 문제는 빌드 기준 경로를 통일해 해결했다. [JS 검사 18건](node-tests.txt)에 두 모드의 재생성·대상 분리·해시 대조·기존 경로 거부·미지원 모드 거부가 포함된다.

| 모드 | Chrome 159 | Android API 37 ARM64 에뮬레이터 | iPhone 17 Pro iOS 26.2 시뮬레이터 |
| --- | --- | --- | --- |
| [development](dev.json) · [해시](dev-build.txt) | [DOM과 이름 3회](dev-web.txt) | [실행](dev-android.txt) · [화면](dev-android.png) | [실행](dev-ios.txt) · [화면](dev-ios.png) |
| [production](prod.json) · [해시](prod-build.txt) | [DOM과 이름 3회](prod-web.txt) | [실행](prod-android.txt) · [화면](prod-android.png) | [실행](prod-ios.txt) · [화면](prod-ios.png) |

모드별로 각 가상 기기에 한 번 설치했다. 매 실행에서 다섯 프레임의 내장 V8 DOM 읽기와 Rust 문서가 일치했고 7장의 OS 화면에서 숫자·프레임 표식·버튼 픽셀을 대조했다. Android의 마지막 증가에는 별도 검사 앱의 접근성 클릭, iOS에서는 터치가 쓰였다. [기본·시험용 라이브러리 비교](isolation.txt)에서 시험 FFI 6개와 고정 표식은 시험 빌드에만 있었다.

개발 모드의 첫 모바일 실행에서는 양쪽 모두 시작 실패였다. [실패 로그](dev-failure.txt)의 첫 줄은 같은 JS를 내장 V8 실행기에 넣어 얻은 오류다. 뒤의 두 줄은 각각 Android와 iOS 시험 앱의 첫 표면 요청 결과다. React 개발 모드가 호출하는 이벤트 시각·종류와 스케줄러 함수를 채웠다. 기준은 설치한 react-dom 19.2.8의 react-dom-client.development.js에서 현재 이벤트가 없을 때의 resolveEventTimeStamp와 resolveEventType이다. 수정 후 [개발](dev-both-queue.txt)과 [프로덕션](prod-both-queue.txt) 각각에서 별도 큐 실행기의 두 플랫폼 출력도 일치했다. 처리기 교체, 예외 후 복구, 분리된 대상 거절을 확인했다.

일반 앱의 GPU 경로와 실기기 동작, 정식 제품 개발 도구는 확인하지 않았다.
