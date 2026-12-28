# X16 · DOM과 상자 계산 및 관찰자 비교

2026-12-29 · 0.1.0-draft · [실행 계획](../../../../plan/x16-dom-observers.md) · [시나리오와 판정](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사) · [이전 14종](../x16-dom-containers-2026-12-29/README.md)

## 새 실행

한국 시각 07시 25분부터 07시 54분 33초까지 [e2ec2cd46](https://github.com/ohah/spinon/commit/e2ec2cd4691d888a6567a9cb5593a779b7ef18b1)의 앱 소스와 이번 검사기로 실행했다. 수집 중 별도로 반영한 macOS 개발 감시 변경은 앱 입력에 포함되지 않았다. macOS ARM64, Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 빌드다. 웹은 HeadlessChrome 159, Android는 17 API 37.1 ARM64 AVD, iOS는 iPhone 17 Pro iOS 26.2 Simulator다.

같은 입력 19종 497행을 두 번들러와 세 플랫폼의 앱 114개에서 확인했다. 앱마다 버튼을 두 번 눌렀다. 첫 화면과 입력 228회 뒤 화면을 합쳐 342장이다. 입력별 Chrome 기준을 새로 수집하고 보관한 기준과 비교했다. [실행 목록](matrix.json)은 화면과 빌드 보고 등 872개 파일을 확인한다.

| 추가 입력 | 비교한 내용 | 행 수 |
| --- | --- | ---: |
| [테두리 상자](records/containerbox/vite/chrome-2.625.json) | 여백, 제약과 실제 내용 크기를 반영한 크기 조건 | 18 |
| [일반 블록](records/containerflow/rspack/chrome-3.json) | 중간 블록의 자동 너비와 비율 기준, 변경 및 복원 | 18 |
| [계산 속성 열거](records/indices/vite/chrome.json) | 이름과 번호, 반복과 변경 시점 | 27 |
| [교차 관찰](records/margins/rspack/chrome-2.625.json) | 여백 문법과 뷰포트, 조상 창과 경계 접촉 | 42 |
| [기기 픽셀 관찰](records/pixels/vite/chrome-3.json) | 상자 위치와 배율에 따른 크기와 알림 수 | 21 |

## 보관 자료 재검사

[재현 모드](replay.json)는 종료 코드 0, [엄격 모드](strict.json)는 2다. 13개 시나리오의 자료 폴더 33개, 파일 2,199개와 검사기 호출 40건을 대조했다. 플랫폼별 판정은 통과 27개, 실패 3개, 부분 검증 3개, 차단 5개, 해당 없음 1개다. 기존 두 모바일의 기본 글꼴 이름과 기본 웹의 버튼 교체 중 클릭은 여전히 실패다. 새 관찰자 시나리오의 통과는 원래 실패를 상쇄하지 않는다.

[회귀 검사](../../../../tools/conformance/check.test.mjs)는 순서, 파일 누락과 배율 불일치를 포함한다. 14종 보관본을 19종 검사에 넣으면 containerbox가 없어 거부된다. 이전 모드로 자동 전환하지 않는다.

```sh
p=spec/internal/evidence
bun run test:conformance:dom --verify-original "$p/x16-dom-matrix-2026-12-29"
bun run test:conformance:dom --verify-style "$p/x16-dom-style-2026-12-29"
bun run test:conformance:dom --verify-containers "$p/x16-dom-containers-2026-12-29"
bun run test:conformance:dom --verify "$p/x16-dom-observers-2026-12-29"
bun run test:conformance
bun run test:conformance --strict
```

이 검사는 보관한 입력과 결과를 읽는다. 실기기, 모든 DOM·CSS 기능, OS 접근성 탐색, 최종 화면 표시 시점과 공식 지원 범위는 따로 판정한다.
