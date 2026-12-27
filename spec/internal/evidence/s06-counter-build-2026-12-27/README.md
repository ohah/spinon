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

## S08 · 저장한 캡처와 실행 순서 재검사

[판정 기준](../../../../plan/s08-counter-replay.md) · [검사 구현](../../../../spikes/js-compat/counter-app/replay.py) · [재검사 출력](replay.txt)

세 번째 증가 화면 외에 초기·바깥·첫 번째 증가·두 번째 증가·복귀·마지막 바깥 입력의 원본 PNG도 함께 보관한다. 파일 이름 앞에는 dev 또는 prod와 android 또는 ios를 붙인다. 두 번째 증가와 복귀 때 표시 본문은 모두 2이고 세대·프레임은 각각 (1, 3)과 (2, 4)다.

```sh
python3 -I -S spikes/js-compat/counter-app/replay.py
```

macOS에서 두 모드의 Vite 산출물과 OS 캡처 검사기를 각각 새로 만들어 검사했다. 6개 스크립트·포함 파일과 두 모듈 보고서가 일치했다. 웹 로그 6회, 모바일 로그 4회, 저장된 모바일 화면 28장이 통과했다. 스크립트 바이트 변경 6건, 웹 이름 변경 6건, 모바일의 PID·프레임 순서·접근성 영역 변경 12건과 복귀 화면의 세대·프레임 오인 12건은 모두 거절했다.

이 결과는 고정한 현 버전의 자료를 다시 비교한 것이다. 사용자 입력과 가상 기기 실행을 반복한 횟수에 포함하지 않는다. 현재 자료와 연결한 빌드의 바이트가 바뀌면 새 검증 자료가 필요하다. 앱 서명이나 기기별 바이너리 재현성을 판정하지 않는다.
