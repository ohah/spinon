# U07 · 측정한 행과 폐기한 콜백의 판정 시점

2026-12-29 · 0.1.0-draft · [변경 전 계획](../../../../plan/u07-row-scheduler.md) · [목록 검사](../../../../packages/react/test/document.test.mjs) · [기존 OS 관찰](../u07-measured-2026-12-28/README.md)

## 최초 실패

macOS ARM64, Node 24.20.0, React 19.2.8, react-reconciler 0.33.0, scheduler 0.27.0에서 [앱 일괄 검사 변경](https://github.com/ohah/spinon/commit/b1fd67eed8b9e2163b6c2471456d7d3b24237706)을 검증했다. 일반 모드 288개가 통과한 직후 프로덕션 모드에서 행 높이 변경으로 버튼이 3개에서 2개가 되는 검사가 실패했다. 30ms 대기 뒤에도 3개였다. 같은 코드 재실행에서는 일반 288개와 프로덕션 69개가 통과했다. 첫 실패 당시의 스케줄러 실행 순서는 기록되지 않았다.

## 순서를 제어한 재현

[지연 스크립트](delay.mjs)는 이 명령의 Node 프로세스에서만 scheduler 0.27.0의 performWorkUntilDeadline 시작을 80ms 미룬다. 일반 타이머와 앱 코드는 수정하지 않는다. 지연한 작업이 실제로 실행되었는지 확인하고 해당 함수가 호출되지 않으면 검사를 실패시킨다.

```sh
d=spec/internal/evidence/u07-row-scheduler-2026-12-29
for mode in development production
do
  NODE_ENV=$mode node --import "./$d/delay.mjs" --test --test-name-pattern='측정 중 앞뒤' packages/react/test/document.test.mjs
done
```

- 변경 전 두 모드에서 모두 버튼 수가 3개로 관찰되어 실패했다. 등록과 실행은 프로세스가 끝날 때 두 건씩이었다. 고정 대기 시간이 상태 변경의 완료를 보증하지 못하는 순서를 재현했다. 최초 실패의 원인이나 자연 발생 빈도는 단정하지 않는다.
- 변경 뒤에는 상태 갱신 등록을 위한 마이크로태스크를 지나 같은 스케줄러의 낮은 우선순위 작업이 실행될 때까지 기다린다. 두 모드 모두 지연된 작업 다섯 건이 실행되고 대상 버튼 수와 새 관찰자, 대상의 정체성과 순서가 일치했다. 같은 방식으로 이전 키와 해제 뒤의 늦은 응답이 추가 묶음을 만들지 않는지 확인한다.
- 별도의 복사본에서 행 높이 적용을 생략하면 두 모드 모두 3개와 2개의 차이를 잡았다. 종료 시 대상 목록을 비우지 않으면 두 모드 모두 묶음 수가 6개에서 8개로 늘어 실패했다. 일반 조건에서는 React 검사 30개를 모드마다 여섯 차례 통과했다.

문서 호스트와 ResizeObserver 입력을 흉내 내고 실제 React 렌더러와 스케줄러를 쓴다. 제품의 스케줄러나 갱신 정책은 변경하지 않았다. OS 표시 완료와 실기기 시간은 판정하지 않는다.
