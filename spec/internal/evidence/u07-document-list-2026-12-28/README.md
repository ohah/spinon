# 1만 행의 스크롤·행 갱신과 접근성 사각형

2026-12-28 KST · [사전 판정](../../../../plan/u07-document-list.md) · [계약](../../0112-document-list.md) · [앱](../../../../packages/cli/examples/list/App.jsx) · [빌드 해시](build.sha256)

`node packages/cli/src/main.mjs build --project packages/cli/examples/list --platform web --out <새 경로>`를 실행했다. Android는 android, iOS는 ios와 --bundler rspack으로 빌드했다. 개발 서버를 거치지 않은 앱이다. 행 높이를 순서대로 직접 합산해 비교하려면 `python3 verify.py`를 실행한다. 웹은 모든 마운트 행의 번호와 버튼 시작 위치를 일치시킨다. 모바일은 접근성 트리의 순서·이름과 보이는 컨트롤의 위아래 위치를 1물리픽셀 이내로 대조한다.

## Chrome 159

[위치와 포함 행](web.json)에서 400×740 첫 [화면](web-initial.png)은 11행, 5,555px로 [이동](web-middle.png)하면 65~78번의 14행이다. [70번 클릭](web-selected.png) 뒤 스크롤 위치는 같고 71번 버튼 y는 331에서 379로 바뀐다. 전체 높이는 840,000에서 840,048로 늘었다. [끝](web-end.png)에서 10,000번까지 보이고, [320×400](web-resize.png)에서 9행, [처음 복귀](web-return.png)에서 7행을 생성했다.

## 모바일

- Android API 37.1 arm64 AVD, 1080×2209 표면, 배율 2.625, 상단 128픽셀. adb input swipe 900 2110 900 350 165로 밀고 두 번째는 120ms 대기 후 (500,1040)을 눌러 멈췄다. 이후 같은 위치를 별도로 탭했다.
- iPhone 17 Pro iOS 26.2 Simulator, 1206×2334 표면, 배율 3, 상단 62포인트. idb ui swipe 317 749 317 147 --duration 0.19 --delta 55로 밀고 두 번째는 100ms 대기 후 (201,410)을 눌러 멈췄다. 이후 같은 위치를 별도로 탭했다. 두 플랫폼 모두 두 번 역방향으로 밀어 맨 위에 복귀했다.

| 단계 | Android 화면과 트리 | iOS 화면과 트리 |
| --- | --- | --- |
| 처음 | [화면](a-start.png) · [트리](a-start.xml) · [제출](a-start.log) | [화면](i-start.png) · [트리](i-start.json) · [제출](i-start.log) |
| 관성 정지 | [3,892px](a-fast.png) · [18~28](a-fast.xml) · [제출](a-fast.log) | [3,433px](i-fast.png) · [14~23](i-fast.json) · [제출](i-fast.log) |
| 다음 드래그 도중 터치 | [선택 없음](a-stop.png) · [31~41](a-stop.xml) | [선택 없음](i-stop.png) · [24~33](i-stop.json) · [제출](i-stop.log) |
| 탭 | [35번 펼침](a-selected.png) · [트리](a-selected.xml) · [제출](a-selected.log) | [28번 펼침](i-selected.png) · [트리](i-selected.json) · [제출](i-selected.log) |
| 역방향 | [화면](a-back.png) · [트리](a-back.xml) · [제출](a-back.log) | [화면](i-back.png) · [트리](i-back.json) · [제출](i-back.log) |
| 처음 복귀 | [화면](a-return.png) · [트리](a-return.xml) · [제출](a-return.log) | [화면](i-return.png) · [트리](i-return.json) · [제출](i-return.log) |

- Android는 중간 터치로 취소한 관성에 종료 로그를 남기지 않는다. 이어서 탭한 장면의 6,699px을 중단 시점 트리에도 적용해 대조했다. iOS는 중단과 탭에서 5,818px이다. 두 플랫폼에서 선택 후 총높이는 840,048px이고 돌아왔을 때 위치는 0이다.
- 수정 전 Android에서 잘린 버튼의 접근성 영역이 상태 표시줄까지 뻗었다. 새 트리에서 맨 위 y는 128, 아래 끝은 최대 2,337이다. iOS는 pan 누적 변위를 매번 초기화해 관성이 이어지지 않던 증상을 누적 픽셀 차분으로 수정했다.
- React 개발·프로덕션 각각 21개, CLI 38개, Rust fmt·workspace와 GPU Clippy, runtime 선별 25개·버튼 6개, FFI GPU 44개·fixture 203개를 통과했다. 호스트 V8을 요구하는 기존 3개는 제외됐다. 실기기·TalkBack·VoiceOver와 프레임 시간은 검증하지 않았다.
