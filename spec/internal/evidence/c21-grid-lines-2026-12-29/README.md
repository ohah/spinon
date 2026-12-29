# 고정 트랙 안에서 한쪽 선과 상대 범위로 지정한 크기 기준

2026-12-29 · [구현 전 조건](../../../../plan/c21-grid-lines.md) · [계약](../../0157-container-size.md#한쪽-선과-상대-범위)

기존 구현은 크기 조건을 계산할 때 양의 선 번호 두 개를 요구했다. 두 번째 칸을 `grid-column: 2`로 지정한 시험에서 container-type의 unsupported_computed_value를 재현했다. 변경 후 고정 트랙에 들어가는지 먼저 판단하고 원래 선 번호로 배치한 상자를 측정한다. grid-template-areas가 추가하는 칸이 있으면 끝에서 센 위치도 달라지므로 별도 거부 입력으로 확인했다.

- [Chrome 159 표준 모드](lines.json)에서 직접 계산한 좌표·너비와 높이를 14개 장면의 상자 다섯 개와 대조했다. 두 번 수집한 기록이 바이트 단위로 같았다. 행 누락, 위치, 간격, 크기 조건 결과, 선 지정, 배율을 하나씩 바꾼 여섯 사본은 검사에서 모두 실패했다.
- Rust에서 [명시 영역과 실패 입력](../../../../crates/spinon-runtime/src/session/ua_cascade/partial_layout_tests.rs)을 대조했다. 이전 상태를 사용한 계산과 새 계산의 프레임 및 박스 가장자리가 같았다. 같은 선이나 역순, 위치 미정, 이름, 과도한 span과 고정 트랙 밖의 칸에는 기준을 제공하지 않았다. 기존 [선과 정렬](../c21-grid-containers-2026-12-29/README.md) 검사도 유지했다.
- [문서 앱 입력](../../../../packages/cli/scripts/dom/containerline.css)은 처음에 한쪽 선만 쓰고 변경 시 끝에서 센 선과 span을 사용한다. 기준의 내용 크기는 192×176에서 152×136으로 줄었다가 돌아온다. [Vite](vite/chrome.json)와 [Rspack](rspack/chrome.json) 각각 웹, Android 17 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 18항목을 두 번 검사했다. 배율은 각각 1, 2.625, 3이다. 모바일은 변경과 복원 한 경로를 실행했다. 실기기와 모든 14개 장면의 모바일 동작은 판정하지 않았다.

```sh
d=spec/internal/evidence/c21-grid-lines-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" containerline
node packages/cli/scripts/dom/verify-grid-lines.mjs --verify "$d/lines.json"
cargo test --locked -p spinon-runtime --features cli-document-inspect --lib partial_layout_tests
cargo test --locked -p spinon-layout -p spinon-style-to-layout --lib
```

새 Chrome 원본을 얻으려면 --collect 뒤에 사용하지 않은 파일 경로를 지정한다.
