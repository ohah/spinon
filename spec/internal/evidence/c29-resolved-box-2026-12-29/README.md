# 계산 스타일로 읽은 여백과 배경

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/c29-resolved-box.md) · [동작과 예외](../../0142-layout-read.md) · [실행 입력](../../../../packages/cli/scripts/dom/computed.js) · [스타일](../../../../packages/cli/scripts/dom/computed.css)

## 실행과 차이

Vite와 Rspack으로 각각 만든 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator의 문서 앱에서 버튼을 두 번씩 눌렀다. 매회 같은 객체로 초기·변경·복원 상태를 읽고 세 배율의 독립 기준과 비교했다. [Chrome 159 웹](vite/chrome.json), [Android와 같은 배율](vite/chrome-2.625.json), [iOS와 같은 배율](vite/chrome-3.json)의 문자열과 27행이 일치했다. 각 폴더에 플랫폼별 빌드와 입력 해시, 접근성 행과 화면 9개씩을 보관한다.

| 검사 | 최초 | 변경 |
| --- | --- | --- |
| margin | 2px 3px 4px 5px | 4px 6px 8px |
| padding | 3px 7px | 8px 7px 6px 5px |
| 배율 2.625의 border-width | 1.90476px | 0.761905px 2.66667px |
| 배경색 | rgb(18, 52, 86) | rgba(23, 45, 67, 0) |
| opacity와 overflow | 0.75, hidden | 1, visible |
| width와 height | 128px, 58px | 96px, 46px |

- [처음 실패한 Android 결과](initial/android-run1.json)의 18번 행은 계산 너비가 96.00000762939453px였다. [같은 입력과 배율의 기준](initial/chrome-2.625.json)은 96px다. 물리 픽셀로 맞춘 테두리를 뺀 f32 값을 그대로 문자열로 바꾸던 부분을 여섯 유효 숫자로 표시하게 수정했다. [다시 실행한 결과](vite/android-run1.json)도 같은 기준을 썼다. 사각형 좌표와 그리기에는 이 반올림을 적용하지 않는다.
- 첫 Rust 검사에서 독립 div 배치 프로필에 없는 overflow 값을 기대해 실패했다. 그 프로필은 값이 없음을 검사하고, [HTML 문서 경로](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout_tests/dom_layout_tests.rs)에서 양축의 hidden과 투명 빨강, 비대칭 여백·상자 안쪽 크기를 확인한다.
- 측정 범위는 이 입력의 반환값과 예외, 변경 후 갱신이다. 화면을 통한 색 합성 품질, 실기기, 임의의 부동소수점 값이나 CSS 문법 전체의 직렬화를 판정하지 않는다.

## 재현

전용 가상 기기와 모바일 개발 도구는 [이전 입력과 같은 환경](../c29-inline-style-2026-12-29/README.md)을 쓴다. 마지막 명령은 기기 없이 저장된 결과를 재검사한다.

```sh
cargo test --locked -p spinon-runtime dom_layout
mkdir "$out"
for b in vite rspack; do
  node packages/cli/scripts/check-dom.mjs "$out/$b" "$avd" "$sim" "$IDB_SOCKET" "$b" computed
done
node packages/cli/scripts/verify-dom.mjs "$out" computed
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/c29-resolved-box-2026-12-29 computed
```
