# J12 · 콜백 안에서 다른 크기 알림을 해제하는 경우

2026-12-29 · [계획과 판정 기준](../../../../plan/j12-resize-batches.md) · [전달 규칙](../../0145-layout-observers.md#크기-알림-도중의-등록-변경)

Chrome 159 표준 모드의 [수정 전 원본](before.json)과 [대상 순서](order.json)를 기준으로 삼았다. 첫 콜백에서 뒤 관찰자의 첫째·둘째·전체 해제, 같은 대상 재등록, 상자 변경, 같은 상자 유지, 전체 해제 뒤 등록, 변경 없는 경우를 나누었다. 첫 전달과 다음 전달, 너비 72 → 88 → 72 CSS px 변경까지 각 4단계다.

수정 전 Vite Android에서 첫째를 해제했는데도 [첫 전달](before-android/android-run1.json)에 box 72, empty 44가 함께 남았다. 이 실행은 첫 입력에서 중단했다. 수정본과 앱 식별자는 다르며 기기 조건과 소스·입력·CSS·앱 파일의 해시가 모두 같다. 수정 뒤에는 empty 44만 남는다. 등록 상자 교체는 뒤로 보내고 같은 설정의 중복 등록은 원래 순서를 유지한다.

웹, Android 17 ARM64 AVD, iOS 26.2 Simulator 각각 Vite와 Rspack으로 빌드했다. 앱 6개에서 시작과 두 번의 검사 화면을 저장했다. 두 입력에서 매번 32개 결과가 일치했다. Chrome 배율 1, 2.625, 3에서 원본과 별도로 계산한 기대값도 대조했다.

```sh
d=spec/internal/evidence/j12-resize-batches-2026-12-29
node packages/cli/scripts/verify-dom.mjs "$d" batches
node packages/cli/scripts/dom/verify-batches.mjs "$d"
node --test packages/cli/test/resize-batches.test.mjs
```

Node 검사는 512개 한도에서의 변경과 해제, 대기 중인 교차 관찰 항목을 따로 다룬다. 화면 파일은 실행 기록이며 픽셀 단위 동등성, 실제 기기나 페인트 전에 일어나는 동기 반복을 판정하지 않는다.
