# Flex 항목의 텍스트 기준선

[비교 계획](../../../../plan/c10-3-flex-text-baseline.md) · [계약 0053](../../0053-c10-3-4-flex-baseline.md) · [공통 HTML](../../../../tests/fixtures/css/c10/flex-text-baseline.html) · [Chrome 수치](../../../../tests/fixtures/css/references/flex-text-baseline.json)

## 같은 문단에서 첫 줄 또는 마지막 줄을 선택한다

민트색 항목은 작은 H 두 개, 파란색 항목은 큰 H 하나다. 첫 행에서는 첫 번째 H가, 둘째 행에서는 두 번째 H가 옆의 큰 H와 맞는다. 주황색은 빈 상자다. 셋째 행은 두 그룹이 공존한다. 마지막 행은 패딩, 테두리, 위 여백과 인라인 자손을 포함한다.

| Chrome 159 · Ahem | Android API 37 · ARM64 에뮬레이터 | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| [![고정 글꼴 비교](chrome.png)](chrome.png) | [![Android 기본 앱](android.png)](android.png) | [![iOS 기본 앱](ios.png)](ios.png) |
| 360 × 400, DPR 1 | [Gl · SwiftShader 실행 기록](android.json) | [Metal 실행 기록](ios.json) |

## 배치 좌표

Chrome에서 HTML을 열고 저장소의 [Ahem](../../../../tests/fixtures/resources/c15/Ahem.ttf)을 `FontFace`로 등록한 뒤 본문에 적용했다. `document.fonts.ready` 후 각 텍스트 항목의 양 끝에 너비와 높이가 0인 `inline-block`을 두고 `vertical-align:baseline`으로 표시했다. 삽입 전후 행과 항목, 뒤따르는 막대의 경계가 바뀌지 않았는지 확인하고 각 표식의 윗변을 기준선으로 읽었다. 하단 앱 표지의 한글은 이 고정 글꼴 비교에서 제외한다.

| 입력 | 첫 행 높이 | 둘째 행 높이 | 혼합 행 높이 | 여백 행 높이 | 뒤따르는 막대 y |
| --- | ---: | ---: | ---: | ---: | ---: |
| 작은 항목 너비 28px | 66 | 54 | 66 | 74 | 340 |
| 작은 항목 너비 72px | 48 | 48 | 48 | 52 | 276 |
| 원래 너비에서 첫 행 모든 항목에 위 여백 −40px, 둘째 행에는 아래 여백 −20px | 26 | 34 | 66 | 74 | 280 |

[레이아웃 테스트](../../../../crates/spinon-layout/src/c15_text_layout_tests/flex_baseline.rs)는 동일한 구조를 타입이 있는 입력으로 만들고 Parley와 Taffy의 항목별 x, y, 너비, 높이와 첫 줄·마지막 줄 기준선을 표식과 비교한다. 허용 오차는 필드별 1/64 CSS px다. 너비를 28 → 72 → 28px로 바꿔 줄바꿈이 원상 복구되는지도 확인한다.

항목의 아래쪽으로 정렬하던 구현은 첫 행이 48px였다. 첫 줄만 쓰면 둘째 행이 66px로 커졌다. 두 그룹을 나눠 줄 높이부터 계산하고, 정렬한 결과를 다시 옮기던 단계를 제거했다. 기존 빈 상자의 줄바꿈 사례에서 y가 40px에서 60px로 밀리던 문제도 해소했다. 음수 여백에서 첫 행이 30px로 커지는 경우는 기준선 위·아래 거리를 각각 0으로 제한한 것이 원인이었다. 최종 행 높이에만 하한을 적용해 26px로 맞췄다.

## 시스템 글꼴과 화면

[기본 앱 테스트](../../../../crates/spinon-runtime/src/session/tests/root_html_flex_baseline.rs)는 같은 HTML에서 배율을 1 → 2.625 → 3 → 1로 바꾼다. 장면에 들어간 실제 글리프의 기준선 차이와 두 줄 사이의 간격 오차를 물리 1px 이내로 제한한다.

모바일에서는 검증용 빌드의 `examples/bootstrap/index.html`에 공통 HTML을 넣고 기본 앱 경로로 실행했다. 설치본과 빌드 산출물이 일치하는지 확인한 뒤 각 기기에서 앱의 실행·제출 기록과 화면을 수집했다. 양쪽에서 상자 20개와 텍스트 11개가 제출됐다. 제품의 기본 HTML과 배포 코드에는 테스트 입력을 포함하지 않는다.

[화면 검사](../../../../tools/css-reference/flex-text-baseline.test.mjs)는 흰 행에서 각 글자의 어두운 픽셀을 찾는다. 다음 수치는 화면 상단을 원점으로 한 H의 마지막 잉크 행 바로 아래의 물리 y 좌표다. 같은 쌍은 최대 1px까지 허용하고, 선택하지 않은 줄과는 한 줄 높이만큼 떨어져 있어야 한다.

| 환경 | 첫 행 | 둘째 행 | 혼합 첫 줄 | 혼합 마지막 줄 | 여백 행 | 최대 차이 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Android 2.625배 | 267 | 498 | 666 | 713 | 892 | 0px |
| iOS 3배 | 336 | 600 | 792 | 843 | 1047 | 0px |

잘못된 줄을 선택하도록 화면 검사 조건을 뒤집으면 두 플랫폼에서 모두 실패한다. 화면 검사는 H의 아래쪽 잉크를 확인한다. 일반 글꼴의 모든 글자에서 이 좌표가 글리프 기준선과 같다고 가정하지 않는다. 시스템 글꼴과 뷰포트가 다른 두 환경에서 문서 높이는 Android 386 CSS px, iOS 379 CSS px였다. 이 차이의 원인을 한 요소로 한정하지 않는다.

## 재검사

```sh
cargo test --locked -p spinon-layout --lib c15_text_layout_tests::flex_baseline
cargo test --locked -p spinon-style-to-layout --lib flex_baseline
cargo test --locked -p spinon-runtime --lib root_html_flex_baseline
node --test tools/css-reference/flex-text-baseline.test.mjs
```

화면 검사는 보관한 PNG와 실행 기록을 읽는다. 새 화면을 얻을 때는 Android와 iOS를 각각 빌드해 위의 입력으로 실행한다. 음수 여백과 너비 변경은 고정 글꼴의 Chrome·Rust 비교에 포함했다. 모바일 캡처는 원래 너비의 HTML만 다룬다. 이번 범위에는 실기기, GPU 표면 직접 읽기, WPT 전체 실행과 성능 측정이 포함되지 않는다.
