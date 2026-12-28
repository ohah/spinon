# J12 · 중첩 스크롤 창의 교차 영역

2026-12-29 KST · 0.1.0-draft · [판정 기준](../../../../plan/j12-nested-intersection.md) · [관찰자 계약](../../0145-layout-observers.md#중첩-창의-교차) · [앱](../../../../packages/cli/examples/clip/App.jsx) · [결과](results.jsonl)

React 19.2.8 개발 앱을 HeadlessChrome 159의 360×640 화면과 Android API 37.1 ARM64 AVD 배율 2.625, iPhone 17 Pro iOS 26.2 Simulator 배율 3에서 실행했다. Vite 8.3.1로 변경 전 세 플랫폼, Vite와 Rspack 2.2.7로 변경 후 세 플랫폼을 수집했다. 관찰 결과의 숫자는 순서대로 교차 통지 횟수, 교차 여부, 백분율, 대상 x·y, 교차 x·y·너비·높이다. 단위는 CSS 픽셀이다.

## 변경 전

[초기 앱](before/App.jsx)은 마지막 재등록 이전까지 모두 11단계다. [Chrome](before/web/stage-2.json)에서 25%일 때 [Android](before/android/stage-2.json)와 [iOS](before/ios/stage-2.json)는 최초의 100%를 유지했다. 각 환경에서 상자는 (120, 208)에서 너비 80, 높이 64였고 색상 4,554점도 맞았다. 두 모바일에서 창의 잘림을 반영하지 않아 초기 이후 10단계 모두 통지 횟수나 값이 달랐다.

## 변경 후

- 바깥의 숨김 영역과 안쪽의 스크롤 창이 겹친 영역은 (48, 144)에서 너비 112, 높이 96이다. 오른쪽 경계만 [닿으면](vite/android/stage-3.json) 교차 여부는 1, 비율 0%, 교차 사각형은 (160, 208, 0, 32)다. [8픽셀 더 이동](vite/android/stage-4.json)하면 교차 여부는 0이고 사각형의 네 값이 모두 0이다. [아래쪽 접촉](rspack/ios/stage-7.json)도 같은 방식으로 구분했다.
- 위치는 바뀌고 비율만 같은 [5단계](vite/web/stage-5.json)와 [6단계](vite/web/stage-6.json)는 통지 횟수가 6으로 유지된다. 크기 통지는 모든 단계에서 한 번이다.
- 9단계 이후 안쪽을 48픽셀 이동한다. [Chrome에서 첫 42픽셀 이동 뒤](rspack/web/stage-10.json) 보이는 높이는 54이고 84.375%다. 남은 6픽셀은 같은 임계 구간이다. [Android 단일 이동](rspack/android/stage-10.json)은 바로 75%다. [iOS 연속 드래그](vite/ios/stage-10.json)는 이동 중 85.4167%에서 보고했다. 마지막 알림과 최종 위치를 구분해 드래그 중 알림은 당시 좌표·면적과 대조했다. [다시 등록](vite/ios/stage-11.json)했을 때 세 플랫폼 모두 y=128, 교차 높이 48, 비율 75%였다.
- 긴 소수부를 표시한 [첫 iOS 화면](wrapped/stage-10.png)의 결과 문구가 두 줄이 되면서 검사 영역에 들어왔다. 예제의 32픽셀 높이 안에 두 줄이 들어가도록 줄 높이를 16으로 바꾸고 여섯 앱을 다시 수집했다. 화면 검사 범위는 고정했다. 총 72단계에서 제출 장면, DOM과 OS 접근성 트리에 나타난 보고값, 화면의 색 29,808점을 대조했다.
- Rust DOM 배치 3개, 관련 배치 테스트 31개, 프리뷰 FFI 61개와 Rust 서식·기본 및 프리뷰 Clippy를 통과했다. 레이아웃을 읽을 때 같은 장면인지 대조하는 문자열에 내재 크기 번호도 포함한다. 둥근 모서리·변환·다단, 물리 기기와 실제 표시 시각은 확인하지 않았다.

## 재현

[수집기](../../../../packages/cli/scripts/check-css-counter.mjs)에 새 출력 폴더와 각 플랫폼의 전용 기기를 지정한다. 웹은 기기와 소켓에 하이픈을 쓴다. [판정기](../../../../packages/cli/scripts/clip/verify.mjs)는 수정 전 열 단계의 불일치도 확인한다.

```sh
node packages/cli/scripts/check-css-counter.mjs "$OUT/vite/ios" vite ios "$SIM" "$IDB_SOCKET" clip
node packages/cli/scripts/clip/verify.mjs spec/internal/evidence/j12-nested-intersection-2026-12-29
```
