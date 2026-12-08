# C11.4 기본 Root HTML `minmax(calc(), max-content)` 최소값 제한 구현 계획

**상위 계획:** [C11.4 Grid track sizing](./c11-4-grid-track-sizing.md) · [기존 opt-in `minmax(calc())` 최소값 검증](./c11-4-cyclic-minmax-calc-minimum.md) · [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md)

**상태:** 구현 후보 검증 중. 이번 구현 trace는 final used track을 직접 관측하지만, intrinsic max-content pass에서 final definite pass까지의 호출 이력을 노출하지 않는다. 이 계획은 해당 단계 분리를 입증하거나 기능 완료를 선언하지 않는다. 기존 opt-in Style/Layout fixture의 검증 결과를 기본 parsed Root HTML 지원 근거로 재사용하지 않는다.

## 목적과 결정된 범위

기본 `RuntimeSession`의 parsed Root HTML 경로에서 explicit Grid track의 `minmax()` 최솟값으로 제한된 `calc()`를 사용했을 때, Chrome과 일치하는 네 고정 장면의 최종 used track과 geometry를 확인한다. CSS 규범은 cyclic percentage의 intrinsic/final sizing 처리를 규정하지만, 현재 Taffy fixture trace는 일반 `minmax(calc())` 장면의 전체 호출 이력을 제공하지 않는다는 구현 관측을 보존한다. 따라서 이 slice는 해당 내부 phase sequence의 직접 증거가 아니다. 현재 style-to-layout과 layout의 기본 Root HTML 허용 검사는 `minmax()`의 Calc 최소값을 거부한다. 아래 네 장면만을 연결하며 새 parser, 공개 JavaScript API, 새 Grid 배치 모드 또는 일반 `minmax(calc())` 지원을 추가하지 않는다.

허용 입력은 [고정 fixture](../tests/fixtures/css/c11/root-html-grid-minmax-calc-minimum-runtime.html)의 네 장면이다.

| 장면 | Grid root 크기 | 열 트랙 | 행 트랙 | 예상 used track |
| --- | --- | --- | --- | --- |
| cyclic 열 | `width:max-content; height:10px` | `minmax(calc(200% + 4px), max-content)` | `10px` | 열 `24px`, 행 `10px` |
| cyclic 행 | `width:10px; height:max-content` | `10px` | `minmax(calc(200% + 2px), max-content)` | 열 `10px`, 행 `22px` |
| definite 열 대조 | `width:10px; height:10px` | `minmax(calc(200% + 4px), max-content)` | `10px` | 열 `24px`, 행 `10px` |
| definite 행 대조 | `width:10px; height:10px` | `10px` | `minmax(calc(200% + 2px), max-content)` | 열 `10px`, 행 `22px` |

계산식은 두 항 `Sum`만 허용한다. 열은 `Percentage(2.0)`과 `LengthPx(4.0)`, 행은 `Percentage(2.0)`과 `LengthPx(2.0)`이며, 이 두 항의 순서만 교환할 수 있다. 항의 타입·값·개수는 정확히 일치해야 하고 중첩식·음수 항·상수 변형은 거부한다. 각 축에는 해당 단일 explicit track만 두고 반대 축에는 단일 `10px` track을 둔다. `max-content` 외의 최대 함수, 다른 Calc AST, 다른 트랙 수와 topology는 거부한다.

각 Grid는 margin-bottom `8px`, padding·border·gap `0`, 기본 writing mode, 기본 배치와 시작 정렬을 사용한다. 직접 Grid item 하나는 `min-width:0; min-height:0`이며, 그 아래 `10×10px` 고정 payload block 하나만 둔다. 텍스트·폰트·이미지 기여는 사용하지 않는다. 네 root의 독립 geometry는 `(0,0,10,10)`, `(0,18,10,10)`, `(0,36,10,10)`, `(0,54,10,10)`이고 item은 각각 `24×10`, `10×22`, `24×10`, `10×22`다. payload는 모두 `10×10px`이다. Chrome 기준에서 column overflow scene은 `scrollWidth=24px`, row overflow scene은 `scrollHeight=22px`이며 반대 축 overflow는 없다.

## 기준 구현과 규범 기대값

기준 구현은 사전 비교 시점에 고정한 HeadlessChrome `158.0.0.0`, viewport `1280×633` CSS px, DPR 1이다. fixture SHA-256, Chrome 관측, 화면 및 규범에서 독립 계산한 기대값은 [사전 비교 자료](../spec/internal/evidence/c11-4-root-html-minmax-calc-minimum-precomparison-2026-12-08/README.md)에 있다.

