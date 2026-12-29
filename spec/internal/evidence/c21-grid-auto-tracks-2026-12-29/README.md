# 고정 크기의 암시 트랙과 크기 조건

2026-12-29 · [판정 계획](../../../../plan/c21-grid-auto-tracks.md) · [범위](../../0157-container-size.md#고정-길이의-암시-트랙)

수정 전 열 우선의 자동 배치에서 두 번째 항목의 container-type이 unsupported_computed_value로 실패했다. 추가 칸의 모든 길이를 확정할 수 있는 축에서 실제 칸을 배치 엔진이 고르게 하고 자손의 크기를 다시 계산했다.

- [Chrome 159 원본](implicit.json)은 앞쪽과 뒤쪽에 생기는 칸, 행과 열의 변경, 여러 칸을 차지하는 자동 항목과 복원을 포함한 아홉 장면이다. 직접 지정한 영역과 비교하고, 별도로 계산한 좌표·너비·높이를 확인했다. 두 번 수집한 원본 바이트가 같았다. 두 비교값을 함께 바꾸는 경우 등 변조 일곱 건을 거부했다.
- [Rust 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests/grid_implicit.rs)은 기존 작업자와 새 작업자의 프레임과 상자 가장자리를 비교한다. 고정하지 않은 추가 칸, 순서가 잘못된 선, 양쪽 span이나 지나치게 긴 범위를 포함한 거부 사례도 검사한다.
- [문서 앱](../../../../packages/cli/scripts/dom/containerimplicit.css)에서는 세로 방향으로 채우는 Grid에서 첫 칸을 고정하고 다음 항목이 두 번째 열에 놓이는지 확인했다. 가로 방향과 명시 열로 바꾼 뒤 복원하는 동안 내용 크기는 192×176, 152×136, 192×176이었다. [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json) 각각 웹, Android 17 ARM64 AVD, iOS 26.2 Simulator에서 배율 1, 2.625, 3의 기록과 18항목을 두 번씩 비교했다. 아홉 장면을 모두 모바일에서 실행한 것은 아니다. 실기기 성능과 내재 길이 계산은 판정하지 않았다.

```sh
d=spec/internal/evidence/c21-grid-auto-tracks-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" containerimplicit
node packages/cli/scripts/dom/verify-grid-implicit.mjs --verify "$d/implicit.json"
cargo test --locked -p spinon-runtime --features cli-document-inspect --lib partial_layout_tests
```

새 Chrome 기록은 --collect와 비어 있는 새 파일 경로로 수집한다.
