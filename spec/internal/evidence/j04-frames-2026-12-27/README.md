# J04 프레임 요청 실행 근거

2026-12-27 · [계획](../../../../plan/j04-frame-requests.md) · [내부 계약](../../0091-frame-requests.md) · [같은 JS 입력](../../../../spikes/js-compat/frames.js) · [산출물 해시](build.txt)

| 환경 | 비교 결과 |
| --- | --- |
| [Chrome 159](chrome.txt) | 세 번 모두 첫 콜백의 예외 한 건, 마이크로태스크가 취소한 콜백 생략, 나머지 콜백과 다음 프레임 순서 일치 |
| [Android API 37 ARM64 에뮬레이터](android.txt) | 실제 Rust 세션과 내장 V8에서 같은 입력 세 번, 보류·취소·1,024개 한도·재생성 확인 |
| [iPhone 17 Pro iOS 26.2 시뮬레이터](ios.txt) | 같은 검사 세 번, Android와 응답 로그 일치 |
| [Android 전용 앱](android-app.txt) · [iOS 전용 앱](ios-app.txt) | 앱마다 같은 프로세스에서 세 번 이탈·복귀, 활성 세대 2·3·4마다 프레임 신호 두 건과 JS 실행 두 번 확인 |

[모바일 세션 검사](../../../../spikes/js-compat/frame-checks.inc)는 신호를 직접 공급한다. [앱 검사](../../../../spikes/js-compat/lifecycle/lifecycle.h)는 화면을 벗어나 보류한 뒤 요청을 등록하고 다시 전면에 오면 이전 활성 세대의 신호를 거부한다. Android와 iOS는 각각 실제 Choreographer와 CADisplayLink를 사용한다. 앱 로그의 frame 행은 프로세스 ID, frame, 세대, 세대 안의 순서, 플랫폼 시각을 나노초로 표현한 ID, 경과 마이크로초, JS 순서·시간 판정 결과다. 첫 신호에서는 첫 요청만 실행되고 안에서 등록한 요청은 다음 신호에서만 실행됐다. 실제 손가락 입력이나 화면 표시 완료를 검증한 결과는 아니다.

[Rust 결과](rust.txt)는 spinon-runtime의 프레임·타이머·버튼·종료·호스트 문서 필터 68개와 spinon-ffi 라이브러리 전체 20개다. 모의 V8을 쓰는 프레임 세션 테스트 세 개는 같은 실행 파일로 [100회 반복](repeat.txt)했다. 작업 잠금 경합, 입력 우선, 대기 신호 교체, 보류와 늦게 온 신호, 종료를 다룬다. 워크스페이스 Clippy와 rustfmt를 확인했다.
