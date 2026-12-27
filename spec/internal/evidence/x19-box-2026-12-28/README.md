# X13·X19 · CSS 교체 전후의 상자와 계산값

2026-12-28 KST. [사전 비교 계획과 배율 재현](../../../../plan/x19-box-model.md) · [조회 계약](../../0117-source-locations.md#스타일과-상자)

[예제](../../../../packages/cli/examples/components/App.jsx)의 App.css 끝에 [처음 규칙](before.css)을 더하고 dev --pick에서 제목을 골랐다. 그 부분을 [두 번째 규칙](after.css)으로 교체하고 선택 해제와 재선택을 확인했다. Vite 8.3.1과 Rspack 2.2.7에서 각각 Chrome 159, Android 37.1 arm64 AVD와 iPhone 17 Pro iOS 26.2 Simulator를 실행했다. 각 폴더에 CLI·MCP 응답과 두 장의 화면을 보존했다. 실기기는 포함하지 않았다.

| 대상 | 배율 | 처음 테두리 | 교체 후 테두리 | 처음 콘텐츠 | 교체 후 콘텐츠 |
|---|---:|---:|---:|---:|---:|
| 웹 | 1 | 2 | 3 | 260×50 | 230×42 |
| Android | 2.625 | 1.90476 | 2.66667 | 260.19×50.19 | 230.67×42.67 |
| iOS | 3 | 2 | 3 | 260×50 | 230×42 |

모두 CSS 픽셀이다. 초기 Android 대조에서는 [실제 값](initial-android.json)이 기본 배율의 기준과 달랐다. Chrome에서 [뷰포트 배율만 변경](emulation.json)하면 2px로 남았다. 별도 Chrome을 --force-device-scale-factor로 각 배율에서 시작하고 같은 CSS를 적용한 독립 문서에서 getComputedStyle과 getBoundingClientRect를 읽었다. oracle 파일은 이 결과다. [2.625배의 첫 규칙](oracle-before-2.625.json)과 [교체 규칙](oracle-after-2.625.json)도 같은 허용 오차에 들었다.

웹에서 div를 244개 추가해 총 256개 노드로 조회했다. 소수 여백·패딩과 두 색상을 지정해 상세 값까지 포함하면 한도를 넘겼다. [기본 구조와 선택](large.json)은 보존됐다. [한 개 추가](extra.json)하면 이전 화면을 반환하지 않았다.

저장소 루트에서 `python3 -I -S spec/internal/evidence/x19-box-2026-12-28/verify.py`로 다시 비교한다.
