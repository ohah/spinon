# C02 · 하위 폴더의 배경 그림과 지연 스타일의 글꼴

2026-12-30 · [사전 비교와 판정](../../../../plan/c02-asset-paths.md) · [계약](../../0134-style-import.md#그림과-글꼴의-상대-주소) · [입력](../../../../packages/cli/scripts/asset-urls/fixture.mjs)

## 첫 화면에서 버튼을 누른 뒤까지

macOS arm64, Node 24.20.0, Chrome 159.0.8154.113, 문서 렌더러, Vite 8.3.1과 Rspack 2.2.7의 프로덕션 청크로 비교했다. App.css가 없는 앱에서 Open을 누르면 panel.js가 theme.css를 가져온다. 배경은 images/panel/tile.png이고 theme.css가 가져오는 type.css가 assets/fonts/face.ttf를 선언한다.

- [변경 전](before/result.json) 169c7ac90에서는 그림만, 글꼴만, 둘을 함께 쓰는 입력이 웹과 두 모바일 대상에서 모두 BUILD였다. 기존 경로인 루트의 face.ttf도 진입 CSS가 없으면 모바일에서 거부했다.
- [변경 후](after/result.json) 웹에서는 첫 요청에 두 CSS와 두 자원이 없었다. 누른 뒤 네 파일을 한 번씩 요청했다. [기준 HTML](after/reference.png), [Vite](after/vite.png), [Rspack](after/rspack.png)의 240×190 화면은 SHA-256이 같았다. 글꼴 로딩을 기다린 뒤 Range로 측정한 XXXX는 모두 80px였다.
- 모바일은 임시 식별자의 내장 앱을 설치하고 실제 버튼 중앙을 탭했다. 네 앱 모두 최초 화면에는 자홍색 띠가 없었다. Ready에서 버튼 너비는 120이고 아래 48×48 그림 네 모서리 안쪽에서 빨강, 초록, 파랑, 흰 바탕 위에 합성한 노랑을 확인했다. 글자 띠는 80×20 CSS px에 오차 1px 이내였다. 스크린샷의 해시, 접근성 좌표와 배율을 같이 검사한다.

| 기기와 번들러 | 관찰과 매니페스트 | 전환 전후 | 메타데이터 B | 본문 B | 전송 합계 B |
| --- | --- | --- | ---: | ---: | ---: |
| Android 17 API 37 에뮬레이터 · Vite | [관찰](android-vite/observed.json) · [그래프](android-vite/manifest.json) | [Open](android-vite/Open.png) · [Ready](android-vite/Ready.png) | 2945 | 80 | 3025 |
| Android 17 API 37 에뮬레이터 · Rspack | [관찰](android-rspack/observed.json) · [그래프](android-rspack/manifest.json) | [Open](android-rspack/Open.png) · [Ready](android-rspack/Ready.png) | 3328 | 80 | 3408 |
| iOS 26.2 시뮬레이터 · Vite | [관찰](ios-vite/observed.json) · [그래프](ios-vite/manifest.json) | [Open](ios-vite/Open.png) · [Ready](ios-vite/Ready.png) | 2937 | 80 | 3017 |
| iOS 26.2 시뮬레이터 · Rspack | [관찰](ios-rspack/observed.json) · [그래프](ios-rspack/manifest.json) | [Open](ios-rspack/Open.png) · [Ready](ios-rspack/Ready.png) | 3320 | 80 | 3400 |

## 서명한 로컬 변경 묶음

앱의 매니페스트를 스냅샷 식별자만 제외하고 전송 비교에 쓴 원본과 대조했다. 진입 청크에는 스타일이 없고 지연 청크가 theme.css를 소유한다. theme.css는 type.css와 그림을, type.css는 글꼴만 참조한다. 그래프 형식은 1, runtimeId는 `runtime:0.1.0:chunk-styles`다.

같은 주소의 PNG 한 장에서 왼쪽 위 색을 바꾼 뒤 객체 주소와 [로컬 서명 묶음](../../../../tools/css-reference/script-style-packet.mjs)을 검사했다. Vite는 397,760바이트, Rspack은 480,801바이트를 재사용했다. 네 경우 모두 표의 합계로 전송 한도를 지정하면 기록됐고 1바이트 줄이면 Size로 거부됐다. 합계는 이 입력에서 생성한 파일의 길이다. 네트워크 헤더, 실서비스 전송, 실기기 동작과 업데이트 적용 후 복구는 측정하지 않았다.

## 다시 확인하기

```sh
node --test packages/cli/test/graph-style-assets.test.mjs
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-asset-paths-2026-12-30
```

[비교 실행기](../../../../packages/cli/scripts/asset-urls/capture.mjs)는 새 출력 경로와 before 또는 after를 받는다. before는 기존 소스 169c7ac90에 실행기와 입력만 추가해 실행했다. after에는 Chrome과 로컬 배포 도구가 필요하다. [모바일 실행기](../../../../packages/cli/scripts/asset-urls/mobile.mjs)는 새 출력 경로, android 또는 ios, 번들러 이름, 테스트 기기 ID, iOS용 idb 소켓 경로를 순서대로 받는다. iOS는 별도 시뮬레이터 집합을 지정한다. 여기에는 각 실행의 화면과 관찰값, build 폴더에서 복사한 manifest.json을 보관한다.
