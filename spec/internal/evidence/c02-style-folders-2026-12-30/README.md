# C02 · 서로 다른 폴더의 같은 이름을 가진 스타일

2026-12-30 · [사전 대조](../../../../plan/c02-style-folders.md) · [명세](../../0134-style-import.md#하위-폴더의-스타일) · [입력](../../../../packages/cli/scripts/style-folders/fixture.mjs)

## 지연 JS에서 화면까지

macOS arm64, Node 24.20.0, Chrome 159.0.8154.113, Vite 8.3.1, Rspack 2.2.7의 프로덕션 문서 청크를 사용했다. Open을 누르면 ui/panel/show.js가 같은 폴더에서 두 파일을 가져온다.

- theme.css가 parts/theme.css를 가져온다. 자식이 세 폴더 위의 assets/fonts/face.ttf를 참조한다.
- card.module.css는 ../shared/card.module.css에서 icon을 조합한다. 같은 이름인 두 클래스가 각각 높이와 너비를 정하고 shared의 모듈이 ../../images/panel/tile.png를 배경에 넣는다. 두 파일의 적용 여부를 모두 확인할 수 있도록 구성했다.

[기존 커밋 52becae4a](before/result.json)에서는 전체 입력, 클래스만 있는 입력, App.css 안에서 하위 스타일을 가져오는 입력 모두 여섯 조합에서 BUILD였다. 루트의 CSS만 가져오는 대조군은 모두 성공했다. 실험 사이에 앞선 App.css가 남을 수 있어 각 조합과 대조군에 별개 폴더를 써서 다시 실행했고 결과는 같았다.

[변경 후 요청과 그래프](after/result.json)에서 첫 로드에는 스타일과 자원 요청이 없었다. 클릭하면 두 전역 파일과 ui/shared/spm-card.css, ui/panel/spm-card.css, 그림, 글꼴을 한 번씩 요청했다. [기준 HTML](after/reference.png)은 조합한 선언을 직접 썼다. [Vite](after/vite.png)와 [Rspack](after/rspack.png)은 240×190 캡처의 해시가 기준 HTML과 같았다. Ahem 20px 네 글자의 폭은 80px였다.

## 모바일 화면과 전송량

내장 앱을 임시 식별자로 설치하고 버튼 중앙을 탭했다. Open에서 자홍색 글자 띠가 없었다. Ready에서 네 모서리 안쪽의 빨강·초록·파랑·합성한 노랑과 글자 띠의 80×20 CSS px 크기를 검사했다. 위치와 길이의 허용 오차는 1 CSS px다.

| 기기·번들러 | 화면 | 원본 | 메타데이터 B | 본문 B | 합계 B |
| --- | --- | --- | ---: | ---: | ---: |
| Android 17 API 37 에뮬레이터 · Vite | [Open](android-vite/Open.png) · [Ready](android-vite/Ready.png) | [관찰](android-vite/observed.json) · [그래프](android-vite/manifest.json) | 3947 | 117 | 4064 |
| Android 17 API 37 에뮬레이터 · Rspack | [Open](android-rspack/Open.png) · [Ready](android-rspack/Ready.png) | [관찰](android-rspack/observed.json) · [그래프](android-rspack/manifest.json) | 4330 | 117 | 4447 |
| iOS 26.2 시뮬레이터 · Vite | [Open](ios-vite/Open.png) · [Ready](ios-vite/Ready.png) | [관찰](ios-vite/observed.json) · [그래프](ios-vite/manifest.json) | 3939 | 117 | 4056 |
| iOS 26.2 시뮬레이터 · Rspack | [Open](ios-rspack/Open.png) · [Ready](ios-rspack/Ready.png) | [관찰](ios-rspack/observed.json) · [그래프](ios-rspack/manifest.json) | 4322 | 117 | 4439 |

앱에 넣은 형식 1 매니페스트를 스냅샷 ID만 제외하고 변경 전송 비교에 쓴 원본과 대조했다. 진입 청크에는 CSS가 없고 지연 청크가 전역 스타일과 조합한 두 모듈을 참조한다. `styleSources`로 네 개의 하위 경로와 출력 주소를 대응시켰다. 각 결과의 sources와 owners는 빌드의 styleSources와 deferredStyles다.

[로컬 서명 묶음](../../../../tools/css-reference/script-style-packet.mjs)은 parts/theme.css의 색상 마지막 한 자리만 바꿨다. 변경된 한 객체의 내용과 해시를 원본 선언에서 다시 계산했다. Vite는 398,167바이트, Rspack은 481,510바이트를 재사용했다. 합계와 같은 한도로 기록하면 성공했고 한도를 1바이트 낮추면 Size로 거부됐다. 단말의 네트워크 트래픽과 실기기 설치, 업데이트 적용과 복구는 이번 측정 범위에서 제외했다.

## 재검사

```sh
node --test packages/cli/test/graph-style-folders.test.mjs
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-style-folders-2026-12-30 folders
```

[브라우저 실행기](../../../../packages/cli/scripts/asset-urls/capture.mjs)는 새 출력 경로, before 또는 after, folders를 받는다. before는 기존 소스에 실행기와 입력을 추가해 실행한다. after는 로컬 발행 도구가 필요하다. [모바일 실행기](../../../../packages/cli/scripts/asset-urls/mobile.mjs)에는 새 출력 경로, android 또는 ios, 번들러 이름, 테스트 기기 ID, idb 소켓 경로, folders를 준다. Android에서는 소켓 인자를 무시한다. iOS는 별도 시뮬레이터 집합을 지정한다. 표에 연결한 자료는 캡처와 관찰 기록, build 폴더의 manifest.json이다.
