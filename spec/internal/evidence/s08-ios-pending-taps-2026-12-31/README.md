# S08 · iOS에서 이미 끝난 접촉과 대기 중인 탭

2026-12-31 KST · 0.1.0-draft · [비교 계획](../../../../plan/s08-ios-pending-taps.md) · [동작 계약](../../0144-button-click.md#ios에서-보류한-탭과-추가-종료) · [검사기](../../../../packages/cli/scripts/burst/ios-pending/verify.mjs)

## 정상 탭을 잃는 경우

iOS 26.2 Simulator ARM64에서 [버튼 앱](../../../../packages/cli/scripts/burst/App.jsx)의 A는 JS에서 260ms 동안 처리한다. idb로 AB를 보낸 뒤 별도로 ABCD를 보냈다. ABCD의 B·C·D는 A의 응답이 오기 전에 각각 종료됐다. [시험용 뷰](../../../../packages/cli/scripts/burst/ios-pending/PendingView.inc)가 B·C·D의 종료 처리 직후 같은 인식기로 동일한 종료를 한 번 더 전달했다. 이 세 신호만 인위적으로 중복시켰다.

| 누적 결과 | [수정 전 Vite](before/queue/run.json) | [수정 후 Vite](vite/queue/run.json) | [수정 후 Rspack](rspack/queue/run.json) |
| --- | --- | --- | --- |
| 일반 AB 후 | AB | AB | AB |
| ABCD와 중복 종료 후 | [ABA](before/queue/duplicates.png) | [ABABCD](vite/queue/duplicates.png) | [ABABCD](rspack/queue/duplicates.png) |
| 이후 새 D 후 | ABAD | ABABCDD | ABABCDD |
| 입력 시도 / 거절 | 10 / 3 | 10 / 3 | 10 / 3 |
| 보류 / 꺼내 검사 / 폐기 | 4 / 1 / 3 | 4 / 4 / 0 | 4 / 4 / 0 |
| 최대 대기 수 | 1 | 3 | 3 |

수정 전에는 정상 종료를 처리한 직후 누르기 표시가 없어서 추가 종료를 거절할 때 대기를 비웠다. 기록에서 중복 처리 직전 대기 수가 1이고 직후 0이다. 세 번 모두 같은 결과였다. 시간 만료·용량 초과·오래된 순번 및 버튼 재검사 거절은 없었다. 수정 뒤 대기 수는 추가 종료 전후 모두 각각 1, 2, 3이다. 이전에 완료한 탭이 있더라도 접촉 없는 추가 종료는 거절만 한다. 새로 누른 접촉이 유효하지 않을 때의 폐기는 그대로 둔다.

## UIKit에서 취소와 이동이 발생한 경우

[수정 전](before/cancel/run.json), [Vite](vite/cancel/run.json), [Rspack](rspack/cancel/run.json) 모두 AB 직후 C를 길게 누르면 UIKit이 취소를 전달했고 그 순간 B가 폐기됐다. 다시 AB 직후 C에서 위로 이동하면 pan 시작에서 B가 폐기됐다. 뒤따른 취소는 같은 탭을 다시 세지 않았다. 각 취소 후 종료 신호를 두 번 추가했으나 모두 거절했다. 세 단계의 결과 문구는 A, AA, AAD였다. 두 동작 모두 보류한 B를 실행하지 않았으며 새 D를 한 번 전달했다.

- 각 단계의 `gesture.events`에는 이름과 처리 전후 상태가 있다. 상태 배열은 표시한 제어 순번, 누르기 시작 순번, 접촉 유효 여부, 대기 수, 시도·보류·폐기·거절 누적 횟수 순서다. 입력 출처가 UIKit인 `tap`과 추가로 호출한 `duplicate`, 취소 뒤 추가한 `late`를 구분했다.
- 앱 여섯 개에서 24단계의 프로세스, 버튼 좌표와 노드, 시도·선택·호출, GPU 제출과 세션이 관찰한 장면을 비교했다. 같은 묶음의 탭은 시작 순번이 같고 전달 전 제어 순번은 차례로 바뀐다. 세션 로그가 중간 제출을 놓칠 수 있으므로 표면의 `trace`에서 모든 선택과 복원 제출을 검사했다.
- 화면은 1206×2622px다. 시각 표시줄을 제외한 210행부터 1950행 직전까지 결과 문구와 버튼 일곱 개의 픽셀을 대조했다. 같은 문구는 일치했고 서로 다른 아홉 문구의 화면은 모두 달랐다.

## 기존 교체 시험에서 서로 다른 제출 수

[기존 실행기](../../../../packages/cli/scripts/burst/pressure.mjs)로 [Vite 취소](vite/original-cancel/run.json), [Rspack 취소](rspack/original-cancel/run.json), [Vite 이동](vite/original-pan/run.json), [Rspack 이동](rspack/original-pan/run.json)과 [같은 이동 재실행](rspack/repeat-pan/run.json)을 별도로 수집했다. 각 다섯 단계에서 처음 선택한 버튼은 12, 타이머 교체 뒤의 버튼은 14였다. 처음 두 탭은 한 번씩 호출됐다. 마지막은 처리기를 제거한 뒤의 선택이어서 호출 수가 그대로였다.

첫 Rspack 이동의 총 제출 수는 6이었다. 나머지 네 앱은 8이었다. 첫 탭 직후 확인한 장면은 제출 2 또는 4로 달랐지만 문서 번호는 4, 스타일 번호는 2로 같았다. 총 8회를 기대했던 초기 검사기의 실패 원본과 재실행을 함께 남겼다. [비교기](../../../../packages/cli/scripts/burst/replace/verify.mjs)는 모든 입력의 제출과 제어 순번, 다음 선택의 대상 및 변경된 문서를 검사한다. 해당 실행마다 실제 제출 번호를 고정하고 기존 수집본은 이전 기준을 유지했다. 다섯 실행에 대한 변조 82건을 거절했다.

[눌림 표시](../../../../crates/spinon-runtime/src/host/document/tap.rs)의 만료는 150ms, [시험 앱의 교체](../../../../packages/cli/scripts/burst/replace/App.jsx)는 230ms로 예약하지만 타이머마다 별도 제출을 보장하지 않는다. 실제 타이머 실행 시각, 제출 수가 달라진 정확한 원인, 물리 패널의 표시 시각, 시스템의 중복 종료 빈도와 실기기 입력은 여기서 판정하지 않는다.

## 재현과 실행 파일 분리

저장소 루트에서 전용 Simulator와 idb 연결, 새 결과 디렉터리를 사용한다. 수정 전은 `83876390d`의 `packages/cli/native/ios.mm`에 같은 시험 코드를 연결한 Vite다. 비교기는 이전 두 기록에만 해당 파일의 당시 지문을 사용한다. 환경 변수 `SPINON_SIM_DEVICE_SET`은 전용 세트를, `IDB_SOCKET`은 그 기기에 연결된 소켓을 가리킨다.

```sh
for b in vite rspack; do
  for suite in queue cancel; do
    node packages/cli/scripts/burst/ios-pending/capture.mjs "$out/$b-$suite" "$sim" "$b" "$suite" "$IDB_SOCKET"
  done
  for p in cancel pan; do
    node packages/cli/scripts/burst/pressure.mjs "$out/$b-original-$p" "$sim" "$b" "$p" "$IDB_SOCKET"
  done
done
node packages/cli/scripts/burst/pressure.mjs "$out/rspack-repeat-pan" "$sim" rspack pan "$IDB_SOCKET"
node packages/cli/scripts/burst/ios-pending/isolation.mjs "$out/builds"
node packages/cli/scripts/burst/ios-pending/verify.mjs spec/internal/evidence/s08-ios-pending-taps-2026-12-31
```

[별도 빌드](../../../../packages/cli/scripts/burst/ios-pending/isolation.mjs)의 네 서명을 검사하고 [실행 파일](isolation.json)에서 클래스와 기록 경로를 확인했다. 제품, 프레임 기록을 끈 미리보기, 취소 시험을 끈 미리보기에서 시험용 뷰와 메서드 및 경로는 없었다. 시뮬레이터 취소 시험 빌드와 설치한 여섯 시험 앱에서만 해당 표지를 확인했다. 일반 앱의 코드에 시험용 입력을 추가하지 않았다.
