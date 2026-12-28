# E04 · 스크롤과 프레임 제출 기록

2026-12-29 KST · 0.1.0-draft · [계획](../../../../plan/e04-document-frames.md) · [예약 계약](../../0147-scroll-frames.md) · [제출 수와 위치](results.jsonl) · [앱](../../../../packages/cli/examples/frames/App.jsx)

React 19.2.8 개발 앱에서 Vite 8.3.1과 Rspack 2.2.7을 사용했다. 웹은 HeadlessChrome 159, Android는 API 37.1 ARM64 AVD 배율 2.625, iOS는 26.2 iPhone 17 Pro Simulator 배율 3이다. 수정 전은 ccbe1dd12의 제출 경로에서 Vite로 수집했다. 한 실행은 처음, 위쪽 경계에서 두 번 당기기, 더하기, 아래로 이동, 아래에서 계속 끌기, 위로 복귀, 위에서 계속 끌기, 다시 더하기의 9단계다. 12회 108단계의 트리와 화면을 보관했다.

## 제출과 입력의 관계

- [iOS 변경 전](before/vite/ios/stage-1.json) 경계 네 단계에서 새 제출은 각각 25·25·17·25회였다. 변경 후 [Vite](after/vite/ios/stage-1.json)와 [Rspack](after/rspack/ios/stage-1.json)은 모두 0회다. 맨 아래로 이동할 때 15회, 돌아올 때 14회다.
- [Android 변경 전](before/vite/android/stage-5.json)에는 39·36·36·34회였다. 바닥에서 계속 끌었을 때 마지막 위치가 574에서 573으로 바뀌었다. 변경 후 일반 swipe는 [Vite](after/vite/android/stage-2.json) 0·2·2·0회, [Rspack](after/rspack/android/stage-1.json) 2·0·0·2회다. 시작과 끝 좌표가 같아도 중간에 방향이 바뀔 수 있다.
- 별도 Vite 진단 앱의 [이동 기록](trace/vite/android/trace.txt)에서 각 이동 직후 시작 여부, 요청한 세로 이동량, 이전과 이후 위치를 기록하고 해당 그리기 예약의 반환값을 짝지었다. 첫 동작에서 0→6→0이 관찰됐다. 전체 252회 중 이동한 48회는 제출했고 제자리에 머문 204회는 생략했다. 개별 일반 실행의 모든 중간 동작은 알 수 없다.
- [Android Vite](step/vite/android/stage-4.json)와 [Rspack](step/rspack/android/stage-4.json)의 단일 MOVE 대조에서 양 끝의 네 동작은 모두 0회, 574픽셀을 각각 움직일 때는 1회였다. 각 명령 뒤 220ms를 기다렸다. [두 번의 탭](after/rspack/android/stage-8.png)에서 각각 상태를 세 번 바꾸면 합계가 3, 6이 되고 두 배 값과 배경색이 함께 변했다. 모바일에서 각 탭의 문서 번호, 장면 순번과 제출 번호는 하나씩 증가했다. [웹](after/vite/web/stage-3.json)은 DOM과 픽셀, 위치를 대조했다.
- [표면 단위 검사](../../../../crates/spinon-ffi/src/runtime_gpu/surface_frames.rs)는 예약 대체, 무효·실패 후 재시도, 100회 제자리 이동, 새 문서·표면을 구분한다. [Metal 검사](../../../../crates/spinon-render-wgpu/src/renderer/glyphs_tests.rs)는 위치만 바꿀 때의 텍스처·정점 버퍼 재사용, 글자 바이트와 렌더러가 달라질 때의 새 할당을 확인했다. Rust 서식·기본 및 프리뷰와 S08 Clippy, 프리뷰 FFI 59개, S08 FFI 218개, WGPU 93개 통과. S08의 호스트 V8 전용 3개는 제외했다.

## 1만 행 목록 회귀

[기존 판정](../u07-measured-2026-12-28/README.md)은 이동 후 남은 행까지만 측정됐다고 가정했다. 이번 [일반 swipe](list/swipe/vite/stage-3.json)는 Android 두 번들러에서 850물리픽셀로 끝났다. [첫 판정](list/swipe/first-error.txt)은 800,064를 기대했고 관찰한 값은 800,056이었다. 일반 입력의 중간 배치를 수집하지 못해 이 실행은 통과로 세지 않았다.

별도의 [단일 이동](list/vite/android/stage-3.json)에서는 13번째까지 측정한 상태로 850을 한 번에 이동했다. 화면 아래는 약 1,165.33 CSS 픽셀이다. 14번째 끝은 추정값으로 1,160이므로 15번째와 여유 두 행이 필요하다. [진단 앱](list/trace/rows.txt)에서 매 제출 직후 검사 트리의 button 개수와 scroll.y만 기록했다. CLI가 받은 5번과 7번 사이에 6번 제출은 2~17번째인 16개였고, 7번은 2~16번째인 15개였다. 14번째 끝이 실제로는 1,176이어서 17번째가 빠져도 측정한 72는 보존된다. 이 행에서 추정치 80보다 8이 줄었다. 새 판정은 고정 입력에서만 첫 배치와 다음 배치를 따로 검사한다. 상자 허용 오차를 바꾸지 않았다.

[여섯 실행](list/results.json)의 42단계에서 상자 1,746개는 최대 0.000014 CSS 픽셀 미만, 접근성 범위는 0.251물리픽셀 미만, 색상 370점은 차이 0이었다. 이전 U07 자료도 별도로 다시 판정했다. 진단 코드와 로그 출력은 설치용 제품에 포함하지 않았다. 실제 화면 표시 시간과 실기기 전력·지연은 측정하지 않았다.

## 재현

[수집기](../../../../packages/cli/scripts/check-css-counter.mjs)는 전용 기기의 새 경로에서 실행한다. 일반 이동에는 환경 변수를 생략한다. 웹은 기기와 소켓에 하이픈을 준다. 아래 판정기는 저장된 진단 기록도 읽는다.

```sh
SPINON_FRAME_STEP=1 node packages/cli/scripts/check-css-counter.mjs "$OUT/step/vite/android" vite android "$AVD" - frames
SPINON_LIST_STEP=1 node packages/cli/scripts/check-css-counter.mjs "$OUT/list/vite/android" vite android "$AVD" - measured
DIR=spec/internal/evidence/e04-document-frames-2026-12-29
node packages/cli/scripts/frames/verify.mjs "$DIR"
node packages/cli/scripts/measured/verify.mjs "$DIR/list"
```
