# X09 · Grid와 두 Flex 사이에서 바뀌는 줄 수

2026-12-28 · 0.1.0-draft · [사전 비교](../../../../plan/x09-document-grid.md) · [JSX](../../../../packages/cli/examples/grid/App.jsx) · [스타일](../../../../packages/cli/examples/grid/App.css) · [재검사 집계](results.json)

## 관찰

React 19.2.8의 문서 앱으로 Chrome 159(360×640), Android 17 API 37 ARM64 AVD(2.625배), iPhone 17 Pro iOS 26.2 Simulator(3배)에서 실행했다. 웹은 DOM과 Range, 모바일은 CLI가 읽은 GPU 제출 장면과 OS 접근성 버튼·화면을 사용한다. [기본 HTML의 Grid](../../0009-layout-engine.md#기본-html의-grid)와 같은 Taffy 경로다.

| 단계 | 상태 | 문단 너비와 높이 | 안쪽 Flex 너비 | 자동 항목 위치 |
|---|---|---|---|---|
| 0 | 초기 두 줄 | 96 × 48 | 168 | 셋째 열, 첫 행 |
| 1 | 탭으로 두 칸 | 200 × 24 | 168 | 셋째 열, 둘째 행 |
| 2 | CSS만 교체 | 180 × 24 | 160 | 셋째 열, 둘째 행 |
| 3 | 탭으로 한 칸 | 84 × 48 | 160 | 셋째 열, 첫 행 |
| 4 | 탭으로 두 칸 | 180 × 24 | 160 | 셋째 열, 둘째 행 |

| 번들러와 환경 | 빌드 | 초기 | 두 칸 | CSS 변경 | 한 칸 | 다시 두 칸 |
|---|---|---|---|---|---|---|
| Vite 8.3.1 Chrome | [입력](vite/web/build.json) | [좌표](vite/web/stage-0.json) [화면](vite/web/stage-0.png) | [좌표](vite/web/stage-1.json) [화면](vite/web/stage-1.png) | [좌표](vite/web/stage-2.json) [화면](vite/web/stage-2.png) | [좌표](vite/web/stage-3.json) [화면](vite/web/stage-3.png) | [좌표](vite/web/stage-4.json) [화면](vite/web/stage-4.png) |
| Vite 8.3.1 Android | [입력](vite/android/build.json) | [좌표](vite/android/stage-0.json) [화면](vite/android/stage-0.png) | [좌표](vite/android/stage-1.json) [화면](vite/android/stage-1.png) | [좌표](vite/android/stage-2.json) [화면](vite/android/stage-2.png) | [좌표](vite/android/stage-3.json) [화면](vite/android/stage-3.png) | [좌표](vite/android/stage-4.json) [화면](vite/android/stage-4.png) |
| Vite 8.3.1 iOS | [입력](vite/ios/build.json) | [좌표](vite/ios/stage-0.json) [화면](vite/ios/stage-0.png) | [좌표](vite/ios/stage-1.json) [화면](vite/ios/stage-1.png) | [좌표](vite/ios/stage-2.json) [화면](vite/ios/stage-2.png) | [좌표](vite/ios/stage-3.json) [화면](vite/ios/stage-3.png) | [좌표](vite/ios/stage-4.json) [화면](vite/ios/stage-4.png) |
| Rspack 2.2.7 Chrome | [입력](rspack/web/build.json) | [좌표](rspack/web/stage-0.json) [화면](rspack/web/stage-0.png) | [좌표](rspack/web/stage-1.json) [화면](rspack/web/stage-1.png) | [좌표](rspack/web/stage-2.json) [화면](rspack/web/stage-2.png) | [좌표](rspack/web/stage-3.json) [화면](rspack/web/stage-3.png) | [좌표](rspack/web/stage-4.json) [화면](rspack/web/stage-4.png) |
| Rspack 2.2.7 Android | [입력](rspack/android/build.json) | [좌표](rspack/android/stage-0.json) [화면](rspack/android/stage-0.png) | [좌표](rspack/android/stage-1.json) [화면](rspack/android/stage-1.png) | [좌표](rspack/android/stage-2.json) [화면](rspack/android/stage-2.png) | [좌표](rspack/android/stage-3.json) [화면](rspack/android/stage-3.png) | [좌표](rspack/android/stage-4.json) [화면](rspack/android/stage-4.png) |
| Rspack 2.2.7 iOS | [입력](rspack/ios/build.json) | [좌표](rspack/ios/stage-0.json) [화면](rspack/ios/stage-0.png) | [좌표](rspack/ios/stage-1.json) [화면](rspack/ios/stage-1.png) | [좌표](rspack/ios/stage-2.json) [화면](rspack/ios/stage-2.png) | [좌표](rspack/ios/stage-3.json) [화면](rspack/ios/stage-3.png) | [좌표](rspack/ios/stage-4.json) [화면](rspack/ios/stage-4.png) |

상자 360개의 x·y·너비·높이를 수식과 웹에 대조한 최대 오차는 0 CSS px였다. OS 버튼의 y와 문서 y 차이는 Android 128, iOS 186 물리 px였다. 이 차이를 보정한 150개 중앙 색상 표본에서 채널 차이는 0이었다. 캡처 30장에서 읽은 문단 글줄 수도 모두 웹의 Range 결과와 맞았다. CSS 변경 뒤 노드 ID와 모바일 PID가 유지됐다. OS 표시 완료 시각, 전체 화면의 픽셀 일치, 실기기와 모든 Grid 조합은 이 판정에서 제외했다.

## 재검사와 실패

- 저장소 루트에서 `node packages/cli/scripts/grid/verify.mjs spec/internal/evidence/x09-document-grid-2026-12-28`로 [검사기](../../../../packages/cli/scripts/grid/verify.mjs)를 실행한다. 각 빌드는 별도 프로세스에서 다시 만든다. 이전 자료의 재계산만 하려면 끝에 `--records-only`를 붙인다.
- 새 자료를 만들려면 [실행기](../../../../packages/cli/scripts/check-css-counter.mjs)에 새 출력 폴더, 번들러, 플랫폼, 대상 ID, idb 소켓, grid 순으로 전달한다. 웹은 뒤의 두 연결 인자에 web과 빈 문자열을 준다. 각 조합의 build.json과 stage-0부터 stage-4까지의 JSON과 PNG를 해당 폴더에 둔다. [클릭과 스타일 변경](../../../../packages/cli/scripts/grid/observe.mjs)은 같은 앱에서 이어진다.
- 최초 DOM 선택자가 부모를 제외해 11개만 수집했다. 부모를 포함한 선택자로 웹을 다시 측정했다. 저장소 밖의 원본 맵 해시가 달라 [갱신 모듈 경로와 Rspack 모듈 형식](../x07-refresh-map-2026-12-28/README.md)을 수정하고 여섯 앱을 모두 다시 실행했다. 검증 자료의 별도 복사본에서 웹의 너비, 노드 ID, display, 캡처를 하나씩 바꾸자 네 번 모두 중단됐다.
