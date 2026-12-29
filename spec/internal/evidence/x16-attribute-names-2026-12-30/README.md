# X16 · HTML 속성 이름과 앱 비교

2026-12-30 KST · 0.1.0-draft · [판정 기준](../../../../plan/j10-html-attribute-names.md#x16에서-확인할-조건) · [시나리오](../../../0009-conformance-scenarios.md) · [실행 원본](../j10-attribute-names-2026-12-30/README.md)

SC-DOM-001에 속성 이름 32행과 같은 호스트에서 실행한 속성 목록 25행, 이름공간 28행, 사용자 데이터 24행, 복제 31행을 연결했다. 변경 전 Vite에서 실패한 모바일 앱과 웹, 변경 뒤 Vite와 Rspack의 결과를 함께 확인한다. 새로 수집한 범위는 이 다섯 종류다. 실기기와 41종 일괄 실행은 포함하지 않는다.

[내용 검사](../../../../tools/conformance/check.test.mjs)는 사본에서 ASCII 문자 분류, 문자열 변환 순서, 이전 iOS 실패 화면의 문구, Android 앱 입력 크기, DEX와 iOS 앱 코드의 해시, 웹 화면의 PNG 서명을 하나씩 바꾼다. 지문과 내용 검사 모두 차이를 감지하고 복원 뒤에는 다시 통과해야 한다. 기존 이름공간 조회의 첫 실패 기록도 계속 검사한다.

[직전 보고서](../x16-readonly-2026-12-30/replay.json)에 비해 경로 1개, 설명 문서 외 파일 280개와 명령 6개가 늘었다. SC-DOM-001은 경로 13개, 파일 1,216개와 명령 25개다. 나머지 13개 시나리오는 같다.

총 경로 82개, 파일 7,033개와 명령 111개를 검사한다. [기본 재현](replay.json)의 종료 코드는 0이다. [엄격 판정](strict.json)은 2다. 통과 31건, 실패 2건, 부분 3건, 판정 차단 5건과 해당 없음 1건을 유지한다. 두 모바일의 기본 글꼴 이름이 Chrome과 달라 CSS 비교는 계속 실패한다.

```sh
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```
