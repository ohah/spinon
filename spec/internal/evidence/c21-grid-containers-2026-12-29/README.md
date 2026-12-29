# 고정 트랙의 Grid 항목과 컨테이너 단위

2026-12-29 · [구현 전 기준](../../../../plan/c21-grid-containers.md) · [지원 범위](../../0157-container-size.md#고정-트랙의-grid-항목)

수정 전에는 명시적 배치도 container-type에서 거부했다. 열과 행의 길이를 바꾸면 같은 배치 안에서 내용 상자의 크기를 다시 읽도록 했다. 늘이지 않는 축의 자식이 너비를 키우는 오류도 발견했다. justify-self가 start인 경우 자식의 35px이 테두리와 패딩에 더해져 67px이었다. 정렬과 자동 여백을 고려해 빈 내용으로 계산한 뒤 Chrome의 32px과 같아졌다.

- [선·트랙 9장면](tracks.json)은 내용 192×176, 152×136, 소수점, 0×0, 두 열에 걸친 항목, 고정한 항목, 원상 복원에서 상자 다섯 개의 위치와 길이를 비교한다.
- [정렬 8장면](alignment.json)은 부모와 항목의 정렬, 자동 여백과 4px 여백, 명시한 높이를 비교한다. 이 측정은 높이가 0일 때 오류를 유도하는 필터를 뺀 입력이다. Chrome 159 표준 모드에서 두 번 수집한 원본이 각각 일치했다.
- Rust에서 이전 계산 재사용과 새 계산, inline-size의 세로 기준 제외, 최초 측정 전 0 조건, 암시 배치와 가변 트랙 거부를 검사했다.
- 웹, Android 17 ARM64 AVD와 iOS 26.2 Simulator에서 Vite와 Rspack으로 생성한 앱 6개를 확인했다. 각 앱에서 열과 행 변경·복원 18항목을 두 번씩 실행했다. 정렬 8장면 전체를 모바일에서 실행한 것은 아니다.

```sh
d=spec/internal/evidence/c21-grid-containers-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" containergrid
node packages/cli/scripts/dom/verify-grid-inputs.mjs --verify "$d/tracks.json"
node packages/cli/scripts/dom/verify-grid-inputs.mjs --verify-alignment "$d/alignment.json"
cargo test --locked -p spinon-runtime --features cli-document-inspect --lib partial_layout_tests::measured_grid
```

새 Chrome 관측에는 같은 명령에서 --collect 또는 --collect-alignment와 비어 있는 새 파일 경로를 사용한다. 자동 배치, 내재 트랙과 실기기 동작은 판정하지 않았다.
