# J02 런타임 타이머와 마이크로태스크 비교

2026-12-27 KST · [비교 계획](../../../../plan/j02-runtime-timers.md) · [계약 0084](../../0084-runtime-tasks.md) · [실행 명령](../../../../spikes/js-compat/README.md#j02-세션-비교)

[동일한 입력](../../../../spikes/js-compat/timers.js)을 Chrome 159와 [R12 고정 V8](../r12-js-compat-2026-12-27/README.md) 두 대상에 전달했다. 모바일은 릴리스 정적 라이브러리를 [실행 프로그램](../../../../spikes/js-compat/session.cc)에 연결해 Rust FFI → 세션 소유 스레드 → C++ → V8 → Rust 문서 경로를 확인했다. R12에서 주입했던 모의 JS 큐는 사용하지 않았다.

| 환경 | 같은 빌드로 측정한 원본 |
| --- | --- |
| Chrome 159 | [1](web-final.txt) · [2](web-second.txt) · [3](web-third.txt) |
| Android API 37 ARM64 AVD | [1](android-final.txt) · [2](android-second.txt) · [3](android-third.txt) |
| iPhone 17 Pro iOS 26.2 ARM64 시뮬레이터 | [1](ios-final.txt) · [2](ios-second.txt) · [3](ios-third.txt) |

- [설치 전](before.log)에는 첫 setTimeout이 없었다. [중간 빌드](empty-before.log)에서는 빈 문자열을 던지면 오류 문구의 길이만 보고 성공으로 처리했다. 실패 여부와 문구를 분리한 후 양쪽 시뮬레이터 모두 빈 예외를 -4로 보고했다.
- 동기 두 기록 뒤 Promise, queueMicrotask, 이어진 Promise가 순서대로 남았다. 첫 타이머의 수신 객체와 추가 인수가 일치했다. 그 안의 마이크로태스크가 다음 타이머보다 앞섰다. 반복 두 번에서 해제됐고 취소한 함수는 관측 구간에 실행되지 않았다.
- 모바일에서 잘못된 입력 4개, 다른 ID 1,024개와 한도 초과, 타이머 안에서 다시 예약한 순서, 마이크로태스크·타이머 예외 뒤 재개, 입력 17 이후 문서 속성 읽기, 반복 무한 루프 취소 -8, 60초 대기를 남긴 종료와 새 세션 생성을 확인했다.
- 동일한 SHA-256의 [R12 버튼](../r12-js-compat-2026-12-27/android.json)은 메모리 호스트에서 0 → 1 → 제거됐다. React의 실제 모바일 화면·터치·프레임 제출과 실기기 동작은 이 검사에 포함하지 않았다.
