# 숨긴 이미지와 면적이 0인 이미지의 크기

2026-12-31 KST · 0.1.0-draft · [사전 비교](../../../../plan/r01-image-boxes.md) · [계약](../../0142-layout-read.md#그리지-않은-이미지) · [적합성 검사](../x16-image-boxes-2026-12-31/README.md)

## 원인과 변경

- `1c0188a2e`에서 [기존 조회](../r01-image-dimensions-2026-12-31/README.md)는 그리기 명령에서 내용과 원본 크기를 읽었다. 숨기거나 내용의 한 축이 0이면 그리기 목록에 이미지가 없었다. [첫 Android 실행](first/android-run1.json)에서는 숨긴 그림의 바깥 상자를 찾지 못해 NotSupportedError가 먼저 발생했다.
- [비교 앱](../../../../packages/cli/scripts/dom/imageboxes.js)은 이 예외가 났을 때만 자연 크기 두 축도 확인하도록 보강했다. Vite 웹은 두 번 모두 12행이 일치했다. [Android](before/vite/android-run1.json)와 [iOS](before/vite/ios-run1.json)에서는 두 번씩 숨긴 상자와 원본 크기가 모두 누락됐다. [Rust 검사](../../../../crates/spinon-runtime/src/session/ua_cascade/runtime_layout/root_html_default_render/flex_tests/inline_png_cache.rs)도 변경 전에는 36, 24, 24, 16을 기대한 자리에서 모두 0을 받았다.
- 배치 결과에 원본 픽셀 치수를 보관하고, 같은 문서의 제출 장면을 확인한 뒤 그 배치의 프레임에서 내용 크기를 읽는다. Rust에서 그리기 명령의 부재, 다른 원본 1×4, 표시 해제, 이전 장면과 새 문서 조합의 거절을 확인한다. [설치 파일 대조](payload.json)에는 같은 Vite 입력으로 바뀐 모바일 실행 파일과 일치한 스크립트·셸의 해시가 있다.

## 실행 결과

React 19.2.8, Vite 8.3.1과 Rspack 2.2.7, Chrome 159, Android 17 ARM64 AVD, iOS 26.2 Simulator에서 확인했다. [배율 1](vite/chrome.json), [2.625](vite/chrome-2.625.json), [3](vite/chrome-3.json)의 기준값은 같다. 두 번들러의 세 플랫폼에서 두 번씩 모두 12행이 일치했다.

- 모든 단계의 원점은 (24, 24)다. 숨긴 36×24 상자와 한 축이 0인 0×18, 27×0, 두 축이 0인 상자에서도 최초 원본은 24×16이다. 22×48의 바깥 상자에는 너비 0, 높이 26의 내용이 있다.
- 52×36인 상자의 내용 30×14는 숨긴 채 원본을 10×10으로 바꾸고 표시를 복원할 때도 같다. 빈 상자에서 처음 원본으로 되돌리면 24×16이고 시트를 해제하면 72×48로 배치된다. [기존 이미지 39행](imagedimensions/vite/chrome.json)과 [기본 배치 17행](layout/vite/chrome.json)도 여섯 조합에서 각각 두 번씩 일치했다.
- 원본이 없는 이미지, 분리한 뒤에도 원본 크기를 유지하는 동작, display가 none인 이미지의 브라우저 호환성, 실제 픽셀 일치와 실기기 동작은 이 결과로 판정하지 않는다.

## 재현

별도 기기 집합의 iOS 시뮬레이터, idb 소켓, Android 에뮬레이터와 새 출력 경로를 지정한다. 변경 전 오류는 위 커밋에 입력과 실행기만 적용하고 Vite의 imageboxes 뒤에 `--before-image-boxes`를 붙여 확인할 수 있다.

```sh
for kind in imageboxes imagedimensions layout
do
  for bundler in vite rspack
  do
    node packages/cli/scripts/check-dom.mjs "$out/$kind-$bundler" "$android" "$ios" "$socket" "$bundler" "$kind"
  done
done
```

기록 검사와 Rust의 회귀 검사는 저장소 루트에서 실행한다.

```sh
dir=spec/internal/evidence/r01-image-boxes-2026-12-31
node packages/cli/scripts/dom/verify-image-boxes.mjs "$dir"
node packages/cli/scripts/verify-dom.mjs "$dir" imageboxes
node packages/cli/scripts/verify-dom.mjs "$dir/imagedimensions" imagedimensions
node packages/cli/scripts/verify-dom.mjs "$dir/layout" layout
cargo test --locked -p spinon-runtime --lib inline_png_cache::
```
