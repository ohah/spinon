# 블록 안의 Flex가 바깥 글자와 정렬되는 방식

[기준선 계약](../../0053-c10-3-4-flex-baseline.md) · [비교 계획](../../../../plan/c10-3-flex-nested-baseline.md) · [같은 입력 HTML](../../../../tests/fixtures/css/c10/flex-nested-baseline.html) · [Chrome 159 수치](../../../../tests/fixtures/css/references/flex-nested-baseline.json)

| Android API 37 에뮬레이터 | iOS 26.2 시뮬레이터 |
| --- | --- |
| [![다섯 행의 정렬을 확인한 Android 화면](android.png)](android.png) | [![다섯 행의 정렬을 확인한 iOS 화면](ios.png)](ios.png) |
| [설치본과 실행 기록](android.json) | [설치본과 실행 기록](ios.json) |

오른쪽 큰 H에 맞는 왼쪽 글자는 위에서부터 첫 줄, 마지막 줄, 첫 줄, 마지막 줄 순이다. 셋째 행은 항목 순서와 줄 방향을 함께 뒤집었다. 넷째 행은 세로 순서를 뒤집었다. 다섯째 행은 앞뒤의 빈 Flex 사이에서 크기가 다른 두 글자를 찾아 오른쪽 H와 정렬한다.

## 고정 글꼴 비교

[Chrome 159 화면](chrome.png)에서는 Ahem 글꼴을 사용해 H가 사각형으로 보인다. 360 × 650 CSS px, DPR 1에서 글꼴이 준비되면 각 H 양쪽에 크기 0인 인라인 블록을 삽입해 기준선을 읽었다. 표식 삽입 전후에 모든 비교 상자의 위치와 크기가 같은지 확인하고 표식을 제거했다.

| 기준선과 후속 블록의 y 좌표 | 64px | 112px |
| --- | ---: | ---: |
| 첫째 행의 큰 H | 52 | 52 |
| 둘째 행의 큰 H | 178 | 126 |
| 셋째 행의 큰 H | 246 | 194 |
| 넷째 행의 큰 H | 374 | 288 |
| 다섯째 행의 큰 H | 439 | 353 |
| 마지막 파란 선의 위쪽 | 478 | 392 |

Chrome은 바깥 항목의 콘텐츠 너비를 64 → 112 → 64px로 변경하고, 호스트는 각 너비에서 기본 HTML을 새로 읽었다. 앱 이름에는 Noto Sans KR을 지정했다. 매번 비교 대상 중 보이는 상자 35개의 위치와 크기 및 H 15개의 기준선이 일치했다. 실행 중인 앱의 너비를 실시간으로 바꾸는 시험은 포함하지 않는다.

기존 경로는 블록 안의 Flex를 만나면 `UnsupportedBaseline`으로 중단됐다. 안쪽부터 양 끝 줄의 기준선을 계산하고, 빈 Flex에 들어갔다 나와도 앞뒤 형제의 기준선을 유지하도록 바꿨다. 절대 위치 자식은 정적 위치 계산과 최종 배치에서 흐름 참여 여부가 달라 각 단계의 스타일을 읽는다. 고정 크기인 부모와 자식의 위치 변화, 스크롤 경계, 익명 문단과 빈 Flex 조합을 검사했다. Grid를 거치는 전파와 RTL Flex가 필요한 경우에는 거부를 확인했다.

## 모바일 화면

두 플랫폼에서 같은 64px 입력을 기본 앱의 `index.html`로 빌드하고 설치본을 대조했다. 시작과 그리기 로그의 문서 버전과 세대가 일치했다. 양쪽 모두 상자 38개, 텍스트 16개와 글리프 묶음 그리기 16건을 기록했다.

| 플랫폼 | 화면 배율 | 선택된 작은 H와 큰 H의 하단 차이 (물리 px, 위에서부터) |
| --- | ---: | --- |
| Android GL · SwiftShader | 2.625 | 0, 1, 0, 0, 마지막 두 글자 모두 0 |
| iOS 시뮬레이터 Metal | 3 | 0, 0, 0, 0, 마지막 두 글자 모두 0 |

두 화면에서 첫 네 행의 선택되지 않은 줄은 큰 H의 하단과 30 CSS px 이상 떨어졌다. 시스템 글꼴에서 글자 하단은 시각적 정렬을 확인하는 지표다. 고정 글꼴의 논리 기준선은 위의 호스트 시험에서 따로 비교했다. 모바일의 전체 문서 높이, 실기기 GPU와 성능은 판정하지 않았다.

## 다시 확인하는 방법

```sh
cargo test --locked -p spinon-layout --lib flex_block::
cargo test --locked -p spinon-runtime --lib nested_flex_baselines
node --test tools/css-reference/flex-nested-baseline.test.mjs
```

[화면 검사](../../../../tools/css-reference/flex-nested-baseline.test.mjs)는 저장된 PNG와 실행 기록을 읽는다. 새 화면은 [입력 HTML](../../../../tests/fixtures/css/c10/flex-nested-baseline.html)을 기본 앱 자산으로 빌드해 캡처한다. 비교용 HTML과 캡처는 기본 앱에 넣지 않는다.
