# 정수 반복과 직접 나열한 Grid 길이 비교

2026-12-29 · [비교 계획](../../../../plan/c21-grid-repeat.md) · [계약](../../0157-container-size.md#정수-횟수로-반복한-고정-길이)

기존 크기 기준 판정은 모든 반복을 거부했다. 40px 다음에 108px 두 칸을 반복한 상자에서 container-type의 unsupported_computed_value를 재현했다. 수정 후에는 반복 안의 고정 길이와 전개할 칸 수를 검사하고 실제 배치에서 얻은 크기를 사용한다.

- [Chrome 159 원본](repeated.json)은 두 행과 두 열의 반복, 서로 다른 길이를 묶은 반복, 두 반복 사이에 일반 트랙이 있는 경우와 복원까지 다섯 장면이다. 각 장면에서 바깥 상자와 네 자손의 좌표·너비·높이를 반복 표기, 펼친 표기와 계산한 기대값 사이에 대조했다. 두 번 수집해 바이트가 같았다. 두 표기의 자손 너비를 같이 바꾼 경우 등 변조한 기록 일곱 건은 거부했다.
- [Rust 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/grid_repeat.rs)은 열과 행, 선의 조합이 바뀐 후 재사용한 작업자와 새 작업자의 결과를 대조한다. 직접 나열한 트랙을 같은 문서에 덮어써도 프레임과 상자 가장자리가 같았다. 반복 안의 fr, auto와 백분율, auto-fit과 auto-fill은 계속 거부했다.
- [문서 앱](../../../../packages/cli/scripts/dom/containerrepeat.css)은 한 가지 변경과 복원 경로를 실행했다. [Vite](vite/chrome.json) 및 [Rspack](rspack/chrome.json) 각각 웹과 Android 17 ARM64 AVD, iOS 26.2 Simulator에서 18항목을 두 번씩 확인했다. 1, 2.625, 3배에 각각 대응하는 Chrome 관측값을 사용했다. 다른 모든 반복 입력과 실기기 성능은 확인 범위 밖이다.

```sh
d=spec/internal/evidence/c21-grid-repeat-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" containerrepeat
node packages/cli/scripts/dom/verify-grid-repeat.mjs --verify "$d/repeated.json"
cargo test --locked -p spinon-runtime --features cli-document-inspect --lib partial_layout_tests
```

새 Chrome 기록을 얻을 때 --collect 뒤에 사용하지 않은 파일 경로를 준다.
