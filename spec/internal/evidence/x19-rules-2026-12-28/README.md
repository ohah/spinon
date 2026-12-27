# X19 · 선택한 제목의 선언별 우선순위

2026-12-28 KST. [사전 비교](../../../../plan/x19-css-rules.md) · [계약](../../0117-source-locations.md#선택한-요소의-css-선언)

[예제](../../../../packages/cli/examples/components/App.jsx)의 App.css를 [첫 규칙](before.css)으로 바꾸고 dev --pick에서 제목을 눌렀다. [중요도를 제거](after.css)한 뒤 선택 해제와 재선택을 확인했다. Android 37.1 arm64 AVD에서는 adb input tap 173 235, iPhone 17 Pro iOS 26.2 Simulator에서는 idb ui tap 64 107을 썼다. Chrome 159에서는 .title을 클릭하고 element.matches와 getComputedStyle로 기준을 얻었다. 각 플랫폼을 Vite 8.3.1과 Rspack 2.2.7로 실행했다.

| 대상 | 첫 글자색 | 교체 후 글자색 | 글자 크기 |
|---|---|---|---|
| Chrome·Android·iOS, 두 번들러 | 6행 #0088aa | 5행 #226644 | 두 세대 모두 5행 28px |

제목에는 3~6행이 맞았다. 첫 색상에는 중요도, 두 번째에는 명시도와 작성 순서가 영향을 줬다. 7행은 다른 요소를 가리킨다. 각 플랫폼·번들러 폴더에 화면과 CLI·MCP 응답을, 루트에 번들러별 Chrome 대조값을 보존했다. 실기기와 복합 선택자는 이 결과에 포함하지 않는다.

저장소 루트에서 `python3 -I -S spec/internal/evidence/x19-rules-2026-12-28/verify.py`를 실행하면 매번 10개 선언의 위치와 적용 결과, 이전 화면 거절을 확인한다.
