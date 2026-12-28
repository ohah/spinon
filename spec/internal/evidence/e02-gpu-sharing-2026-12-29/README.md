# E02 · 반복 글자와 이미지의 GPU 자원

2026-12-29 · [비교 계획](../../../../plan/e02-gpu-sharing.md) · [내부 계약](../../0150-gpu-sharing.md)

## Metal 전후 대조

macOS arm64, Rust 1.100.0, wgpu 30.0.1의 기본 테스트 빌드로 확인했다. [변경 전](beforetest.txt)은 이전 렌더러에 같은 반복 글자·이미지와 256픽셀 검사를 붙인 결과다. [변경 후](verify.txt)는 혼합 글자와 배치 예외 검사를 포함한다. 두 파일은 관련 관찰 행과 테스트 합계의 발췌다.

| 입력 | 변경 전 | 변경 후 |
| --- | ---: | ---: |
| 2×2 마스크 64개의 아틀라스 픽셀 버퍼 | 256바이트 | 4바이트 |
| 1×1 그림 18개를 가리키는 서로 다른 Metal 텍스처 | 18 | 1 |
| 인접한 두 이미지 위의 반복 글자와 양쪽 잘림 | 256/256 | 256/256 |

- [이미지](../../../../crates/spinon-render-wgpu/src/renderer/images_tests.rs)는 새 장면의 모든 그리기 범위와 노드별 키를 읽고 실제 wgpu 텍스처 핸들을 비교한다. 문서 변경과 이동 뒤에도 한 개를 공유한다. 한 곳의 색과 다른 곳의 보간만 바꿔 3개가 되고, 복원하면 다시 1개다. 너비가 0인 표면 오류 뒤에도 기존 참조가 남았다. 빈 장면과 렌더러 교체, 문서 세대 교체 후에는 다른 객체다.
- [글리프](../../../../crates/spinon-render-wgpu/src/renderer/glyphs_tests.rs)는 위치가 다른 동일한 마스크 64개와 서로 다른 모양·픽셀·RGBA를 구분한다. [실제 합성](../../../../crates/spinon-render-wgpu/src/readback_tests/color_glyphs.rs)은 불투명 파란 그림 두 장 위의 빨간 마스크를 잘라 네 가지 알파에서 각각 픽셀을 읽었다. 클립 안의 빨강과 파랑은 각각 마스크 값과 255에서 그 값을 뺀 값이고 양 끝의 열은 파랑이다.
- 변경 전 추가 검사 2개가 예상대로 실패했다. 첫 변경 후 기존 높이 초과 검사는 같은 4×8 마스크 3개가 한 칸에 들어가 실패했다. 서로 다른 마스크 3개는 높이 16으로 한도 15에서 거부하고 동일한 마스크 3개는 높이 8로 성공하는 두 경우를 검사했다. 5×4 배치가 4×6으로 커질 때는 원래 배치를 유지했다. 최종 87개가 통과했다.

```sh
cargo test --locked -p spinon-render-wgpu --lib -- --nocapture
cargo clippy --locked -p spinon-render-wgpu --all-targets -- -D warnings
```

## 모바일과 웹

Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7, Chrome 159, Android API 37.1 ARM64 16 KiB AVD 2.625배와 iOS 26.2 iPhone 17 Pro Simulator 3배를 썼다. 각 하위 경로의 build.json, 단계별 JSON과 PNG가 원본이다.

[글자 결과](type/results.jsonl)는 개발 앱에서 4단계씩 6조합, 216개 상자를 비교한다. 한글 줄바꿈, 결합 문자, 양방향 글과 이모지 표시를 검사했다. 배치 오차 0, 접근성 경계 오차는 최대 0.191 CSS px 미만이다. [그림 결과](png/results.json)는 릴리스 앱에서 6단계씩 6조합이다. 11개 요청의 순서, 느린 응답, 오류 뒤 유지, 다시 받기와 색을 대조했다. 그림 30개의 가장자리 오차가 최대 0.5 물리 픽셀이었다.

```sh
# B는 vite 또는 rspack, P는 web, android 또는 ios다.
# 전용 모바일 기기의 ID와 iOS idb 소켓을 쓴다. 웹은 두 자리에 - 를 쓴다.
node packages/cli/scripts/check-css-counter.mjs "$OUT/type/$B/$P" "$B" "$P" "$ID" "$SOCKET" type
node packages/cli/scripts/png/run.mjs "$OUT/png/$B/$P" "$B" "$P" "$ID" "$SOCKET"
node packages/cli/scripts/type/verify.mjs "$OUT/type"
node packages/cli/scripts/png/verify.mjs "$OUT/png"
```

공유 대상 검색과 임시 목록에도 비용이 든다. 핸들 개수와 픽셀 버퍼 길이를 실제 기기에서의 메모리 절감량으로 환산하지 않았다. 다른 문서에서의 처리 지연, 실제 단말의 화면 출력과 보조 기술은 측정하지 않았다.
