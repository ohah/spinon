# C11.4 `px - %` PR 변경분 실패 관점 검토 · 30개

**검토 대상:** PR 제출 후보 78개 경로의 staged binary diff SHA-256 `eb4ba7bf9b90604094ea16f1b3472ec027364f95b0f8d14996cd4a77aff4be6f`.

**구현 코드 대상:** [구현/runtime 검토 20개](./implementation-runtime-review-20.md)가 별도 코드 diff SHA-256 `ed22fb34585192f6e009ee88977d53ab620b83f4f36a08d5d21fedf6c75d1054`를 대상으로 한다.
**범위:** 코드, 계획·공식 문서, 사전 비교·실행 근거, fixture 산출물 경계 및 Tailnet 미리보기 기록을 각각 다른 실패 관점으로 검토했다. 이 파일은 hash의 자기 참조를 피하려고 78개 변경 경로 해시에서 제외했으며, 아래 검토 기록 자체도 별도로 확인했다.

| # | 실패 관점 | 결과 |
|---:|---|---|
| 1 | 지원 범위가 전체 CSS `calc()`, 전체 Grid 또는 C11.4 완료로 넓혀지는가? | 통과. 계획·공식 상태·PR 전 표기가 제한 AST와 기존 Root HTML topology에 고정돼 있다. |
| 2 | Cascade에서 RuntimeSession까지 구현 계층 하나가 빠져 연결 없는 테스트가 되는가? | 통과. cascade snapshot/incremental allowlist, style projection, LayoutInput/layout, RuntimeSession과 opt-in platform adapter가 변경 경로에 포함된다. |
| 3 | `calc(20px - 20%)`의 실제 Stylo AST가 사전 계약과 다른데 하드코딩된 기대값으로 숨기는가? | 통과. 양 source spelling을 cascade에 입력한 regression과 별도 typed-AST 사전 관찰이 같은 canonical shape를 확인한다. |
| 4 | operand 순서를 source 문자열로 복원하거나 임의로 정규화하는가? | 통과. 제품 판정은 측정한 canonical typed AST의 직접 항 순서만 허용하고, 역순 입력은 reject control로 둔다. |
| 5 | `Percentage`와 `LengthPx`의 부호가 반대로 허용되는가? | 통과. 신규 branch는 유한한 `p <= 0`, `l >= 0`만 인정한다. 기존 `% - px` 양의 percentage/negated length branch와 분리돼 있다. |
| 6 | `-0.0`, NaN, 무한대 또는 경계값이 finite 검사 밖으로 빠지는가? | 통과. `-0.0` positive control 및 비유한·음수 길이 negative controls가 typed predicate에서 다뤄진다. |
| 7 | extra term, nested expression, Product/Negate 등의 인접 AST가 accidental admission 되는가? | 통과. predicate는 정확히 두 direct term만 match하고 reject controls가 추가·중첩 shape를 포함한다. |
| 8 | 이전 `% - px` 지원의 순서·AST 또는 scene 기대값이 새 분기 때문에 바뀌는가? | 통과. 두 방향은 별도 branch/scene 값으로 유지하고 이전 7 scene을 새 14 scene 행렬의 회귀 부분으로 실행한다. |
| 9 | full cascade와 incremental cascade의 allowlist가 다르게 동작하는가? | 통과. 두 경로에 같은 typed predicate가 연결되고 runtime cascade regression이 두 author 표기를 검사한다. |
| 10 | style-to-layout projection이 새 AST를 누락하거나 잘못된 calc ID로 치환하는가? | 통과. projection test가 track, ID, owner node, CSS property와 전체 expression을 exact equality로 비교한다. |
| 11 | calc value가 다른 node·property·axis에서 재사용돼도 통과하는가? | 통과. 기존 owner/property/axis binding 검증은 유지되며 양 축 허용과 불일치 reject controls가 있다. |
| 12 | exact Root HTML admission이 auto tracks·repeat·areas·복수 calc track 등으로 넓어지는가? | 통과. 기존 topology validator와 고정 반대 축 조건을 바꾸지 않는다. 문서도 새 일반 admission을 주장하지 않는다. |
| 13 | cyclic percentage basis가 column과 row 사이에서 바뀌거나 틀리게 평가되는가? | 통과. cyclic column과 cyclic row가 서로 다른 50px/40px basis와 Chrome used track을 고정한다. |
| 14 | definite basis의 일반·작은 값 및 reversed authored spelling이 빠지는가? | 통과. 40px, 10px basis 및 두 source spelling alias가 별도 oracle/runtime case로 있다. |
| 15 | 0 또는 음수 limit 보정이 공유 CSS math resolver나 unrelated CSS property로 누출되는가? | 통과. Chrome과 layout case는 해당 fit-content Grid used track 0px만 확인하며 공통 resolver 변경은 없다. |
| 16 | cap이 automatic minimum contribution을 잘라 표준 track floor를 깨뜨리는가? | 통과. 20px cap보다 큰 50px minimum control을 별도 layout regression으로 두고 단일 item admission과 accepted 분모에서 제외한다. |
| 17 | Chrome oracle 8행, 신규 accepted 7개, 이전 regression 7개, floor control이 중복 집계되는가? | 통과. 사전 비교·RuntimeSession 보고가 각각 역할과 `candidate_scenes=7`, `prior_regression_scenes=7`을 분리한다. |
| 18 | invalid revision이 성공 frame으로 잘못 노출되거나 결과가 부분 갱신되는가? | 통과. RuntimeSession 근거는 invalid revision의 Failed 경로 및 해당 요청의 Ready 부재를 기록한다. |
| 19 | 거부 후 복구가 새 revision에서 되지 않거나 최초 geometry와 달라지는가? | 통과. 같은 session에서 `2 → 3(거부) → 4(복구)`를 기록하고 14 scene typed track/frame 결과를 초기 상태와 비교한다. |
| 20 | 테스트/fixture 보고 문자열 일부만 일치해 잘못된 앱 실행이 PASS 처리되는가? | 통과. Android/iOS route는 native status, 전체 scene 수 14, 신규 candidate 수 7, 동일 session marker를 모두 검사한다. |
| 21 | Android의 비동기 worker 결과를 UI thread에서 안전하게 표시하는가? | 통과. 기존 worker에서 native 계산하고 Activity UI 변경은 `runOnUiThread`로 전달한다. 화면 문구는 geometry를 표시한다고 주장하지 않는다. |
| 22 | iOS background 실행 결과가 UIKit을 background queue에서 갱신하는가? | 통과. 계산은 global queue이며 UILabel 변경은 `DispatchQueue.main`에서 수행한다. |
| 23 | simulator status 화면이 GPU scene 캡처·pixel parity 증거로 잘못 제시되는가? | 통과. evidence README와 PR 문안은 이를 PASS 상태 UI로 분류하고 geometry 증거를 RuntimeSession log/Chrome oracle로 구분한다. |
| 24 | fixture-only symbol·payload가 기본 앱 산출물에 들어가거나 positive control에서 빠지는가? | 통과. Android DEX/`.so`/`.a`, iOS executable/`.a`의 fixture on/off marker 비교와 hash 기록이 함께 있다. |
| 25 | fixture 소스가 빌드 경로 또는 제품 ABI에 기본 포함되는가? | 통과. adapter는 전용 opt-in fixture-test 경계에 있고 build configuration on/off가 분리돼 있다. 이 검사는 Release 앱 크기 증거로 확대되지 않는다. |
| 26 | 구현 후보를 공식 완료로 세거나 내부 계약 숫자를 임의 인상하는가? | 통과. `spec/STATUS.md`는 `78/214`, C11.4/C11 미완료, 내부 계약 `0.1.0`을 유지한다. |
| 27 | `spec/0008-css-compatibility.md`가 public author CSS 지원이나 WPT conformance를 선언하는가? | 통과. 기록을 PR 전 제한 candidate로 표현하고 공개 일반 지원·WPT 완료를 명시적으로 배제한다. |
| 28 | 부모 계획의 과거 PR 이력과 신규 candidate 상태가 서로 뒤섞이거나 최신 slice가 사라지는가? | 통과. 병합된 `% - px`는 별도 이력으로 옮기고 현재 `px - %` 항목·계획·pass04 plan reviews를 별도로 연결한다. |
| 29 | Tailnet 미리보기 동기화가 GitHub Pages 배포·전체 문서 검증·기능 적합성으로 오인되는가? | 통과. 49 route의 pass02 HTTP/hash 확인, 브라우저 viewport 결과, no Pages/full-build 범위가 증거에 분리돼 있다. 최초 무변경 중단 시도와 무변경 파일 건너뛰기 수정도 기록한다. |
| 30 | PR diff review가 구현/runtime review를 재사용하거나 한계를 감추는가? | 통과. 계획 20, 구현/runtime 20, PR diff 30은 별도 문서·범위이고 physical device, hardware GPU, PixelCopy/Metal readback, WPT, full workspace 및 CI green은 주장하지 않는다. |

## 판정

검토 중 blocker는 발견되지 않았다. 확인 근거는 이 PR의 고정 Chrome 158 비교, focused Rust test·format log, Android API 37 ARM64 AVD와 iPhone 17 Pro/iOS 26.2 Simulator 실행·artifact 경계, 공식 문서 diff 및 Tailnet pass02 동기화 기록이다. strict Clippy는 변경 범위 밖 기존 lint에서 실패했고, 이를 숨기지 않고 scoped 결과와 분리했다. 이 판정은 열거된 bounded slice에만 적용한다.
