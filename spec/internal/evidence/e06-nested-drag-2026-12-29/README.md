# E06 · 드래그 중의 중첩 상자 교체

2026-12-29 KST · 0.1.0-draft · [계획](../../../../plan/e06-nested-drag.md) · [동작 계약](../../0148-nested-drag.md) · [실행 결과](results.jsonl)

React 19.2.8 [앱](../../../../packages/cli/examples/nested/App.jsx)을 Vite 8.3.1과 Rspack 2.2.7 개발 모드에서 새로 설치했다. HeadlessChrome 159는 360×640, Android API 37.1 ARM64 AVD는 배율 2.625, iPhone 17 Pro iOS 26.2 Simulator는 배율 3이다. 첫 시도는 모바일이 지원하지 않는 인라인 width로 실행 오류가 났다. 별도 Android 호스트의 eval 상태 -4와 style TypeError를 확인하고 CSS 변수로 바꿨다.

## 실패와 변경

1. 교체 시작을 누르면 취소한 프레임을 제외하고 진행 표시가 너비 40에서 100·160·220·280으로 바뀐다. 마지막에 새로운 키의 스크롤 상자를 붙인다. 기존에는 사라진 상자에서 문서 번호 0을 돌려받으면 다음 이동부터 문서를 옮겼다. [Android 중간 장면](before/android/motion.json)에서 100과 200이 관찰됐고 [iOS 최종 위치](before/ios/changed.json)는 546이었다. 수정 후 Vite와 Rspack의 네 모바일 앱에서 문서는 0을 유지했다. [안쪽 이동과 교체](rspack/ios/motion.json)에서 대상 번호가 바뀌고 새 목록은 처음 위치에 있었다.
2. [기존 Android](before/android/start.json)와 [iOS](before/ios/start.json)는 창의 끝 436보다 아래인 468에 놓인 끝 버튼도 OS 트리에 보냈다. 수정 후 [처음](vite/android/start.json)과 [안쪽 끝](rspack/ios/inner.json)에는 각각 한 버튼만 남았다. 일부만 보일 때 [Android](vite/android/partial.json)는 두 버튼이 각각 42물리픽셀, [iOS](vite/ios/partial.json)는 위 26·아래 6포인트로 잘렸다. 보이는 영역을 눌러 두 버튼이 각각 1과 10을 더했다. Android는 중간 이동 뒤 CANCEL을 보냈다. 중간 위치에 멈췄고 다음 탭을 받았다.
3. 첫 수정 뒤 iOS에서 다시 끌자 안쪽이 38 CSS 픽셀만 이동한 상태로 바깥 문서가 [546까지 이동](trace/e06Probe/inner.json)했다. 별도 진단 빌드로 시작 여부, 좌표, 이동량, 대상, 상태, 위치와 끝을 렌더 큐에서 기록했다. [이전 기록](trace/e06Probe/moves.txt)의 세 번째 시작은 (555, 1157)이고 세로 이동량은 0, 24였다. 첫 신호에 문서를 골랐다. [수정 뒤](trace/e06AfterTrace/moves.txt)는 처음에는 대상을 비워 두고 24에서 안쪽 24번을 골랐다. 다음 동작은 24에서 바깥 0번을 골랐다. 수정 뒤 상태는 0 무시, 1 선택, 2 계속이며 선택 전 대상은 -1로 기록한다. 이전 상태는 진행 여부다. 진단 출력은 제품에 넣지 않았다.

## 최종 검사

- [판정기](../../../../packages/cli/scripts/nested/verify.mjs)로 6회 54단계의 장면과 화면을 대조했다. 안쪽 최대 이동은 96 CSS 픽셀, 새 동작의 바깥 끝은 웹 320, Android 311, iOS 546물리픽셀이다. OS 접근성 사각형의 변 464개는 오차 최대 0.5물리픽셀, 웹 DOM의 변 360개는 일치했다. 화면 색상 306점이 일치했다. 웹은 scrollTo와 마우스를 사용했고 모바일은 실제 OS 입력을 사용했다. 촬영 사이의 모든 프레임을 수집한 것은 아니다.
- 별도 사본에서 버튼의 접근성 높이, 이름, 이동 중 바깥 위치, 교체 ID, 상자 위치를 바꾸어 다섯 경우 모두 거절을 확인했다. [긴 목록 재실행](list-results.json)은 E04의 단일 이동과 기존 중간 진단을 대조했다. 새 앱 42단계에서 상자 1,746개와 370점의 색을 확인했다.
- [터치 입력](../s08-touch-2026-12-28/README.md)을 새 Vite 프로덕션 모드 앱으로 다시 실행했다. [Android](touch/android/steps.json)·[iOS](touch/ios/steps.json) 각 5단계와 [UiAutomation 취소·두 번째 접촉](touch/android.txt), [별도 iOS Simulator에서 XCTest 두 손가락 탭과 후속 정상 탭](touch/ios.txt)을 통과했다. Android에서 취소 이후에 보낸 잘못된 이동·종료 중 OS가 거부한 입력은 앱 수신으로 세지 않는다.
- [동작 선택과 관성](../../../../packages/cli/test/fixtures/momentum.cc), Rust 서식, 기본·프리뷰·S08 Clippy, FFI 프리뷰 61개와 S08 220개를 통과했다. S08의 호스트 V8 전용 3개는 제외했다. 실기기, TalkBack·VoiceOver 조작, 프레임 표시 시각과 입력 지연은 미측정이다.

## 재현

[수집기](../../../../packages/cli/scripts/check-css-counter.mjs)는 새 경로에 한 앱씩 저장한다. iOS는 전용 기기와 소켓, Android는 전용 AVD, 웹은 하이픈 두 개를 쓴다. 두 번째 판정기는 수정 전과 분리된 진단 앱, 취소 기록을 확인한다.

```sh
node packages/cli/scripts/check-css-counter.mjs "$OUT/vite/ios" vite ios "$SIM" "$IDB_SOCKET" nested
DIR=spec/internal/evidence/e06-nested-drag-2026-12-29
node packages/cli/scripts/nested/verify.mjs "$DIR"
node packages/cli/scripts/nested/regression.mjs "$DIR"
```
