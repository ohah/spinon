# S08 · Android에서 한계를 넘었다 돌아온 이동과 대기 탭

2026-12-31 KST · 0.1.0-draft · [계획과 예비 실행](../../../../plan/s08-android-batched-motion.md) · [버튼 계약](../../0144-button-click.md#android에서-중간에-이동-한계를-넘은-접촉) · [검사기](../../../../packages/cli/scripts/burst/motion/verify.mjs)

## 한계를 넘은 접촉

Android 17 API 37 ARM64 AVD에서 React 문서 앱의 버튼을 중앙에서 누른다. adb가 시스템에 보낸 한 번의 탭에서 DOWN과 UP은 그대로 전달한다. [전용 표면](../../../../packages/cli/scripts/burst/motion/MotionTestSurface.java)이 이동 이력과 취소, 두 번째 포인터 및 중복 종료를 보탠다. 각 단계에 `os`와 `fixture`를 구별해 기록했다. 시험용 표면과 일반 앱은 같은 터치 리스너를 쓴다.

| 관측값 | [수정 전 Vite](before/path/run.json) | [수정 후 Vite](vite/path/run.json) | [수정 후 Rspack](rspack/path/run.json) |
| --- | ---: | ---: | ---: |
| 20px와 경계 21px에서 각각 호출 | 1 | 1 | 1 |
| 한계를 넘은 다섯 접촉의 호출 합 | 5 | 0 | 0 |
| 탭 시도 합 | 7 | 2 | 2 |
| 초기 제출과 호출 및 복원 제출 합 | 15 | 5 | 5 |

한계를 넘긴 지점은 가로 +22px, 세로 -22px, 두 축 각각 +15.75px, 짧은 이동 사이의 가로 -22px, 이후 별도 작은 이동을 동반한 +22px다. 모두 시작점으로 돌아왔다. Vite의 [변경 전 화면](before/path/later.png)과 [변경 후 화면](vite/path/later.png)에서 누적 호출이 7에서 2로 줄었다. 기존 코드는 [Android가 묶어 전달하는 좌표](https://developer.android.com/reference/android/view/MotionEvent#batching) 중 마지막만 대조했다. 수정 후 처음 한계를 넘은 사실을 다음 DOWN까지 보존한다. 이전 좌표로 가상의 스크롤을 추가하지 않는다.

## 대기 중에 세 번째 접촉 취소

첫 탭을 처리하는 동안 같은 UI 콜백에서 두 번째 탭을 대기시킨다. 세 번째 접촉에 왕복 이동을 보냈을 때의 계수다.

| 왕복 이동 직후 | [수정 전 Vite](before/queue/run.json) | [수정 후 Vite](vite/queue/run.json) | [수정 후 Rspack](rspack/queue/run.json) |
| --- | ---: | ---: | ---: |
| 탭 시도 | 3 | 2 | 2 |
| 대기열에 넣은 탭 | 2 | 1 | 1 |
| 대기열에서 꺼내 검사한 탭 | 1 | 0 | 0 |
| 폐기한 탭 | 1 | 1 | 1 |
| 앱 호출 | 1 | 1 | 1 |

이전에는 왕복 이동도 대기시켰다. 앞서 보류한 탭은 꺼낸 뒤 버튼 내용이 바뀌어 재검사에서 거절됐다. `[2,1,2,-9]`는 두 번째 제출 후 제어 순번 1과 2의 내용 불일치다. 수정 뒤에는 이동이 전달될 때 첫 보류를 비우고 세 번째 접촉은 탭으로 시도하지 않는다. 취소와 두 포인터도 기존의 폐기 동작을 유지했다. 보류와 겹치지 않은 취소와 두 포인터는 모두 0회다. 세 번의 첫 탭 이후 정상 탭 한 번과 추가 종료를 보내면 누적 호출이 4회다.

표면의 상태 배열은 표시한 제어 순번, 누르기 시작한 순번, 추적 여부, 대기 유무 순서다. GPU 제출을 보관한 `trace`와 도구가 관찰한 `published`를 구별한다. 짝수 번째 제출은 도구가 읽기 전에 복원될 수 있다. 실제 제출은 건너뛰지 않고 버튼 노드와 문서·렌더 번호를 대조했다. 45단계에서 접근성 문구와 PNG를 확인하고 1080×2400 화면에서 위쪽 106행을 제외한 1160행 직전까지 결과 문구와 버튼 픽셀을 호출 수별로 비교했다. 동일한 수는 같고 서로 다른 여덟 수는 모두 달랐다.

## 재현과 격리

루트에서 [빌드와 실행](../../../../packages/cli/scripts/burst/motion/capture.mjs)을 호출한다. 전용 AVD와 비어 있는 새 출력 경로를 사용한다. 기준 실행은 `7a3d249c0`의 `SpinonActivity.java`에 같은 시험 코드와 빌드 플래그를 적용한 Vite 두 건이다. [소스 지문](../../../../packages/cli/scripts/burst/motion/sources.mjs)은 그 기록에만 이전 리스너를 대조한다.

```sh
for b in vite rspack; do
  for suite in path queue; do
    node packages/cli/scripts/burst/motion/capture.mjs "$out/$b-$suite" "$serial" "$b" "$suite"
  done
done
node packages/cli/scripts/burst/motion/isolation.mjs "$out/builds"
node packages/cli/scripts/burst/motion/verify.mjs spec/internal/evidence/s08-android-batched-motion-2026-12-31
```

[APK 분리 기록](isolation.json)은 [빌드 비교](../../../../packages/cli/scripts/burst/motion/isolation.mjs)에서 각 APK의 `classes.dex`를 읽은 결과다. 제품 빌드, 프레임 기록을 끈 미리보기, 취소 시험을 끈 미리보기에서 두 시험 표면과 기록 이름은 없었다. 기존 취소 시험에는 기존 표면만 들어갔다. 설치한 여섯 APK에서 새 표면과 기록 경로를 찾았고 두 번들러의 수정 후 DEX는 같은 시험끼리 일치했다.

이 기록으로 실제 OS가 입력을 한 번에 전달하는 빈도, 손가락 움직임의 실제 시간 간격, 중간 스크롤 위치와 물리 패널 표시 시각은 알 수 없다. 다른 앱의 이벤트나 실기기 입력을 측정하지 않았다.

## 기존 입력 시험 재검사

[기존 실행기](../../../../packages/cli/scripts/burst/pressure.mjs)도 두 번들러에서 실행했다. adb의 DOWN과 CANCEL 뒤 시험용 종료를 덧붙인 [Vite](vite/cancel/run.json)와 [Rspack](rspack/cancel/run.json), 별도 표면 교체 없이 adb로 60ms 이동을 요청한 [Vite](vite/pan/run.json)와 [Rspack](rspack/pan/run.json)에서 취소와 이동은 호출이 없다. 새 탭, 교체한 버튼의 탭, 처리기가 제거된 버튼의 탭은 각각 선택되며 호출은 앞의 두 번뿐이다.

처음에는 이전 [비교기](../../../../packages/cli/scripts/burst/replace/verify.mjs)가 Vite의 취소 후 정상 입력에서 세 번째 제출을 기대해 실패했다. 해당 원본을 그대로 보존했다. 현재 앱은 선택 2·5·7번, 눌림 표시 복원과 타이머 교체까지 포함해 총 8번을 제출했다. 이전 호스트의 총 5번 제출 기준은 그대로 유지했다. 현재 앱은 선택 전후의 스타일과 노드뿐 아니라 실제 제출 번호, 접근성 대조와 제어 순번도 검사한다.

제어 순번은 Java의 `complete`마다 증가한다. [컨트롤 조회](../../../../packages/cli/native/app.h)가 같은 순번에서 문서를 한 번 더 그릴 수 있다. 취소 뒤 세 선택의 제어 순번은 Vite 1·4·6, Rspack 1·3·5였다. 각 차이가 해당 구간의 제출 수와 같거나 하나 작고 누르기와 전달 시점이 같은지 검사했다. 어느 시점에 다시 그렸는지는 이 입력으로 확정하지 않는다. 이동에서는 전체 세션 관찰 로그가 없어 각 단계의 관찰 번호와 제출만 대조했다. 네 앱에 걸쳐 20단계와 변조 90건을 검사했다.

```sh
for profile in cancel pan; do
  for b in vite rspack; do
    node packages/cli/scripts/burst/pressure.mjs "$out/$profile-$b" "$serial" "$b" "$profile"
  done
done
```
