# X16 · 문서 노드, 이벤트, 표시 유형과 교차 임계값을 포함한 36종

2026-12-29 · 0.1.0-draft · [비교 기준](../../../../plan/x16-dom-observer-options.md) · [실행 방법](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)

## 같은 입력으로 만든 문서 앱

[직전 32종](../x16-dom-observer-delivery-2026-12-29/README.md)에 [문서 안의 복사와 분리](../j10-document-nodes-2026-12-29/README.md) 23행, [사용자 정의 이벤트](../j12-custom-event-2026-12-29/README.md) 26행, [계산된 표시 유형](../c29-computed-display-2026-12-29/README.md) 19행과 [교차 임계값](../j12-observer-options-2026-12-29/README.md) 30행을 더했다. [일괄 실행 결과](matrix.json)에 있는 36종 954행은 이번에 새로 실행했다.

macOS ARM64, Node 24.20.0, Bun 1.4.2와 Rust 1.100.0에서 React 19.2.8 앱을 Vite 8.3.1과 Rspack 2.2.7로 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator의 여섯 조합을 사용했다. 앱 216개에 두 번씩 총 432회 입력했다. 최초 화면을 포함한 PNG 648장과 단계별 트리, 앱 및 브라우저 기준 등 1,668개 파일을 보관했다. [입력 목록](../../../../tools/conformance/dom-inputs.mjs) · [검사 도구](../../../../tools/conformance/dom.mjs)

## 기록 누락과 버전 구분

이전 32종을 현재 검사에 넣으면 첫 추가 항목인 owners가 없어 실패한다. 32종 전용 옵션에서는 856행을 재현했다. 29·27·22·19·14·12·9종도 각 버전의 고정 입력으로 재검사한다. 시나리오 문서에 이전 입력 개수와 엄격 판정 링크가 다시 나타난 문제를 고쳤다. 검사 목록에서 계산한 행과 앱 수, CI의 최신 경로와 이전 검사 옵션을 문서에서도 대조한다.

## 보관 기록의 엄격 판정

[재검사](replay.json)와 [엄격 판정](strict.json)은 13개 시나리오의 폴더 56개, 파일 3,426개와 검사 63개를 다룬다. [누르는 동안 교체한 버튼](../s08-replaced-frame-2026-12-29/README.md)과 [iOS의 취소 및 중복 종료](../s08-ios-cancel-2026-12-29/README.md)는 이전 실행의 원본을 검증한다. iOS의 취소 결과를 빼면 해당 시나리오의 판정을 무효화한다.

39개 판정 중 통과 28개, 실패 3개, 일부 확인 2개, 차단 5개, 해당 없음 1개다. 실패 항목은 모바일 기본 글꼴 두 건과 웹에서 교체 도중 발생한 클릭이다. 모바일의 모든 취소 프레임과 Android의 중복 종료, 비동기 완료와 영구 표면 손실 정책은 별도로 확인한다. 이 결과로 실기기와 전체 웹 호환 범위를 판정하지 않는다.

```sh
p=spec/internal/evidence/x16-dom-observer-options-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-delivery spec/internal/evidence/x16-dom-observer-delivery-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```

마지막 명령은 미충족 항목이 남아 종료 코드 2를 반환한다.
