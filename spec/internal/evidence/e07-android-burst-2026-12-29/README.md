# E07 · Android의 짧은 연속 탭

2026-12-29 · `0.1.0-draft` · [사전 판정](../../../../plan/e07-android-burst.md) · [입력 계약](../../0144-button-click.md#연속-입력) · [이전 실패](../e05-weighted-2026-12-29/README.md#문서-앱에서-관찰한-한계)

[Android 호스트](../../../../packages/cli/native/SpinonActivity.java)는 렌더 결과를 기다리는 동안 완료된 탭을 최대 세 건 보관한다. 뒤에 시작된 터치와 렌더 결과 도착이 겹쳐도 완료된 탭부터 처리한다. 이전 구현에서는 보관된 한 건이 다음 접촉 도중 사라지기도 했다. 계속 바뀌는 버튼에서의 안전 조건과 보관 시간은 유지했다.

## 단축 실행

Android 17 API 37.1 ARM64 AVD에서 Vite 8.3.1과 React 19.2.8을 사용했다. [E07 수집기](../../../../packages/cli/scripts/lifecycle/run.mjs)의 probe로 회전 후 네 건을 연달아 보내고 입력·타이머·프레임이 각각 4건인지 확인했다. 홈에서 복귀한 뒤에도 세 수가 유지됐고, 빌드·실행 오류와 복구 뒤 새 입력은 1건이었다.

| 실행 | 입력과 화면 | 회전 복귀 후 |
| --- | --- | --- |
| 기본 | [기록](strict/run.json) | [화면](strict/end.png) |
| 가중 순환 | [기록](weighted/run.json) | [화면](weighted/end.png) |
| 기본 및 렌더 큐 지연 | [기록](delay/run.json) · [순서](delay/trace.txt) | [화면](delay/end.png) |

지연은 별도 복사본에서 순번이 같은 요청을 보낼 때 렌더 큐가 190ms 기다리게 했다. 네 탭 모두 제어 순번 3에서 시작했다. [이전 두 건](../e05-weighted-2026-12-29/android/e05d5.txt)과 같은 입력에서 3→3, 3→4, 3→5, 3→6 순으로 호출됐다. 마지막에는 JS 호출 전 거절 -13을 확인하고 한 번 더 판정했다. 이 지연이나 로그 코드는 배포 경로에 넣지 않았다.

[가중 순환 64연타](stress/run.json)는 50건만 반영돼 전체 전달에 실패했다. [입력 기록](stress/trace.txt)의 press 64건 중 14건에서 이미 세 칸이 모두 찼다. 이 표본과 [수정 전 47건](../e05-weighted-2026-12-29/android/e05d4.json)의 차이를 처리율 개선치로 해석하지 않는다. 아래 장시간 시험은 기본 작업 순서에서 네 번씩 누르는 입력만 관찰한다.

## 다른 버튼의 순서·취소·만료

[프로덕션 시험 앱](../../../../packages/cli/scripts/burst/App.jsx)의 A·R은 260ms, L은 800ms 동안 JS 실행을 유지한다. [시험기](../../../../packages/cli/scripts/burst/Inspector.java)는 전경의 앱 패키지를 확인한 뒤 각 버튼의 실제 영역에 입력한다. 각 묶음의 전송은 240ms 전에 끝나야 하며 1.2초 뒤 접근성 창을 한 번 읽는다.

- ABCDE를 보내면 ABCD만 표시된다. 다음 두 번의 AB에서는 각각 뒤이은 취소와 드래그 때문에 A만 반영된다.
- LB에서는 B가 만료된다. RB에서는 B가 같은 자리의 새 노드로 교체돼 거절된다. 그 뒤의 새 B는 실행된다. [Vite](vite/observation.txt)와 [Rspack 2.2.7](rspack/observation.txt) 모두 마지막 문자열은 ABCDAALRB다. [Vite 화면](vite/end.png) · [Rspack 화면](rspack/end.png)
- [처음](excluded/1-observation.txt)에는 전경 창을 얻기 전에 조회해 [화면](excluded/1-end.png)의 결과를 읽지 못했다. 첫 창만 대기하도록 수정했다. UiAutomation의 동기와 비동기 이벤트 주입은 각각 [285ms](excluded/2-observation.txt)·[340ms](excluded/3-observation.txt)로 기한을 넘겼다. 두 실행을 판정에서 제외하고 같은 기한으로 Android input 명령을 사용했다.
- [두 번들러의 기본 제스처 검사](../e07-burst-touch-2026-12-29/README.md)도 다시 실행했다. 화면 합성 시각이나 실기기 분포는 측정하지 않았다.

```sh
g=packages/cli/scripts/burst
for b in vite rspack
do
  node packages/cli/src/main.mjs build --project "$g" --platform android --bundler "$b" --out "$out/$b"
  sh "$g/android.sh" "$serial" "$out/$b" "$out/test-$b"
done
node "$g/verify.mjs" spec/internal/evidence/e07-android-burst-2026-12-29
```

마지막 명령은 이 폴더의 관찰값을 재검사한다. 앞의 명령은 별도 전용 AVD와 새 출력 폴더를 쓴다.

## 변경 후 장시간 실행

[장시간 시험 기준](../../../../plan/e07-lifecycle.md)에 따라 호스트 변경 a658a7d4d 이후 Android 17 API 37.1 ARM64 AVD에서 React 19.2.8, Vite 8.3.1 문서 개발 앱의 기존 우선순위를 사용했다. 두 번 모두 같은 앱 세션에서 30회 가로 전환·네 탭·홈·복귀·세로 전환을 완료했다. 입력·타이머·프레임은 각각 120건이었다. 빌드 실패 뒤 기존 화면이 유지됐고 실행 오류를 고친 뒤에는 새 세션에서 세 값 모두 1이었다.

| 실행 | 첫 관찰부터 30회까지 | 6~10회와 26~30회 RSS 중앙값 | 스레드 중앙값 | 입력 화면 |
| --- | ---: | ---: | ---: | --- |
| [기본](normal/run.json) | 607.200초 | 212416 → 213488 KiB | 30 → 34 | [시작](normal/initial.png) · [끝](normal/end.png) · [복구](normal/recovered.png) |
| [스레드 목록 추가](threads/run.json) | 608.630초 | 212352 → 213072 KiB | 31 → 31 | [시작](threads/initial.png) · [끝](threads/end.png) · [복구](threads/recovered.png) |

첫 실행은 스레드 수가 4개 증가해 조사 기준에 도달했다. 이 실행에는 스레드 이름이 없어 증가 원인을 특정할 수 없다. 별도 실행은 메모리 관찰 뒤 같은 시험 앱의 PID를 재확인하고 ps에서 TID와 이름을 읽었다. 36개 표본 모두 스레드 수가 상태 파일과 같았다. 첫 표본 30개에서 2회차에 binder:4535_7, 29회차에 binder:4535_8이 추가됐다. 반복 종료 시점까지 두 ID를 계속 관찰했다. TID 4585는 첫 표본의 spinon-js-runti에서 이후 Thread-번호로 바뀌었다. 같은 ID의 이름 변경은 스레드 추가로 세지 않았다. 표본 사이의 재사용·일시 생성과 힙 누수는 판정하지 않았다. iOS는 [앞선 시험](../e07-lifecycle-2026-12-29/README.md) 이후 다시 측정하지 않았다.

```sh
g=packages/cli/scripts/lifecycle
SPINON_CLI_WEIGHTED_TASKS=0 node "$g/run.mjs" "$out/normal" android "$avd" full
SPINON_CLI_WEIGHTED_TASKS=0 SPINON_E07_THREADS=1 node "$g/run.mjs" "$out/threads" android "$avd" full
d=spec/internal/evidence/e07-android-burst-2026-12-29
node "$g/check.mjs" "$d/normal" "$d/threads"
```

[검사기](../../../../packages/cli/scripts/lifecycle/check.mjs)는 이전 형식의 결과도 검사한다. 스레드 표본이 하나라도 있으면 전 단계의 목록과 주 스레드 ID, ID 중복 여부를 검사한다. 목록 소실·중복·주 스레드 누락 대조는 각각 거부됐다.