[CSS Grid Layout Module Level 1, 2025-03-26 CRD §7.2.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#track-sizes)은 `minmax()`의 최대 sizing function이 최소보다 작으면 최대를 최소까지 올리는 규칙을 둔다. [§11.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#algo-grid-sizing)은 intrinsic sizing 단계에서 cyclic track-size percentage를 `auto`처럼 다루고, 계산한 Grid container 크기에 대해 다음 sizing 단계에서 percentage를 resolve한다. 이 fixture의 payload max-content 기여와 cyclic root의 해당 content 축은 `10px`이다. 최종 열 최소값은 `200% × 10px + 4px = 24px`, 행 최소값은 `200% × 10px + 2px = 22px`이며 `max-content` 최대는 각각 10px보다 작으므로 used track은 24px·22px이다. root 크기는 10×10px로 유지되고 item은 visible overflow로 track 크기까지 늘어난다.

이 기대값은 규범과 산술에서 도출하며, 기존 opt-in fixture 출력에서 복사하지 않는다. Chrome CSSOM·DOMRect 관측은 별도 보조 기준이다. 허용오차는 Chrome frame·track geometry의 각 값에서 `0.02 CSS px`이며 네 장면의 지정 결과가 바뀌면 구현을 진행하지 않고 사전 비교와 계획부터 수정한다.

## 구현 경계

1. 기본 parsed Root HTML `RuntimeSession` 경로에만 연결한다. opt-in Style/Layout helper와 고정 scene adapter는 기본 동작의 대체 경로가 될 수 없다.
2. cascade/projection에서 min-side Calc의 typed AST를 보존하고, 해당 Grid node·`grid-template-columns` 또는 `grid-template-rows` property에 소유된 CSS math handle인지 확인한다. 반대 축이나 다른 node 소유 handle을 재사용하지 않는다.
3. 현재 기본 Grid profile의 admission을 바꾸되, 위 네 장면과 exact topology에서만 Calc minimum을 허용한다. calc maximum, 임의 MinMax 조합, 여러 explicit/implicit track, auto-repeat, line names, template areas, nonzero gap, 다른 writing mode, 추가 item·text·nested Grid는 계속 fail-closed한다.
4. Taffy의 기존 track sizing 경로에서 `minmax()` minimum floor를 사용하고, final used track trace를 확인한다. fixture 값을 직접 frame에 대입하거나 별도 GPU overlay로 overflow를 흉내 내지 않는다. 일반 minmax candidate의 `fixture_phase` 값은 cyclic auto-repeat fixture에서만 설정되므로, 이 값을 intrinsic/final phase evidence로 요구하거나 `None`을 알고리즘 실패로 해석하지 않는다.
5. 같은 RuntimeSession에서 성공 revision → 잘못된 Calc/track topology 거부 → 수정한 입력 성공 revision을 확인한다. 거부 revision은 이전 성공 결과를 새 결과인 것처럼 내보내면 안 되며 복구된 geometry와 typed track이 새 revision에 대응해야 한다.
6. 기능 전용 모바일 fixture harness가 필요하면 `*-fixture-test` opt-in feature에서만 둔다. Android/iOS 앱에서 동일 HTML 입력을 C0410 Root HTML→Style/Layout→Taffy→WGPU의 일반 렌더 경로에 넣고 JavaScript는 V8에서 실행한다. 이 화면 route는 opt-in harness다. 기본 artifact에는 fixture route·ID·payload가 없어야 하고 opt-in positive control에는 있어야 한다.
7. FFI `RuntimeSession` 검증기는 scene 데이터와 실행 흐름을 한 파일에 넣지 않는다. 주 검증 파일과 assertion helper 모듈을 분리해 각 Rust 파일을 500줄 이하로 유지한다.

## 검증 관문

### Rust 입력 계약과 회귀

- `ComputedCssMath` 입력 테스트: 두 exact AST, 부동소수점 비유한 값, 음수, 추가 항, 중첩 `Product`/`Negate`, 상수 불일치를 분리한다.
- style-to-layout: 열·행 각각의 typed `GridTrackMinSizingFunction::Calc`와 CSS math owner/property 연결을 검사한다. calc maximum과 다른 grid profile은 부분 투영 없이 거부한다.
- layout: 네 장면의 root/item/payload frame과 각 축의 최종 used track list, explicit/implicit track 수를 검사한다. Calc 축 final sizing stage와 item intrinsic contribution도 기록한다. 일반 Grid layout 호출 전체의 phase 이력은 현재 trace에 없으므로, cyclic intrinsic→final 단계 귀속은 미검증 한계로 남긴다. 잘못된 node/property/axis의 `LayoutCalcId`, overflow 값, max 함수와 track list 변형을 거부한다.
- 기본 `RuntimeSession`: 동일 fixture의 네 장면에서 computed typed track, final used track, geometry를 검사하고, 실패 revision 거부와 같은 세션 복구를 확인한다. trace의 phase attribution을 실제보다 넓게 주장하지 않는다. 검증 전용 opt-in helper 결과만으로 통과 판정을 하지 않는다.
- 기존 `C11.4 cyclic minmax calc minimum` Style/Layout span fixture와 최근 Root HTML fit-content(calc) regression을 실행해 변경 밖 기존 경로의 회귀를 분리한다.

### 모바일 기본 경로와 artifact 경계

- 같은 fixture SHA를 사용한 Android API 37 ARM64 AVD와 iPhone 17 Pro / iOS 26.2 Simulator 실행을 시도한다. 실행 전 현재 설치된 SDK·기기 상태를 기록하고, 사용할 수 없는 플랫폼은 미검증으로 남긴다.
- Android/iOS의 opt-in Root HTML 화면 route에서 fixture SHA-256, `layout=ready`, `boxes=14`, root frame, `draw presented`를 확인하고 실제 scene 캡처를 PR에 첨부한다. 이 route는 개별 Grid의 typed track/frame을 앱 로그로 출력하지 않으므로 그 값은 기본 `RuntimeSession` 테스트에서 검사한다. 별도 opt-in recovery route는 FFI를 통해 같은 session의 invalid revision 거부·복구와 네 scene의 frame·used-track 값을 출력한다. recovery 결과는 RuntimeSession 검증 근거이며 Root HTML 화면 route가 실제로 사용한 track 값이라는 증거로 혼합하지 않는다. Simulator screenshot은 OS 표면 전체의 pixel parity나 hardware GPU 증거로 해석하지 않는다.
- 기본 artifact와 `fixture-test` positive control을 각각 빌드해 fixture route/ID/payload가 기본 APK·iOS app binary에 없는지, opt-in 결과에는 있는지 검사한다. Debug 빌드의 실행만으로 Release artifact exclusion을 주장하지 않는다.

### 도구와 문서

- 관련 crate focused tests, 영향을 받은 기존 Grid 회귀, `cargo fmt --all -- --check`, 변경된 crate의 scoped Clippy 및 diff 검사 결과를 저장한다. 전체 workspace가 실패하면 변경 전 `origin/main`에서도 같은 실패가 나는지 분리하고 성공으로 포장하지 않는다.
- 계획 구현 뒤 [내부 계약 0059](../spec/internal/0059-c11-grid-layout.md)와 [상태 대장](../spec/STATUS.md)에 exact admission, 명령 가능한 동작, 오류 경계, 비교 근거를 반영한다. 이 CSS 제한 구현은 새 JS API가 아니므로 `0003-web-surface`의 완료 API 수를 올리지 않는다.
- C11.4와 C11 상위 항목은 미완료로 유지하고 공식 `78/214`, 모든 crate/internal contract 숫자 버전 `0.1.0`을 유지한다. WPT 적합성, 일반 웹 CSS Grid, 임의 `minmax(calc())`, Android 실기기, hardware GPU 및 compositor 이후 iOS pixel parity는 이 slice의 완료 주장에 포함하지 않는다.
- Taffy 내부 intrinsic max-content pass와 final definite pass가 이 Root HTML 입력에서 어떻게 연결되는지는 별도 누적 trace가 추가되거나 다른 직접 관측 경로가 생길 때까지 미확정으로 남긴다. 최종 used track이 Chrome과 일치해도 phase sequence 전체를 검증한 것으로 간주하지 않는다.
- 계획 PR은 계획 검토 20개와 별도 PR diff 검토 30개를 통과한 뒤 Rebase and merge한다. 구현은 계획 PR 병합 및 새 branch에서 시작하고, 별도의 새 구현/runtime 20개와 PR diff 30개를 수행한다.

## 거부 사례와 명시적 미지원

| 입력 변형 | 기대 동작 |
| --- | --- |
| `minmax(10px, calc(200% + 4px))` 또는 다른 Calc maximum | 기본 runtime admission 오류 |
| `minmax(calc(200% + 5px), max-content)` 및 열/행 상수 교환 | exact scene 밖이므로 거부 |
| 음수·NaN·무한 값, extra calc term, nested math, 중첩 product | projection 또는 layout 전 거부; partial scene 미게시 |
| 하나보다 많은 explicit track, auto-repeat, named line, template area, 비영 gap | 거부 |
| 추가 Grid item, 직접 text, nested/replaced item, 숨김 item | 거부 |
| CSS math handle의 owner, property, axis 불일치 | 명시적 오류; 다른 node나 축의 값을 사용하지 않음 |

이 표는 이번 제한 profile의 경계를 설명하며 전체 Root HTML CSS 지원표를 대체하지 않는다.
