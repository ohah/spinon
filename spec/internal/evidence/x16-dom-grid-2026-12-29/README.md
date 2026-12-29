# X16 · 접근성 문자열과 문서 검색, 고정 Grid를 추가한 41종

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/x16-dom-grid.md) · [실행 방법](../../../0009-conformance-scenarios.md#dom-앱-일괄-검사)

## 같은 입력으로 빌드한 앱

[직전 36종](../x16-dom-observer-options-2026-12-29/README.md)의 954항목에 다섯 입력을 추가했다. 각 입력의 비교 기준은 수집 전에 개별 기능을 검사할 때 얻은 Chrome 원본이다. 실행기에서 사용한 이름과 비교 범위는 아래와 같다.

| 입력 | 항목 | 기준 |
| --- | ---: | --- |
| aria | 53 | [role과 ARIA 문자열의 읽기, 변경, 제거](../j10-aria-reflection-2026-12-29/README.md) |
| names | 21 | [문서의 이름 검색과 순서](../j10-document-names-2026-12-29/README.md) |
| containerline | 18 | [한쪽 선, 음수 선과 span](../c21-grid-lines-2026-12-29/README.md) |
| containerrepeat | 18 | [고정 길이 트랙의 반복](../c21-grid-repeat-2026-12-29/README.md) |
| containerimplicit | 18 | [고정 크기의 암시 트랙](../c21-grid-auto-tracks-2026-12-29/README.md) |

macOS ARM64, Rust 1.100.0, Node 24.20.0, Bun 1.4.2에서 React 19.2.8의 각 앱을 Vite 8.3.1과 Rspack 2.2.7로 빌드했다. Chrome 159, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 같은 앱을 실행했다.

[실행 목록과 지문](matrix.json)은 입력 41종, 1,082항목과 앱 246개를 담는다. 앱마다 초기 상태와 두 번의 입력 뒤를 확인했다. 총 입력 492회, 화면 738장이다. records에는 빌드 요약, 고정된 배율별 기대값, 관찰 결과, 화면과 ARIA 앱의 웹 접근성 원문을 합해 파일 1,910개가 있다.

## 실패 검출과 과거 기록

직전 자료를 41종 검사에 넣으면 aria가 없어 실패한다. 직전 자료 전용 --verify-options는 기존 36종의 954항목을 확인한다. 32·29·27·22·19·14·12·9종도 각 버전의 고정 입력으로 대조한다. Chrome 원본 변경과 누락, 화면 배율 오류와 [웹 접근성 이름](records/aria/rspack/web-run1.png.txt)만 달라진 경우도 검사한다.

[시나리오 재현](replay.json)은 13개 시나리오의 자료 63곳에서 파일 3,829개와 비교 71건을 대조했다. [엄격 결과](strict.json)는 세 플랫폼 총 39건 가운데 통과 28건, 실패 3건, 부분 확인 2건, 차단 5건과 해당 없음 1건이다. 모바일 기본 글꼴과 웹 버튼 교체 중 클릭 차이가 남았다. 보조 기술 사용자 경험, OS의 실제 표시 완료와 실기기 전체의 적합성은 이 검사로 판정할 수 없다.

```sh
p=spec/internal/evidence/x16-dom-grid-2026-12-29
bun run test:conformance:dom --verify "$p"
bun run test:conformance:dom --verify-options spec/internal/evidence/x16-dom-observer-options-2026-12-29
node --test tools/conformance/check.test.mjs
node tools/conformance/check.mjs --json
node tools/conformance/check.mjs --strict --json
```

마지막 명령은 미충족 항목이 남아 종료 코드 2를 반환한다.
