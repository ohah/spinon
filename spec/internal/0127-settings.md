# 0127 · 앱 설정 저장과 결과 전달

**0.1.0-draft** · J09 · [사전 비교](../../plan/j09-settings.md) · [API·오류·용량](../api/settings.md) · [실행 근거](evidence/j09-settings-2026-12-28/README.md)

- [공통 JS](../../native/v8/src/spinon_settings_facade.inc)는 올바른 문자열, UTF-8 길이, 대기 수와 번호를 확인한다. 제출 입력은 양의 32비트 번호와 [연산, 사용자, 키, 값] 네 문자열의 JSON이다. 사용하지 않는 인수는 빈 문자열이다. 응답은 같은 번호와 [오류 이름 또는 빈 문자열, 문자열 또는 null]이다.
- [웹](../../packages/cli/src/settings.mjs)은 선택한 앱의 HTML에 같은 함수를 설치한다. 출처별 spinon-settings-이름 데이터베이스 1의 settings 객체 저장소에서 키 1에 행 배열을 기록한다. 읽기·검증·변경은 호출당 한 트랜잭션이다. 완료 신호 뒤에만 성공을 알린다.
- [모바일 생성 함수](../../crates/spinon-ffi/src/runtime_gpu/ffi/settings.rs)는 settings-host 기능에서만 제공한다. HTML 입력과 출력 버퍼는 지정한 길이만큼 유효해야 한다. 네이티브 호스트가 신뢰한 앱 전용 절대 경로와 storageId, 선택한 origin은 호출 동안 유효한 NUL 종료 UTF-8이다. 실패하면 null을 반환하고 성공한 호스트는 host_free로 한 번 해제한다. origin이 null이면 전송 기능을 켜지 않는다.
- [V8 연결](../../native/v8/src/spinon_settings.inc) 시 submit과 user는 런타임 해제까지 유지한다. 세션 소유 스레드가 submit을 호출하며 [작업 스레드](../../crates/spinon-runtime/src/session/settings.rs)에는 원본의 복사본만 보낸다. 제출 성공은 0이다. 큐 포화·잘못된 인수는 음수다. 요청·응답 버퍼는 각각 해당 호출 동안 유효하고 JSON 이스케이프를 포함해 409,600바이트까지 받는다.
- 작업 스레드는 V8에 진입하지 않는다. [가중 순환](0006-js-task-scheduler.md#가중-순환-세션)에서는 일반 등급에서 응답을 처리한다. 기본 세션은 소유 스레드가 입력을 우선한 뒤 네트워크 결과, 설정 결과, 프레임과 일반 작업의 준비 시각을 대조한다. 일시 정지 중 작업이 끝나도 JS 전달은 재개 때까지 보류한다. 종료 뒤 콜백을 호출하지 않는다. 처리 중인 쓰기는 완료될 수 있으나 미처리 작업의 보존을 보장하지 않는다.
- [모바일 파일](../../crates/spinon-runtime/src/session/settings/store.rs)은 spinon-settings-이름.json이다. [정수 1, [사용자, 키, 값]의 배열]을 사용한다. .lock 파일을 작업 동안 잠그고 같은 디렉터리의 .new에 기록과 동기화를 마친 뒤 이름을 바꾼다. 중단된 임시 파일은 다음 쓰기 때 정리한다. 경로를 앱의 키·값과 결합하지 않는다. 권한과 파일 형식은 앱이 소유한 디렉터리를 전제로 한다. 전원 차단 내구성, 변조 방지나 암호화, 운영 키 관리는 제공하지 않는다.
