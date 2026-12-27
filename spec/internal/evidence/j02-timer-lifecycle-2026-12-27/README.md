# J02 모바일 타이머 보류와 재개 실행 근거

2026-12-27 · [계획](../../../../plan/j02-timer-lifecycle.md) · [내부 계약](../../0089-timer-lifecycle.md) · [재현 명령](../../../../spikes/js-compat/README.md#모바일-앱의-타이머-보류와-재개)

## 운영체제가 전환한 시험 앱

| 환경 | 첫 설치 | 보류 호출 제거 | 정상 앱 재설치 |
| --- | --- | --- | --- |
| Android API 37 ARM64 에뮬레이터 | [PID 5337](android-1.txt) | [PID 5755](android-control.txt) | [PID 5877](android-3.txt) |
| iPhone 17 Pro iOS 26.2 시뮬레이터 | [PID 21747](ios-1.txt) | [PID 29433](ios-control.txt) | [PID 31039](ios-3.txt) |

각 정상 설치에서 같은 프로세스로 세 번씩 이탈·복귀했다. [실행기](../../../../spikes/js-compat/lifecycle/run.py)는 Android에서 홈으로 이동하고 iOS에서 설정을 열었다. 앱 복귀 전에 보류 적용 기록을 확인했다. 직렬 작업자가 [세션의 JS 카운터](../../../../spikes/js-compat/lifecycle/lifecycle.h)와 전환 횟수가 같음을 매번 검사했다. 두 타이머를 등록한 직후와 복귀 직전에는 증가하지 않았다. 타이머 하나를 해제하고 재개한 뒤 누적값은 1, 2, 3이었다.

[빌드 산출물 해시](sha256.txt)의 lifecycle-1은 정상 빌드다. 대조군 lifecycle-2는 같은 시험 앱 소스 복사본에서 `spinon_runtime_session_set_timers_paused(session_.get(), 1)` 한 곳을 0으로 바꿔 다시 빌드했다. 두 플랫폼 모두 첫 이탈에서 예상한 held 대신 error-pause가 발생했다. 각 실패의 실제 응답과 기대값을 보존했다. 리디렉션한 빌드 디렉터리와 별도 임시 서명은 앱 동작에 사용하지 않는다.

## 세션과 Rust

각각 세 번 실행한 [Android 세션](android-session.txt)과 [iOS 세션](ios-session.txt)에서도 보류 중 마이크로태스크, 만료 뒤 해제, 단발·반복 첫 호출과 그 안의 마이크로태스크, 재보류 상태의 종료와 새 세션 초기화를 확인했다. 같은 실행 파일에서 React, 콘솔·거절 진단, 오류 복구도 통과했다.

[Rust 타이머 테스트와 합계](runtime.txt)의 런타임 99개는 `cargo test --locked -p spinon-runtime --lib -- session::tests::button session::tests::timers session::shutdown::tests host::document tests::runtime`의 필터다. FFI 20개는 `cargo test --locked -p spinon-ffi --lib` 전체다. 실행 중 타이머의 취소와 새 명령 없는 재개는 모의 V8과 실제 Rust 작업자로 검사했다.

두 앱은 전용 시험 패키지다. 기존 기본 앱의 모든 세션에 이 정책을 자동 적용하지 않았다. 운영체제가 프로세스 실행 자체를 중단했다는 판정, 강제 종료·기기 절전·실기기와 공개 지원 판정은 제외한다.
