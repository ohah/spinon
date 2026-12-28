# X02·X03 · 독립 빌드와 청크 개발 앱

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/x02-x03-plugin-builds.md) · [계약과 예제](../../../api/plugins.md)

Node 24.20.0, React 19.2.8, Chrome 159, Android 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 시뮬레이터를 사용했다. 두 실행기에 새 출력 경로, 전용 AVD 일련번호, 전용 시뮬레이터 UDID, idb 소켓과 번들러 이름을 넘기고 SPINON_SIM_DEVICE_SET을 지정했다.

## 독립 프로덕션 빌드

[문서 앱 실행기](../../../../packages/cli/scripts/check-embedded.mjs)의 마지막 인자는 28 font plugin이다. 프로젝트 생성 후 번들러를 직접 호출했다. [파일 검증](../../../../packages/cli/scripts/check-graph-analysis.mjs)으로 각 출력의 7개 또는 9개 논리 파일을 대조했다. [CLI의 같은 입력](../x01-font-2026-12-28/README.md)과 나란히 비교한 결과, 소요 시간을 제외한 분석 JSON과 임시 snapshotId를 제외한 모바일 그래프 JSON이 일치했다. 앱 설치 ID와 네이티브 파일 자체의 동일성을 요구하지 않았다.

| 번들러 | 웹 | Android | iOS | 화면 띠 |
| --- | --- | --- | --- | --- |
| Vite 8.3.1 | [출력](vite/web-analysis.json) | [그래프](vite/android-manifest.json) | [그래프](vite/ios-manifest.json) | [8단계](vite/pixels.txt) |
| Rspack 2.2.7 | [출력](rspack/web-analysis.json) | [그래프](rspack/android-manifest.json) | [그래프](rspack/ios-manifest.json) | [8단계](rspack/pixels.txt) |

## 청크 개발 서버

[개발 실행기](../../../../packages/cli/scripts/check-hot.mjs)의 마지막 인자는 chunks다. 첫 화면 대기 → 추가를 눌러 A → 잘못된 구문을 저장해도 A → 구문 수정 후 새 인스턴스 대기 → 추가를 눌러 B → CSS 변경 뒤 새 인스턴스 대기 → 다시 B를 확인한다. 탭마다 같은 모듈을 두 번 요청한다. 모바일은 OS 트리의 버튼을 누르고 웹은 agent-browser로 클릭했다.

| 번들러 | 웹 | Android | iOS |
| --- | --- | --- | --- |
| Vite | [7단계](vite/dev/web.json) | [7단계](vite/dev/android.json) | [7단계](vite/dev/ios.json) |
| Rspack | [7단계](rspack/dev/web.json) | [7단계](rspack/dev/android.json) | [7단계](rspack/dev/ios.json) |

- 첫 개발 웹 앱은 빈 화면이었다. Vite 감시기가 시작된 프로세스의 개발 JSX가 프로덕션 런타임의 정의되지 않은 jsxDEV를 호출했다. 변환에 프로덕션 모드를 명시하고 [회귀 검사](../../../../packages/cli/test/plugins.test.mjs)에 넣었다. 이전 세대 청크와 목록에 없는 원본 파일은 404, 현재 세대의 app.js.map은 200이었다.
- 첫 위치 검사 중 iOS 마지막 탭 후 [이전 조회 기록](before/ios.json)과 [STALE 응답](before/stale.json)을 보존했다. OS 문구 확인과 조사 명령의 제출 확인 시점은 다를 수 있다. 검사기에서 같은 세대의 STALE만 최대 5초 동안 재조회한다. 재조회 횟수가 양수이면 단계의 pending에 남긴다. 최종 대조에서는 여섯 조합의 42단계에서 한 번 재조회했다. 제품의 일시적인 조회 불가가 사라졌다고 판정하지 않는다.
- [모듈 위치 검사](../../../../packages/cli/test/runtime.test.mjs)와 [C++ 파일 경계](../../../../packages/cli/test/mobile-document.test.mjs)를 확인했다. 빌드 오류는 label.js 1행 22열, 탭 뒤 콘솔은 세대마다 label.js 1행 9열 한 번이다. 콘솔의 문자열 인수는 기록하지 않았다. 일반 기기, 원격 서버, 임의 플러그인 혼합과 모든 예외 위치는 별도다.
