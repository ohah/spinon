# X16 · 세로 Flex와 Grid, 크기 관찰 변경을 포함한 32종

2026-12-29 · 0.1.0-draft · [사전 비교 기준](../../../../plan/x16-dom-observer-delivery.md) · [실행 방법](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)

## 같은 입력으로 만든 문서 앱

[직전 29종](../x16-dom-collections-2026-12-29/README.md)에 [세로 Flex](../c21-column-containers-2026-12-29/README.md) 18행, [Grid 트랙과 정렬](../c21-grid-containers-2026-12-29/README.md) 18행, [크기 콜백 도중 해제와 재등록](../j12-resize-batches-2026-12-29/README.md) 32행을 추가했다. [전체 결과](matrix.json)에는 이번 실행에서 얻은 기록만 넣었다.

macOS ARM64, Node 24.20.0, Bun 1.4.2와 Rust 1.100.0에서 React 19.2.8 앱을 Vite 8.3.1과 Rspack 2.2.7로 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 32종 856행을 여섯 조합 모두 확인했다. 앱 192개에 두 번씩 총 384회 입력했다. 최초 화면 포함 576장의 PNG와 단계별 트리, 앱과 기준 브라우저 정보를 보관했다. [입력 목록](../../../../tools/conformance/dom-inputs.mjs) · [검사 도구](../../../../tools/conformance/dom.mjs)

## 버전 구분과 엄격 판정

29종 자료를 최신 검사에 넣으면 첫 추가 입력인 containercolumn이 없어 실패한다. 29종 전용 옵션에서는 788행을 정상적으로 재현했다. 이전 27·22·19·14·12·9종도 각 버전의 고정 입력으로 구분한다.

[기존 자료 재검사](replay.json)와 [엄격 판정](strict.json)은 13개 시나리오의 폴더 50개, 파일 3,184개와 검사 57개를 다룬다. 39개 판정 중 통과 28개, 실패 3개, 일부 확인 2개, 차단 5개, 해당 없음 1개다. 모바일 기본 글꼴 두 건과 웹의 교체 중 클릭이 실패했다. 모바일에서 취소와 교체 도중의 프레임, 비동기 완료와 영구 표면 손실 정책은 별도로 확인한다. 이 기록은 실기기 검증이나 전체 웹 지원을 뜻하지 않는다.

```sh
p=spec/internal/evidence/x16-dom-observer-delivery-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-collections spec/internal/evidence/x16-dom-collections-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```

마지막 명령은 미충족 항목이 남아 종료 코드 2를 반환한다.
