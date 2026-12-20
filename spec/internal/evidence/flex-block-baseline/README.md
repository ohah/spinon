# Flex 항목 안의 블록 기준선 전파

[계획](../../../../plan/c10-3-flex-block-baseline.md) · [계약 0053](../../0053-c10-3-4-flex-baseline.md) · [같은 HTML](../../../../tests/fixtures/css/c10/flex-block-baseline.html) · [Chrome 비교값](../../../../tests/fixtures/css/references/flex-block-baseline.json)

첫 행에서는 작은 글자의 첫 줄을, 둘째 행에서는 마지막 줄을 큰 글자와 맞춘다. 셋째 행은 빈 주황색 블록 앞뒤로 두 문단이 있다. 왼쪽은 첫 줄, 오른쪽은 마지막 줄을 사용한다. 넷째 행에는 글자가 없어서 바깥 항목의 아래쪽이 기준선이 된다.

| Chrome 159 · Ahem | Android API 37 에뮬레이터 | iPhone 17 Pro · iOS 26.2 시뮬레이터 |
| --- | --- | --- |
| [![고정 글꼴 배치](chrome.png)](chrome.png) | [![Android](android.png)](android.png) | [![iOS](ios.png)](ios.png) |
| 360 × 400, 배율 1 | [Gl · SwiftShader](android.json) | [Metal](ios.json) |

## Chrome과 같은 글꼴로 배치 비교

기존 코드는 첫 행의 블록에서 `UnsupportedBaseline`을 반환했다. 이제 조판된 문단의 첫 줄과 마지막 줄을 블록마다 전달한다. 빈 형제나 숨긴 자식이 다음 줄의 선택을 가로막지 않아야 한다. [레이아웃 테스트](../../../../crates/spinon-layout/src/c15_text_layout_tests/flex_block.rs)에서는 Ahem을 등록하고 각 상자의 x, y, 너비, 높이와 문단의 첫 줄·마지막 줄 위치를 1/64 CSS px 이내에서 비교한다. 숨긴 자식은 크기만 비교한다.

Chrome에서는 같은 [Ahem](../../../../tests/fixtures/resources/c15/Ahem.ttf)을 `FontFace`로 등록했다. 각 문단에 너비와 높이 0인 인라인 블록을 양 끝에 삽입한 뒤 상자 경계가 바뀌지 않았음을 확인하고 두 표식의 상단 y를 읽었다. 이 글꼴에서 H는 네모로 보인다. 아래 앱 표지는 비교에서 제외한다.

| 바깥 블록의 콘텐츠 폭 | 첫 행 높이 | 둘째 행 높이 | 혼합 행 높이 | 빈 항목 행 높이 | 뒤따르는 막대 y |
| --- | ---: | ---: | ---: | ---: | ---: |
| 40px | 74 | 64 | 78 | 48 | 344 |
| 84px | 50 | 50 | 78 | 48 | 306 |

폭을 40 → 84 → 40px로 바꿔 안쪽 문단이 두 줄 → 한 줄 → 두 줄로 돌아오는지 검사했다. 별도 비교에서 상대 위치로 7px 내린 경우 해당 자손만 내려갔다. 중간 블록의 높이를 24px로 한정하고 넘친 내용을 숨기면 두 행 높이는 50px과 48px이었다. 콘텐츠 높이 84px에서 가운데에 배치하면 두 행이 각각 100px로 같아지지만 오른쪽 글자의 행 안 y는 8px과 32px로 달랐다.

## 기본 앱과 시스템 글꼴

[런타임 테스트](../../../../crates/spinon-runtime/src/session/tests/root_html_flex_block.rs)는 같은 HTML로 1 → 2.625 → 3 → 1배에서 네 쌍의 실제 글리프 기준선과 선택하지 않은 줄까지의 거리를 확인한다. 모바일은 검증용 빌드의 `examples/bootstrap/index.html`을 공통 HTML로 바꾸고 기본 앱으로 열었다. 빌드본과 설치본의 일치를 확인했다. 두 플랫폼에서 상자 32개, 텍스트 12개가 제출됐다.

[화면 검사](../../../../tools/css-reference/flex-block-baseline.test.mjs)는 각 행에서 H의 어두운 픽셀을 찾는다. 표의 수치는 화면 상단에서 마지막 잉크 픽셀 바로 다음 줄까지의 물리 y 좌표다. 허용 오차는 1px이다.

| 기기 | 첫 행 | 둘째 행 | 혼합 첫 줄 | 혼합 마지막 줄 | 쌍별 최대 차이 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Android 2.625배 | 267 | 540 | 713 | 776 | 0px |
| iOS 3배 | 336 | 648 | 843 | 915 | 0px |

검사할 줄을 반대로 바꾸면 양쪽 화면 검사가 모두 실패한다. 네 번째 행은 주황색 자식의 전체 높이와 오른쪽 H의 존재를 화면에서, 테두리와 기준선의 일치를 고정 글꼴 비교에서 확인했다. 시스템 글꼴과 뷰포트가 다른 두 환경의 문서 높이는 Android 390 CSS px, iOS 383 CSS px였다. H의 아래쪽 잉크 정렬이 모든 글자의 기준선을 증명하지는 않는다.

## 재검사

```sh
cargo test --locked -p spinon-layout --lib c15_text_layout_tests::flex_block
cargo test --locked -p spinon-runtime --lib root_html_flex_block
node --test tools/css-reference/flex-block-baseline.test.mjs
```

화면 검사는 저장한 PNG와 실행 기록을 사용한다. 너비·상대 이동·잘림·가운데 정렬의 변형은 Chrome과 Rust에서 비교했다. 모바일 화면은 원래 너비의 HTML에 한정한다. 실기기, GPU 표면 직접 읽기와 WPT 전체는 이번 검증에 포함하지 않았다.
