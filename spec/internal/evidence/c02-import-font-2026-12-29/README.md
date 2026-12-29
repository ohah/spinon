# C02 · 가져온 CSS가 선언한 글꼴

2026-12-29 · 0.1.0-draft · [사전 기준](../../../../plan/c02-import-font.md) · [스타일 참조](../../0134-style-import.md) · [로컬 글꼴](../../0132-graph-fonts.md)

## 입력과 관찰

CSS 파일을 가져오면 같은 앱의 최상위 @font-face 하나도 빌드 단계에서 거절됐다. 수정 전 [재현 검사](../../../../packages/cli/test/graph-import-font.test.mjs) 4개가 실패했다. 이제 선언한 파일의 가져오기 다음에만 글꼴을 연결한다. 중복 선언, 잘못된 이름·형식과 경로, 가져오기 순서와 크기, CRLF를 포함한 오류 위치도 검사한다.

macOS ARM64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0과 React 19.2.8을 사용했다. Vite 8.3.1과 Rspack 2.2.7로 App.css와 theme.css에 각각 한 번 선언한 문서 앱을 빌드했다. 두 자식 파일과 손자 파일을 포함한 스타일 네 개, [Ahem](../../../../tests/fixtures/resources/c15/Ahem.ttf), 이미지와 지연 평가하는 모듈을 사용한다. 웹은 CSS 원문과 TTF를 요청하고 모바일은 선언 위치의 주소 주석과 객체를 사용한다. 화면에 표시한 X 네 글자가 탭 뒤 여섯 글자로 바뀐다.

| 대상 | 처음의 폭 | 탭 뒤의 폭 | 복귀 뒤의 폭 | 채워진 줄 |
|---|---:|---:|---:|---:|
| Chrome 159 | 80px | 120px | 검사 대상 밖 | 20 |
| Android 17 API 37.1 ARM64 AVD | 209px | 314px | 314px | 52 |
| iPhone 17 Pro iOS 26.2 Simulator | 240px | 360px | 360px | 60 |

표는 PNG 픽셀 수다. 배율 1, 2.625와 3으로 나눈 폭은 기대한 80·120 CSS px에서 0.4px 이내다. 선언 위치와 번들러를 바꿔도 네 경우의 결과가 모두 같았다. [Vite 자식](vite-nested-font/pixels.txt) · [Vite 루트](vite-root-font/pixels.txt) · [Rspack 자식](rspack-nested-font/pixels.txt) · [Rspack 루트](rspack-root-font/pixels.txt). [글꼴 없는 대조군](../x01-font-2026-12-28/control/pixels.txt)은 여덟 화면 모두 위 기준에 미달했다.

## 로컬 서명과 복구

[서명 앱](../../../../packages/cli/scripts/check-ota-app.mjs)은 세 CSS 파일 중 theme.css에서 spacing.css를 가져오고 같은 곳에서 글꼴을 선언했다. 최초 A, 정상 B와 재시작, 변조와 재전송 거절, JS 예외·시간 초과·준비 전 종료 뒤 B 복구, 다음 후보 F와 상태 파일 손상 뒤 내장 A 복귀를 검사했다. 각 앱 21단계에서 버튼 위치, 텍스트, 실패 내역, 글꼴 폭과 채운 줄 수를 확인했다. B에서 F로 옮길 때 여백을 바꾼 spacing.css 한 객체만 전송했다.

| 번들러 | 재사용한 객체 수 | Android 전송량 | iOS 전송량 | 픽셀 원본 |
|---|---:|---:|---:|---|
| Vite | 5 | [2,819 B](ota/vite/android/result.json) | [2,811 B](ota/vite/ios/result.json) | [42장](ota/vite/pixels.txt) |
| Rspack | 6 | [3,203 B](ota/rspack/android/result.json) | [3,195 B](ota/rspack/ios/result.json) | [42장](ota/rspack/pixels.txt) |

시험용 키와 설치 파일은 저장소에 넣지 않았다. [화면 수집기](../../../../packages/cli/scripts/check-embedded.mjs)에서 nested-font 또는 root-font를 지정한다. [픽셀 검사](../../../../packages/cli/scripts/check-font.swift)는 서명 앱의 경우 ota 다음에 [정해진 21개 이름](../../../../tools/ci/update-result.mjs)을 쓴다. 다음 명령은 저장한 자료에서 PNG를 직접 읽어 폭과 색을 계산하고 그래프의 참조 순서와 해시를 대조한다. 글꼴 누락·대체·재전송, 재사용 수와 복구 뒤 문자 변경도 감지한다.

```sh
node packages/cli/scripts/verify-import-font.mjs spec/internal/evidence/c02-import-font-2026-12-29
```

Rust 전체 릴리스 검사에서 문서 조사와 로컬 업데이트를 켜고 2,705개 통과, 실패 0개, 제외 4개를 확인했다. 실제 기기, 여러 글꼴, 전체 CSS Modules와 운영용 네트워크 배포는 이 결과에 포함하지 않는다.
