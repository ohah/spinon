# X16 · DOM 앱의 저장 결과와 새 실행

2026-12-29 · 0.1.0-draft · [비교 기준](../../../../plan/x16-dom-matrix.md) · [시나리오와 명령](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사) · [고정 순서](../../../../tools/conformance/dom-inputs.mjs)

## 보관한 전체 시나리오

Node 24.20.0과 Bun 1.4.2를 사용했다. [초기 여덟 시나리오](../s08-catalog-2026-12-28/README.md)의 파일 수와 해시, 플랫폼별 결과를 유지했다. [일반 모드](replay.json)와 [엄격 모드](strict.json)는 22개 폴더의 파일 1,422개와 비교기 29회를 확인했다. 행은 같았고 종료 코드는 각각 0과 2였다. 11개 시나리오 × 3개 플랫폼 중 21개 통과, 3개 불일치, 3개 부분 검증, 5개 판정 차단, 1개 해당 없음이다. 모바일의 기본 글꼴과 웹의 교체 중 터치 차이를 보존했다. [검사기 테스트](../../../../tools/conformance/check.test.mjs)는 원본 훼손·삭제와 검사기 누락 시 판정 제외, 뒤에 남은 독립 행의 검사, 잘못된 실행 모드와 장치 선택, Chrome 기준값 교체를 검사한다.

## 새로 빌드한 54개 앱

[실행기](../../../../tools/conformance/dom.mjs)에서 앱 빌드 전 Headless Chrome 159의 원본을 새로 얻었다. 모바일은 Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator다. Vite 8.3.1과 Rspack 2.2.7로 각 플랫폼의 React 19.2.8 문서 앱을 빌드했다. 앱별 초기 상태와 두 번의 실행 결과를 저장했다. [결과별 파일 수와 지문](matrix.json)에는 총 400개 파일이 들어 있다. 수집 시 실제 앱 산출물과 빌드 기록의 해시를 대조하고 보관 시에는 브라우저 원본과 빌드 보고, 화면과 트리만 복사했다. 화면 162개의 재검사는 PNG 헤더를 확인한다. 각 행은 고정한 입력에 대한 판정이며, 화면 전체 픽셀이나 실기기, 공개 API 지원을 판정하지 않는다.

| 시나리오 | 입력 | 항목 | Chrome | Android 두 번째 실행 | iOS 두 번째 실행 |
| --- | --- | ---: | --- | --- | --- |
| SC-DOM-001 | 관계와 순서 | 25 | [Vite](records/order/vite/chrome.json) · [Rspack](records/order/rspack/chrome.json) | [Vite](records/order/vite/android-run2.json) · [Rspack](records/order/rspack/android-run2.json) | [Vite](records/order/vite/ios-run2.json) · [Rspack](records/order/rspack/ios-run2.json) |
| SC-DOM-001 | 텍스트 대입 | 23 | [Vite](records/text/vite/chrome.json) · [Rspack](records/text/rspack/chrome.json) | [Vite](records/text/vite/android-run2.json) · [Rspack](records/text/rspack/android-run2.json) | [Vite](records/text/vite/ios-run2.json) · [Rspack](records/text/rspack/ios-run2.json) |
| SC-DOM-001 | 자식 교체와 편집 | 38 | [Vite](records/editing/vite/chrome.json) · [Rspack](records/editing/rspack/chrome.json) | [Vite](records/editing/vite/android-run2.json) · [Rspack](records/editing/rspack/android-run2.json) | [Vite](records/editing/vite/ios-run2.json) · [Rspack](records/editing/rspack/ios-run2.json) |
| SC-QUERY-001 | 자식 목록 | 28 | [Vite](records/collections/vite/chrome.json) · [Rspack](records/collections/rspack/chrome.json) | [Vite](records/collections/vite/android-run2.json) · [Rspack](records/collections/rspack/android-run2.json) | [Vite](records/collections/vite/ios-run2.json) · [Rspack](records/collections/rspack/ios-run2.json) |
| SC-QUERY-001 | 클래스 토큰 | 27 | [Vite](records/tokens/vite/chrome.json) · [Rspack](records/tokens/rspack/chrome.json) | [Vite](records/tokens/vite/android-run2.json) · [Rspack](records/tokens/rspack/android-run2.json) | [Vite](records/tokens/vite/ios-run2.json) · [Rspack](records/tokens/rspack/ios-run2.json) |
| SC-QUERY-001 | 선택자 | 21 | [Vite](records/selectors/vite/chrome.json) · [Rspack](records/selectors/rspack/chrome.json) | [Vite](records/selectors/vite/android-run2.json) · [Rspack](records/selectors/rspack/android-run2.json) | [Vite](records/selectors/vite/ios-run2.json) · [Rspack](records/selectors/rspack/ios-run2.json) |
| SC-QUERY-001 | 배율별 배치 | 17 | [Vite](records/layout/vite/chrome.json) · [Rspack](records/layout/rspack/chrome.json) | [Vite](records/layout/vite/android-run2.json) · [Rspack](records/layout/rspack/android-run2.json) | [Vite](records/layout/vite/ios-run2.json) · [Rspack](records/layout/rspack/ios-run2.json) |
| SC-EVENT-001 | 이벤트 전파 | 18 | [Vite](records/events/vite/chrome.json) · [Rspack](records/events/rspack/chrome.json) | [Vite](records/events/vite/android-run2.json) · [Rspack](records/events/rspack/android-run2.json) | [Vite](records/events/vite/ios-run2.json) · [Rspack](records/events/rspack/ios-run2.json) |
| SC-EVENT-001 | 합성 키와 포인터 | 37 | [Vite](records/inputs/vite/chrome.json) · [Rspack](records/inputs/rspack/chrome.json) | [Vite](records/inputs/vite/android-run2.json) · [Rspack](records/inputs/rspack/android-run2.json) | [Vite](records/inputs/vite/ios-run2.json) · [Rspack](records/inputs/rspack/ios-run2.json) |

## 중단과 재검증

첫 수집은 여섯 입력을 마친 뒤 layout의 Rspack 배율 3에서 Chrome 제어 소켓에 연결하지 못해 멈췄다. 같은 세션 이름으로 브라우저 종료와 재시작을 반복했다. [실패 기록](first-attempt.log)에는 실패 위치와 직접 오류를 남겼다. 실제로 어떤 프로세스가 소켓을 닫았는지는 확인하지 못했다. [배율마다 독립된 세션](../../../../packages/cli/scripts/check-dom.mjs)을 만들도록 수정하고 다른 디렉터리에서 아홉 입력을 모두 다시 시작했다. 첫 실행에서 성공한 항목은 새 결과에 섞지 않았다. 한 번의 성공으로 간헐적인 연결 실패가 전부 해소됐다고 판단하지 않는다.

저장소 루트에서 다음 명령을 사용한다. 새 앱 실행에는 [전용 기기 준비](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)가 필요하다.

```sh
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
node --test tools/conformance/check.test.mjs
node tools/conformance/dom.mjs --verify spec/internal/evidence/x16-dom-matrix-2026-12-29
```
