# E07 · iOS 연속 탭의 순서 보존과 남은 누락

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/e07-ios-burst.md) · [입력 계약](../../0144-button-click.md#연속-입력) · [화면과 전달 순서 대조](../../../../packages/cli/scripts/burst/verify-ios.mjs)

## 실패와 재현

macOS ARM64의 iPhone 17 Pro iOS 26.2 Simulator에서 [XCTest](../../../../packages/cli/scripts/lifecycle/Rotation.swift)가 화면을 가로로 돌리고 버튼을 네 번 연속 누른 뒤 홈으로 나갔다가 앱으로 돌아온다. [앱](../../../../packages/cli/scripts/rotation/app/App.jsx)은 클릭·타이머·프레임 호출 수를 따로 표시한다. Node 24.20.0, Rust 1.100.0, React 19.2.8과 Vite 8.3.1을 사용했다.

- [첫 실행](first/run.json)은 두 번째 회전에서 8회 중 7회만 기록했다. 홈 복귀와 세로 전환 뒤에도 같았다. 이 실행에서 접촉별 로그는 수집하지 않았다.
- 진단용 복사본에서는 회전 사이의 대기만 줄였다. [여덟 번째 회전](observed/run.json)에서 32회 중 31회를 기록했다. [전달 순서](observed/trace.txt)에서 22272.85065초와 22272.91734초에 터치가 각각 끝났다. 두 번째 탭의 렌더 작업은 22273.08713초에 시작했다. 세 번째 탭은 한 칸의 보류 공간을 차지했고 네 번째는 들어가지 못했다. UIKit의 접촉 시작과 끝은 네 건씩이고 JS에 전달하는 호출은 세 건이다.
- 첫 전달 직전에 렌더 큐를 275ms 지연시킨 복사본에서 처음 네 탭을 비교했다. 변경 전 [두 번](before/run.json)과 [전달 순서](before/trace.txt), 변경 후 [네 번](after/run.json)과 [전달 순서](after/trace.txt)를 보존했다. 변경 후 시작 장면의 컨트롤 순번 3을 유지하고 제출 순번 3, 4, 5, 6에 차례로 전달했다. [전환 뒤](after/end.png) 및 [앱 수정 뒤](after/recovered.png) 결과도 확인했다.

시간은 단조 시계의 초 단위다. begin에는 입력 세대와 시작 순번, 준비 여부와 처리 중인 세대를 기록했다. end에는 시작과 현재 세대, 준비 여부, 보류한 세대 또는 변경 후 대기 여부를 기록했다. dispatch에는 처리 세대와 시작·현재 순번, send와 retry에는 시작·현재 순번 및 부호 없는 정수로 기록한 반환 상태가 있다. 진단과 강제 지연은 배포 소스에 포함하지 않았다.

## 변경과 한계

[iOS 호스트](../../../../packages/cli/native/ios.mm)는 앞선 입력을 처리하는 동안 종료된 탭을 [세 건까지 보류](../../../../packages/cli/native/ios_taps.h)한다. 다음 단일 접촉이 진행 중이면 끝날 때까지 기다렸다가 순서대로 꺼낸다. 종료 뒤 500ms를 넘긴 탭을 버리고 같은 버튼인지 기존 기록으로 검사한다. UI가 비활성화되거나 장면의 크기가 바뀌고 터치가 취소되거나 드래그가 시작되면 보류를 취소한다.

- 변경 뒤 인위적 지연이 없는 [장시간 실행](long/run.json)은 25번째 회전에서 누적 100회 중 99회를 기록해 실패했다. 이 실행에는 네이티브 순번별 기록이 없어 원인 미확정이다. 앞선 한 칸 문제의 재현과 전체 연속 입력의 신뢰성을 구분한다.
- 가로 화면을 유지하고 네 번씩 48묶음으로 보낸 [진단](repeated/run.json)에서는 [192건](repeated/trace.txt)이 모두 전달됐다. 이어 시험용 수집기의 빌드 오류 단계가 원래의 4회 기준을 사용해 중단됐다. 이 진단은 반복 입력만 대조한다. 장시간 오류 복구나 무손실을 입증하지 않는다.
- 프로덕션 앱의 [Vite](gesture/vite/source.json)와 [Rspack 2.2.7](gesture/rspack/source.json)에서 [이전 절차](../s08-touch-2026-12-28/README.md#재현)를 다시 실행했다. 두 모바일에서 버튼 교체 중 활성화는 0회, 새 버튼의 탭은 1회였다. iOS의 두 손가락 입력과 Android의 취소도 확인했다. Chrome 159 기본 웹의 교체 중 활성화는 여전히 1회다.
- 대기열 C++ 검사는 Clang과 LLVM 23의 주소·정의되지 않은 동작 검사로 실행했다. Apple Clang의 주소 검사는 런타임 초기화 중 멈춰 종료했다. 실기기·한도 초과·버튼이 바뀌는 경계에서 전체 전달을 보장하지 않는다.

```sh
p=spec/internal/evidence/e07-ios-burst-2026-12-29
node packages/cli/scripts/burst/verify-ios.mjs "$p"
for b in vite rspack
do
  node packages/cli/scripts/gesture/check.mjs "$p/gesture/$b" --verify
done
clang++ -std=c++20 -Wall -Wextra -Werror packages/cli/scripts/burst/ios-queue.cpp -o "$OUT/test-queue"
"$OUT/test-queue"
```
