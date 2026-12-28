# J08 · 지속 세션의 구간 기록과 조회

2026-12-28 · a35b1a6c8 · 0.1.0-draft

[User Timing](https://www.w3.org/TR/user-timing/)과 [Performance Timeline](https://www.w3.org/TR/performance-timeline/)의 이름·시각·정렬 규칙을 참고한다. 장기 실행 V8의 [세션 시계](../spec/internal/0090-scheduler-clock.md)를 사용한다. 먼저 Chrome 159 새 탭의 performance에서 공통 입력을 실행해 예상값을 고정한다. Android ARM64 AVD와 iOS ARM64 Simulator의 실제 세션으로 같은 입력을 검사한다.

- 같은 이름의 뒤늦은 과거 표시, 시작 시각이 같은 두 표시, mark와 measure의 이름 충돌, 문자열 양끝, 숫자 옵션, duration에서 경계 역산, 음수 구간과 이름별 삭제 및 전체 초기화를 비교한다. 현재 시각은 절대값 대신 두 관측 사이인지 확인한다. 목록은 사용자 기록만 거른다.
- 누락된 표시, 잘못된 옵션 조합, 음수·유한하지 않은 시각, 잘못된 수신자, 조회 사본 변경, 실패 뒤 개수, 세션 교체와 타이머 보류 중의 시간 경과를 확인한다.
- 세션 메모리를 무제한 사용하지 않도록 내부 초안에서는 합쳐서 1,024개, 이름 1,024 UTF-16 코드 단위로 제한한다. detail은 null과 제한된 기본형만 받는다. 한도 초과와 지원하지 않는 형태는 진단하고 기존 기록을 보존한다. PerformanceObserver, 브라우저의 탐색·자원·시스템 절전, 임의 객체 복사와 공개 지원 판정은 포함하지 않는다.

Chrome 159의 [첫 기준](../spec/internal/evidence/j08-user-timing-2026-12-28/initial.json) 29행에서 나중에 넣은 시각 2보다 시각 8인 동명 mark가 구간 시작으로 선택됐다. 음수 duration은 허용됐고 명시한 음수 시작 시각은 거절됐다. 이름을 찾지 못하면 DOMException의 SyntaxError와 code 12였다. 탐색 전용 navigationId는 실행할 때 달라져 공통 비교에서 뺐다. 반환 entry의 공통 필드만 비교한다.

## 객체 detail 추가 비교

React Reconciler 0.33.0의 개발 출력에 detail.devtools를 담는 호출이 있어 기본형 외에 일반 객체와 배열까지 별도 비교한다. 준비된 객체를 mark와 measure에 전달한 직후 원본을 수정해 값과 중복 참조·순환 참조가 바뀌지 않아야 한다. 함수가 포함되면 DataCloneError, 접근자가 던지면 해당 예외를 그대로 전달한다. 모바일은 입력 필드 128개, 문자열과 키 합계 4,096 코드 단위, 배열 길이 128개, 깊이 32로 제한한다. 특수 내장 객체와 프로토타입 보존은 범위 밖이다.
