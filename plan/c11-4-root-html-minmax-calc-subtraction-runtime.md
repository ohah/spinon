# C11.4 기본 Root HTML `minmax(calc(), max-content)` 뺄셈 최소값 제한 계획

**상위 계획:** [C11.4 Grid track sizing](./c11-4-grid-track-sizing.md) · [기본 Root HTML `minmax(calc())` 덧셈 slice](./c11-4-root-html-minmax-calc-minimum-runtime.md) · [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md)

**상태:** 계획 검토 완료 전에는 구현하지 않는다. 이 slice는 기존 기본 Root HTML `minmax(calc(), max-content)`의 덧셈-only 후보에 두 개의 exact 뺄셈 AST 형태를 추가한다. 결과가 통과해도 C11.4·C11 또는 일반 CSS `calc()`/Grid 지원은 완료 처리하지 않는다.

## 목적과 범위

기본 `RuntimeSession::new_runtime_gpu_with_root_html`에서 아래 두 CSS 계산식 형태를 `minmax()`의 최소값으로 파싱·보존·투영하고, 기존 단일-track Root HTML layout profile에서 Chrome과 일치하는 8개 고정 scene을 계산한다.

| scene 순서 / root y | 축 | root content size | `minmax()` 최소값 | expected track / item / scroll |
| ---: | --- | --- | --- | --- |
| 1 / 0px | cyclic 열 | `width:max-content; height:10px` | `calc(200% - 4px)` | 16px / 16×10px / 16×10px |
| 2 / 18px | definite 열 | `width:10px; height:10px` | `calc(200% - 4px)` | 16px / 16×10px / 16×10px |
| 3 / 36px | cyclic 행 | `width:10px; height:max-content` | `calc(200% - 2px)` | 18px / 10×18px / 10×18px |
| 4 / 54px | definite 행 | `width:10px; height:10px` | `calc(200% - 2px)` | 18px / 10×18px / 10×18px |
| 5 / 72px | cyclic 열 | `width:max-content; height:10px` | `calc(20px - 20%)` | 18px / 18×10px / 18×10px |
| 6 / 90px | definite 열 | `width:10px; height:10px` | `calc(20px - 20%)` | 18px / 18×10px / 18×10px |
| 7 / 108px | cyclic 행 | `width:10px; height:max-content` | `calc(20px - 20%)` | 18px / 10×18px / 10×18px |
| 8 / 126px | definite 행 | `width:10px; height:10px` | `calc(20px - 20%)` | 18px / 10×18px / 10×18px |

위 표는 [고정 Chrome 사전 비교](../spec/internal/evidence/c11-4-root-html-minmax-calc-subtraction-precomparison-2026-12-18/README.md)에 연결된 HTML과 CSSOM·DOMRect 관측에서 나온다. 각 root frame은 `(0px, 표의 y, 10px, 10px)`, payload는 같은 `(x,y)`에서 `10×10px`이다. 열 scene의 row track과 행 scene의 column track은 `10px`; 반대축 scroll 값도 `10px`이다. `calc(20px - 20%)`는 두 축에서 동일한 `20px - 20% × 10px = 18px` 결과다. `calc(200% - 4px)`와 `calc(200% - 2px)`는 해당 축의 10px basis에서 각각 16px·18px이다. 각 scene root는 10×10px이고, direct item 하나 아래 10×10px payload 하나를 둔다. 최소값이 `max-content` maximum보다 큰 결과가 track floor로 쓰이며 root 바깥 overflow는 허용된다. Chrome CSSOM·DOMRect 기준 허용 오차는 각 수치당 0.02 CSS px다.

## 허용되는 canonical 입력

Stylo computed AST가 아래 형태와 정확히 일치할 때에만 admission한다.

- 열 `calc(200% - 4px)`: `Sum([Percentage(2.0), Negate(LengthPx(4.0))])`
- 행 `calc(200% - 2px)`: `Sum([Percentage(2.0), Negate(LengthPx(2.0))])`
- 열·행 `calc(20px - 20%)`: `Sum([Percentage(-0.2), LengthPx(20.0)])`

