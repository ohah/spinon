# X01·X20·C16 · 글꼴, 대체 글꼴과 빌드 파일 대조

2026-12-28 · 0.1.0-draft · [사전 기준](../../../../plan/x01-graph-fonts.md) · [입력과 계약](../../0132-graph-fonts.md)

[실행기](../../../../packages/cli/scripts/check-embedded.mjs)는 새 출력 경로, 전용 Android AVD 일련번호, 전용 iOS 시뮬레이터 UDID, idb 소켓, vite 또는 rspack, 28, font 또는 control 순으로 인자를 받는다. SPINON_SIM_DEVICE_SET을 지정하고 Node 24.20.0, React 19.2.8의 같은 프로젝트에 [Ahem](../../../../tests/fixtures/resources/c15/Ahem.ttf)을 넣었다. 화면과 OS 트리는 각 디렉터리의 플랫폼-단계 이름으로 저장했다. Chrome 159는 HTTP CSS·TTF 요청과 DOM, 모바일은 바이너리의 매니페스트·객체와 OS 트리를 확인했다.

| 조건 | 웹 | Android 37.1 ARM64 AVD | iPhone 17 Pro iOS 26.2 시뮬레이터 | 화면 픽셀 |
| --- | --- | --- | --- | --- |
| Vite 8.3.1 | [분석](vite/web-analysis.json) | [분석](vite/android-analysis.json) | [분석](vite/ios-analysis.json) | [8단계](vite/pixels.txt) |
| Rspack 2.2.7 | [분석](rspack/web-analysis.json) | [분석](rspack/android-analysis.json) | [분석](rspack/ios-analysis.json) | [8단계](rspack/pixels.txt) |
| Vite 글꼴 생략 | [탭](control/web-tap.json) | [복귀](control/android-resumed.json) | [복귀](control/ios-resumed.json) | [8단계](control/pixels.txt) |

[파일 대조](../../../../packages/cli/scripts/check-graph-analysis.mjs)에 원본 출력 디렉터리 두 개를 넘겨 논리 파일 48개의 SHA-256과 길이, 종류별 개수와 합계, 단계 시간, 소스맵의 대상 이름과 웹 내장 PNG를 확인했다. Vite 청크는 2개, Rspack은 3개였다. 글꼴은 21,768바이트, 웹 CSS는 957바이트, 모바일 CSS는 913바이트였다. [픽셀 검사](../../../../packages/cli/scripts/check-font.swift)는 디렉터리를 인자로 받고 대조군에만 control을 추가한다. 단색 행은 글자색 범위 안에서 양 끝 사이의 92% 이상이 채워져야 한다. 웹과 iOS는 폭 80→120 CSS px, Android는 79.62→119.62였다. 모바일은 복귀 뒤 두 번째 폭을 유지했다.

글꼴을 빼고 실행했을 때 [Android 최초 실행](before/android.txt)에서 JS는 성공했지만 장면 생성에 실패해 화면 검사가 중단됐다. 로그의 끝은 잘려 있다. [해당 매니페스트](before/android-manifest.json)에는 글꼴이 없다. 미등록 이름을 거부하던 텍스트 경로에 시스템 대체 처리를 추가하고 [고정 레지스트리와 분리](../../../../crates/spinon-text-layout/src/tests/engine_boundaries.rs)했다. 같은 입력의 대조군 세 환경 모두 X가 나타나고 단색 행은 0개였다. [빌드 회귀 검사](../../../../packages/cli/test/graph-font.test.mjs)로 이스케이프를 나눠 읽는 CSS 규칙의 누락도 수정했다. 이 결과는 실기기나 모든 글꼴의 렌더링 일치를 뜻하지 않는다.
