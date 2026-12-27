# C11.4 · 여러 열에 걸친 항목의 성장 한도

2026-12-27에 `34b733bdd`의 기존 Rust 검사에서 세 건이 실패했다. 익명 글과 그림 세 개를 둔 두 검사에서 글의 시작 위치와 너비가 4px씩 달랐다. 두 열에 걸친 글 검사에서는 성장 한도의 중간값이 달랐다. 아래 기준으로 검사를 다시 구성한다.

## 비교 모델

[CSS Grid 1 §11.5.1](https://www.w3.org/TR/2025/CRD-css-grid-1-20250326/#algo-spanning-items)의 마지막 단계에서 성장 한도가 무한인 대상 열은 기본 크기에 예정된 증가량을 더한 값으로 한도를 바꾼다. 증가량이 0일 때도 적용한다. 이 처리는 `f8e67dd02c`에서 엔진에 들어갔다. 10월에 계산한 [그림과 글](../../../../plan/c11-4-anonymous-text-multispan-images.md)과 [두 줄의 글과 그림](../../../../plan/c11-4-anonymous-grid-two-run-three-image-border-overflow.md)의 계산에서는 증가량이 0이면 한도가 계속 무한이라고 보았다. 당시 측정 기록은 그대로 보존한다.

1. 한 열을 차지하는 글 `XX`의 폭은 20px이다. 세 번째 열의 기본 크기와 한도가 20px이 된다.
2. 두 열씩 차지하는 너비 24px, 48px의 그림을 반영하면 첫 세 열은 12, 28, 20px이 된다. 이때 세 열의 성장 한도도 각각 12, 28, 20px이다.
3. 세 열에 걸친 그림의 폭 72px을 채우려면 12px이 더 필요하다. 세 열이 모두 한도에 도달했다. 한도를 넘겨 배분하는 단계에서 4px씩 더하면 16, 32, 24px이다. 글이 차지하는 칸은 48px에서 시작해 폭이 24px이고 글자 자체의 폭은 여전히 20px이다. 테두리가 2px이면 글이 차지하는 칸의 시작 위치는 50px이다.
4. [두 열에 걸친 글의 9가지 입력](../c11-4-direct-text-aspect-ratio-multispan-precomparison-2026-10-30/expected-values.json)도 같은 원리를 적용한다. 초기 한도는 무한이고, 두 열에 분배한 직후 한도는 각 열의 계산된 기본 크기와 같다. 이전 JSON의 `after_span_batch_growth_limits`만 이 계산으로 대체한다. 최종 크기와 나머지 단계는 모두 이전 값과 같아야 한다.

## Chrome 159 재측정

Agent Browser로 두 HTML 파일을 직접 열어 글꼴 로드와 그림 디코드 후 `#result`를 읽었다. 각각 순방향과 역방향에서 같은 너비를 확인했다. Chrome은 최종 열 너비를 제공한다. 중간 단계의 한도는 위 계산과 Rust 추적값으로 검사한다.

- [일반 Grid](../../../../tests/fixtures/css/c11/grid-track-sizing-c114-anonymous-text-multimage-precomparison.html) · [그림 두 개와 세 개의 관찰값](multimage-precomparison.json)
- [테두리와 넘침이 있는 Grid](../../../../tests/fixtures/css/c11/grid-track-sizing-c114-anonymous-text-two-run-three-image-border-overflow.html) · [그림 세 개와 글 두 개의 관찰값](two-run-three-image-border-overflow.json)

## 재검사

- 변경 전 기준에서 C11.4 검사 네 건과 C04.12 검사 두 건이 실패했다. 익명 글 장면 수의 경우 `f685ae62e`에서 작은 가나를 변환하는 장면 10개를 추가하고 이전 133개 검사만 남아 있었다. 143개가 서로 다른지와 추가된 10개가 변환 표의 이름 전체와 일치하는지를 검사한다.
- 아래 명령으로 179개 통과, 0개 실패, 761개 미선택을 확인했다. 두 열의 중간값은 9가지 경우를 검사하고, 두 그림을 받은 뒤의 중간 한도와 세 그림을 받은 뒤의 열 너비는 두 배치 순서 모두 확인했다.
- 모바일 검사기의 네 장면도 같은 수치로 갱신하고 `--list-scenes`에서 선택을 확인했다. 이 재검사에 Android와 iOS 앱 실행은 포함하지 않았다.

```sh
cargo test --locked -p spinon-runtime --lib --features c12-5-sticky-fixture-test,c13-1-overflow-clip-worker-test,c13-3-gesture-fixture-test,c14-1-live-v8-fixture-test,c11-1-grid-column-flow-mixed-cross-axis-fixture-test,c11-1-grid-intrinsic-tracks-fixture-test,c11-4-grid-track-sizing-fixture-test,c11-3-3-grid-implicit-named-lines-fixture-test,c04-12-root-html-text-paint-fixture-test,c19-2-box-paint-opacity-fixture-test -- c11_4 c114_ c04_12_root_html_ anonymous_text_multi_image::
```