Layout math projection에서는 node와 `grid-template-columns`/`grid-template-rows` 소유권을 보존한다. 유한성, 부호, 항 수, 항 순서·종류 및 해당 축의 고정 상수를 정확히 확인한다. 공백 차이는 CSS parser가 같은 computed AST로 정규화하면 허용된다. 임의 상수, 음이 아닌 다른 비율, 중첩식, 추가 항, 다른 max track function, 다른 축 상수, calc maximum은 거부한다.

CSS Grid의 [`minmax()` 규칙](https://www.w3.org/TR/css-grid-1/#track-sizes)은 max sizing function이 min보다 작으면 max를 min까지 올린다. 같은 문서의 cyclic percentage 설명은 track percentage를 column inline-size/row block-size에 상대적으로 두고, container intrinsic sizing이 track에 의존하면 intrinsic sizing 뒤 산출된 container size를 기준으로 resolve한다. 이 계획은 그 규칙 전체를 구현하는 것이 아니라, 사전 비교에서 고정한 10px basis와 exact tree topology에 한정한 profile만 추가한다.

## 구현 경계

1. 기존 기본 Root HTML cascade admission, style-to-layout projection, layout profile 세 경계에서 같은 exact AST와 축별 상수를 확인한다. 어느 한 경계라도 calc를 넓게 허용하면 안 된다.
2. layout math registry의 `LayoutCalcId`가 root node와 정확한 Grid property에 귀속되는지 검증한다. 중복·누락·다른 node·다른 axis 소유권은 실패해야 한다.
3. 기존 Taffy/Grid track sizing 경로를 사용한다. fixture frame 직접 대입, custom draw overlay, opt-in scene adapter의 결과로 기본 경로를 대체하지 않는다.
4. 성공 scene의 root/item/payload frame, resolved computed track과 final used track을 확인한다. item frame이 root를 넘는 것으로 visible overflow geometry를 검증하고, `scrollWidth`/`scrollHeight`는 Chrome oracle 관측으로만 유지한다. sizing trace가 expose하는 데이터만 주장하며 Chrome 내부 phase 순서를 증명한다고 표현하지 않는다.
5. 같은 RuntimeSession에서 accepted CSS → `calc(200% - 5px)` 또는 `calc(20px - 21%)` negative control로 cascade/layout 거부 → 원래 accepted CSS 복구를 검사한다. 거부 revision에서 직전 성공 snapshot을 새 결과로 내보내지 않고 복구 결과는 새 revision이어야 한다.
6. scope는 기본 parsed Root HTML의 8 scene와 exact shape에 한정한다. 일반 custom document/API, 여러 track·implicit track·repeat·line names·areas·nonzero gap·추가 item/text·nested Grid·다른 writing mode·다른 root/payload 크기·전역 CSS math 지원을 추가하지 않는다.
7. 고정 HTML은 기존 minmax fixture를 덮어쓰지 않고 별도 `tests/fixtures/css/c11/` 파일로 둔다. 사전 비교 input과 runtime fixture bytes가 같고 SHA-256이 `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`인지 실행 전에 대조한다. 제품 runtime 코드에 fixture ID나 fixture-only fast path를 넣지 않는다.
8. 깨끗한 checkout에서도 이 slice의 runtime 테스트가 컴파일되어야 한다. 기존 `c11-4-grid-track-sizing-fixture-test` 아래 있는 CFT candidate-pair 테스트가 Git에 없는 개인 작업 자료를 `include_bytes!`로 요구하므로, 그 테스트 모듈만 `c11-4-gridset-cft-candidate-pair-fixture-test`로 분리한다. 새 feature는 기존 grid-track feature에 의존하고, 제품 runtime·기존 Android/iOS fixture route에는 켜지 않는다. 이 계획의 subtraction focused test는 기존 `c11-4-grid-track-sizing-fixture-test`에서 sidecar 없이 실행한다.

## 검증 관문

### 사전 비교·typed CSS

- precomparison input과 runtime fixture SHA-256을 실행 전에 대조하고 Chrome version/viewport/DPR을 테스트 산출물에 기록한다.
- Stylo cascade가 세 canonical AST와 열·행 property를 실제 HTML 파싱 후 보존하는지 확인한다. 해당 AST의 exact success 외에 상수·부호·term count·nested math 변형 및 calc maximum을 거부한다.
- 기존 length-percentage addition과 minmax calc rejection/recovery 회귀를 유지한다.

### projection·layout·runtime

- style-to-layout은 세 AST 모두를 correct `LayoutCalcId`와 property binding으로 투영하고, wrong-node/wrong-axis/wrong-value/extra-term/overflowed-value 입력은 fail-closed해야 한다.
- layout unit tests는 8 scene의 최종 columns/rows, root·item·payload frame과 16px/18px used track을 검사한다. `Negate(LengthPx(..))` 및 signed percentage 계산이 resolver에서 같은 basis로 계산되는지 직접 확인한다. `scrollWidth`/`scrollHeight`는 고정 Chrome oracle에서만 비교한다.
- default `RuntimeSession` HTML test는 CSS parsing부터 cascade, projection, Taffy sizing, snapshot publish까지 8 scene을 실행한다. 같은 session의 rejection 및 recovery도 확인한다.
- 기준 `HEAD`에서 CFT 개인 자료 디렉터리를 제외한 깨끗한 복사본으로 subtraction focused tests를 실행한다. 기존 CFT 테스트 feature와 분리된 뒤에도 8 scene·rejection/recovery 테스트가 컴파일·통과해야 한다. sidecar 의존 테스트는 새 `c11-4-gridset-cft-candidate-pair-fixture-test`를 명시해, 고정 sidecar를 넣은 양성 대조에서 계속 컴파일되는지 별도로 확인한다.
- 프로젝트 규칙의 전체 검증 gate에서 scoped Rust tests, `cargo fmt --all -- --check`, 관련 workspace Clippy/build, 관련 regression을 실행한다. 실행하지 않은 gate는 통과로 보고하지 않는다.

### 모바일·산출물 경계

- Android API 37 ARM64 AVD와 iOS Simulator에서 동일 fixture를 전용 `c11-4-root-html-minmax-calc-subtraction-fixture-test` opt-in route로 빌드·실행하여 8 scene의 layout-ready 및 draw/present를 확인한다. 제품 기본 경로와 같은 Root HTML→cascade→projection→layout→renderer 흐름을 실행해야 한다. 해당 fixture route가 없으면 opt-in adapter를 추가하고 Android/iOS build flag와 Cargo feature를 함께 gate한다. 실행이 불가능한 플랫폼 결과는 미검증으로 남긴다.
- 캡처는 시각 smoke다. Android PixelCopy나 iOS Metal readback을 하지 않으면 픽셀 동일성으로 보고하지 않는다. AVD software GPU 결과는 hardware GPU 성능 증거가 아니다.
- 기본 production artifact에 fixture-only FFI/ID/payload가 들어가지 않음을 기본 build와 별도 fixture-test positive control로 확인한다. 기본 artifact에서는 route·symbol·fixture ID·payload가 제외되고 positive control에는 들어가야 한다. 정적 archive 결과를 앱 번들 크기나 release 검증으로 확대하지 않는다.

## 완료 판정과 문서

- 모든 8 scene의 Chrome 대조, typed CSS, projection, layout, default RuntimeSession, fail-closed/recovery 및 실행한 플랫폼 gate가 사전 기준을 만족할 때만 이 제한 slice의 구현 완료를 기록한다.
- 미실행 플랫폼·pixel readback·WPT·일반 CSS/전체 Grid 범위는 명시적으로 미검증으로 남긴다.
- 구현 뒤 새 20-perspective 구현/runtime 검토를 수행하고 영향받은 관점을 보완한다. PR을 만들 경우 PR diff는 별도 30관점 검토를 거친다.
- `spec/STATUS.md`, `spec/public/roadmap.html`, 내부 계약 0059 및 실행 근거를 같은 변경에서 갱신하되 C11.4/C11 체크, 공식 `78/214`, 숫자 계약 `0.1.0`은 유지한다.
