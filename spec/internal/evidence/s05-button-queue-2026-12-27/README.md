# S05.2 버튼 입력 대기열 실행 근거

2026-12-27 · [계획](../../../../plan/s05-button-queue.md) · [내부 계약](../../0087-button-queue.md) · [재현 명령](../../../../spikes/js-compat/README.md#확인된-버튼의-비동기-접수)

## Rust 경계

`cargo test --locked -p spinon-runtime --lib -- session::tests::button session::tests::timers session::shutdown::tests host::document`에서 [62개](runtime.txt)가 통과했다. 같은 실행 파일의 [버튼 테스트 6개를 100회](repeat.txt) 반복해 실패가 없었다. 각 회차는 별도 프로세스다. 모의 V8에서 내부 핸들과 구별되는 외부 키 47을 사용했다. JS 실행을 막은 사이에 앞선 제거 명령을 넣고 클릭을 접수한 경우 대상을 다시 검사해 호출하지 않았다. 잠금 세 곳의 경합, 64개 대기 뒤 거부, 종료 시 응답 회수와 수신자 폐기도 검사했다.

## 내장 V8과 React

[Android API 37 ARM64 에뮬레이터](android.txt)와 [iPhone 17 Pro iOS 26.2 시뮬레이터](ios.txt)에서 동일한 React 번들로 각각 3개 프로세스를 실행했다. 두 로그가 바이트 단위로 일치했다. [시험 코드](../../../../crates/spinon-runtime/examples/confirmed_button/fixtures.rs)는 10×10 CSS px 버튼을 물리 원점 (12, 6), 배율 2 × 1.5에 놓았다. 문서 핸들과 revision은 Rust 세션에서 읽었다.

- 첫 표시 확인 전과 버튼 밖 요청은 거절했다. 세 번째 입력 (27, 21)에서 카운터가 0에서 1로 변했다.
- 교체 전에 선택한 네 번째 입력을 교체 후 접수하자 TargetDetached였다. 다음 화면에서 선택하고 같은 버튼의 처리기를 바꾼 뒤 접수한 입력은 최신 처리기만 호출했다.
- 여섯 번째 입력에서 예외가 발생했다. 일곱 번째 입력은 복구한 처리기를 실행했고 해제 후 여덟 번째 입력은 거절했다. 최종 처리기 호출 순서는 latest, throw, recovered였다.

Android 첫 링크는 NDK 기본 링커에서 V8의 재배치 형식 315를 읽지 못했다. V8을 빌드한 LLVM의 ld.lld를 지정한 뒤 누락된 __clear_cache는 대상 clang이 반환한 builtins 정적 라이브러리로 해결했다. [두 플랫폼의 기본 정적 라이브러리와 전용 실행 파일](artifacts.txt)에서 시험 문자열·심볼 조각 5종의 유무를 확인했다. 0은 없음, 1은 포함이다. 앱 패키지나 배포 빌드의 크기를 비교한 자료가 아니다.

좌표와 표시 확인을 직접 공급했다. 플랫폼이 실제로 표시한 프레임, 터치, 실기기 또는 공개 이벤트 API는 이 결과로 판정할 수 없다.
