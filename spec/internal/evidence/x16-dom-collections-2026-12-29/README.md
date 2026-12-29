# X16 · 요소 삽입과 자손 검색을 포함한 29종

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/x16-dom-collections.md) · [일괄 실행 명령](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)

## 문서 앱의 실행 결과

[직전 27종](../x16-dom-clips-2026-12-29/README.md)과 [요소·텍스트의 안팎 삽입 31행](../j10-adjacent-2026-12-29/README.md), [태그와 클래스 이름으로 찾는 실시간 목록 26행](../j10-descendants-2026-12-29/README.md)을 [같은 실행](matrix.json)에서 대조했다.

macOS ARM64, Node 24.20.0, Bun 1.4.2, Rust 1.100.0에서 React 19.2.8 문서를 Vite 8.3.1과 Rspack 2.2.7로 각각 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 각 앱의 초기 화면과 두 번의 입력 결과를 확인했다. 29종의 788행을 여섯 조합에서 실행해 앱 174개, 입력 348회와 화면 522개를 기록했다. [입력 정의](../../../../tools/conformance/dom-inputs.mjs) · [실행 및 보관본 검증](../../../../tools/conformance/dom.mjs)

## 기존 기록과 엄격 판정

[재현](replay.json)과 [엄격 판정](strict.json)은 13개 시나리오의 자료 폴더 45개, 파일 2,917개와 검사 52개를 다룬다. 39개 판정 중 통과 27개, 실패 3개, 일부 확인 3개, 차단 5개, 해당 없음 1개다. 모바일 두 플랫폼의 기본 글꼴과 웹에서 교체된 버튼의 클릭 차이가 남았다. 입력과 표시 프레임 연결, Android 접근성 전환, 비동기 완료와 표면 영구 손실에 대한 판정도 남아 있다. 실제 기기에서 검증하지 않았다.

```sh
p=spec/internal/evidence/x16-dom-collections-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-clips spec/internal/evidence/x16-dom-clips-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```

마지막 명령은 종료값 2를 반환한다. 이전 27종은 명시한 인자로만 검사한다. 보관본의 입력이 누락되면 이전 형식으로 대체하지 않는다. 최신 명령에 직전 27종의 원본을 넘기면 adjacent 폴더 누락으로 종료값 1이 나왔다. [저장소 회귀 검사](../../../../tools/ci/regression.sh)에는 29종 전체 재검사를 추가했다.
