# 문서 호스트의 새 실행과 실패 검출

0.1.0-draft · [계획](../../../../plan/d06-document-host.md) · [검사 명령](../../../../tools/ci/runtime-document.sh)

2026-12-30 macOS ARM64, Rust 1.100.0, Node 24.20.0, Bun 1.4.2에서 49b76481c의 문서 코드와 임시 사본을 사용했다. 아래 로그는 실행 폴더 이름을 $RUN으로 치환했다. 편집기와 연결하는 Rust 코드의 단위 시험이며 V8, 새 화면이나 실기기를 실행한 결과는 아니다.

| 입력 | Cargo 결과 | 검사 종료값 |
| --- | --- | --- |
| [정상 조회](pass.log) | 73개 통과 | 0 |
| [활성 입력 응답 제거](broken.log) | 72개 통과, 같은 범위에서 포커스만 옮긴 경우의 조회 1개 실패 | 101 |
| [일치하지 않는 필터](empty.log) | 0개 실행, 성공 | 1 |
| [조회만 제외](skip.log) | 72개 통과 | 1 |

1. 임시 사본에 실제 테스트를 컴파일할 때 필요한 HTML 파일 62개가 빠져 있었다. 기존 트리의 해당 자료를 연결한 뒤 아래 검사를 다시 실행했다. 자료 누락으로 인한 컴파일 오류는 표에 포함하지 않았다.
2. [문서 조회](../../../../crates/spinon-runtime/src/host/document/query.rs)의 QUERY_ACTIVE_INPUT에서 bridge.focused_input()에만 .filter(|_| false)를 붙였다. 과거 실행 기록은 건드리지 않았다. [선택 검사](../../../../crates/spinon-runtime/src/host/document/selection_tests.rs)에서 ID 14인 입력을 활성화한 뒤 값이 0으로 나와 실패했다. 원본을 복원하고 바이트가 같은지 확인한 뒤 같은 명령으로 통과했다.
3. 검사 스크립트 사본에서 host::document::를 일치하지 않는 이름으로 바꾸거나 --skip active_input_query_follows_validated_focus_even_without_selection_motion을 더했다. 두 경우 모두 Cargo 자체가 성공해도 후속 검사를 차단했다.
4. [명령 연결 검사](runner.log)는 [임시 명령](../../../../tools/ci/runtime-document.test.mjs)으로 Cargo 출력과 종료값을 대체했다. 기본 증분 설정 0과 명시한 1, 성공·무시·이름 불일치와 실패의 전달을 확인했다. 별도 대상 디렉터리에 CARGO_INCREMENTAL=0으로 실행한 위 Rust 검사 뒤 debug/incremental 아래 파일은 0개였다. 이 측정에는 컴파일한 라이브러리와 실행 파일 크기가 포함되지 않는다.
