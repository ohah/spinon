# J12 · 교차 관찰의 임계값과 옵션

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/j12-observer-options.md) · [관찰 계약](../../0145-layout-observers.md) · [고정 입력](../../../../packages/cli/scripts/dom/precision.js)

## 10% 경계

가로 100 CSS px 중 11, 10, 9, 10, 11px이 보일 때 누적 알림 수를 조사했다. 문턱값 0.1000000018을 단정밀도로 바꾸면 0.10000000149011612다. 10%의 비율도 같은 값이 된다. 11%에서 10%가 될 때는 구간이 바뀌지 않는다. 9%에서 10%가 될 때는 높은 구간으로 진입한다.

| 실행 | 11% | 10% | 9% | 10% | 11% |
|---|---|---|---|---|---|
| [Chrome 159](ratio.json) | 1 | 1 | 2 | 3 | 3 |
| 모바일 로직 변경 전 모의 호스트 | 1 | 2 | 2 | 2 | 3 |
| [변경 뒤 모의 호스트](../../../../examples/bootstrap/app.test.ts) | 1 | 1 | 2 | 3 | 3 |

입력 검사와 경계 비교를 추가한 뒤 수정 전 두 검사가 실패했다. 기존 여백 검사의 비율 0.8은 [브라우저의 기록](../j12-viewport-margin-2026-12-29/oracle-margin-1.json)에 따라 단정밀도 값과 정확하게 비교하도록 고쳤다. 변경 뒤 모의 호스트 검사 39개가 통과했다.

## 웹과 모바일 대조

모바일의 픽셀 정렬이 영향을 주지 않도록 폭을 160 CSS px로 정했다. 두 대상이 각각 15%, 5%에서 동시에 10%로 이동한 뒤 돌아온다. 처음 대상은 최초 알림 한 번, 두 번째 대상은 세 번 받았다. 기본값, 배열의 변경 금지와 중복, 옵션을 읽는 순서, 잘못된 반복자와 예외의 종류를 포함해 30행을 두 번 검사했다. 비교할 비율은 문자열로 기록해 허용 오차를 두지 않았다.

- macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7로 웹과 두 모바일 앱을 각각 새로 만들었다. Chrome 159 표준 모드에서 먼저 수집한 [배율 1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)의 기준과 양쪽 번들러의 기록이 일치했다.
- [웹](vite/web-run2.json), [Android 17 API 37.1 ARM64 AVD](vite/android-run2.json), [iPhone 17 Pro iOS 26.2 Simulator](rspack/ios-run2.json)의 트리, 최초 화면과 두 번의 입력 뒤 화면 18장을 보관했다.
- 실기기, 0 이외의 지연, 실제 가시성 추적과 합성 후 표시 시각은 확인하지 않았다.

```sh
node packages/cli/scripts/verify-dom.mjs spec/internal/evidence/j12-observer-options-2026-12-29 precision
```
