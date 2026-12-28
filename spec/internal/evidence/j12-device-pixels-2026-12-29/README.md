# J12 · 기기 픽셀 크기의 반올림과 알림

[구현 전 계획](../../../../plan/j12-device-pixels.md) · [계약](../../0145-layout-observers.md)

## Chrome에서 비교한 계산 방법

macOS ARM64 HeadlessChrome 159.0.8154.113의 표준 모드에서 배율 1, 2.625, 3으로 각각 실험했다. content와 border의 chrome 파일에 좌표와 CSS 크기, 실제 보고한 기기 픽셀 크기를 순서대로 남겼다.

- pixels-oracle.mjs의 54개 조합에서 패딩과 테두리 때문에 내용 시작점은 테두리보다 가로 11px, 세로 9px 안쪽이다. 배율 2.625에서 내용 길이에 배율을 곱해 반올림하면 13개, 내용 시작점과 끝점을 반올림해 빼면 12개가 달랐다.
- pixel-borders.mjs의 114개 조합에는 음수 위치와 소수 크기, 0도 있다. 같은 배율에서 길이만 반올림하면 21개가 달랐다.
- 테두리 시작 좌표와 거기에 내용 길이를 더한 좌표에 각각 배율을 적용하고 반올림해 뺀 값은 세 배율의 504개 조합에서 두 축 모두 일치했다. 저장된 입력 순서와 불일치 수까지 verify-edges.mjs로 다시 검사한다.

## 문서 앱

Node 24.20.0, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션으로 웹, Android 17 API 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator에서 6개 앱을 실행했다. 앱마다 초기 화면과 두 번의 실행을 남겼다. 21행씩 같은 배율의 Chrome과 일치했다.

내용 크기가 10×31 CSS px인 상자를 가로 0→2→0px로 옮겼다. 웹과 iOS에서 보고한 너비는 각각 10과 30으로 일정했다. Android 배율 2.625에서는 26→27→26으로 바뀌어 기기 픽셀 관찰자만 세 번 알렸다. 두 CSS 상자 관찰자는 한 번씩 알렸다. 잘못된 종류를 지정하면 TypeError가 발생하며 기존 등록은 유지됐다. 테두리 기준으로 다시 등록하면 한 번 더 알리고 해제 후에는 추가 호출이 없었다.

```sh
d=spec/internal/evidence/j12-device-pixels-2026-12-29
node "$d/verify-edges.mjs"
node packages/cli/scripts/verify-dom.mjs "$d" pixels
```

가로쓰기의 단일 상자를 확인했다. 다른 브라우저의 반올림, 변환과 다단, 세로쓰기, 표시 완료 시점과 실기기는 확인하지 않았다.
