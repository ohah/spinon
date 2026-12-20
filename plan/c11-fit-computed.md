# C11.4 Root HTML fit-content 계산값 검사

[내부 계약 0059](../spec/internal/0059-c11-grid-layout.md)의 계산식 상한과 암시적 행 제한을 검사한다. 기존 거부 검사는 제한 지원 이전의 기대를 사용한다. [Chrome 159 Typed OM](../spec/internal/evidence/c11-fit-computed-2026-12-20.json)은 800×600, DPR 1이며 각 행은 선언, 명시 열·행, 암시 행·열의 문자열 순서다.

- `fit-content(calc(10px + 5%))`의 정규화된 합은 0.05 비율과 10px 길이를 보존한다. 열과 행을 바꿔도 다른 축의 20px가 바뀌면 안 된다. 지원 밖인 복합 함수 상한은 해당 축과 노드를 포함해 거부한다.
- `grid-auto-rows:fit-content(20px)`는 계산값 목록을 보존하며, 암시적 열은 같은 프로필에서 지원하지 않는다. 새 배치나 페인트 동작은 추가하지 않는다.
