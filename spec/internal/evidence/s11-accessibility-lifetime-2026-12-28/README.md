# S11·U08 · iOS 접근성 동작의 수명

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/s11-accessibility-lifetime.md) · [계약](../../0109-document-controls.md#ios의-접근성-활성화) · [시험 대리자](../../../../packages/cli/scripts/activation/activate.mm) · [실행기](../../../../packages/cli/scripts/activation/check.mjs) · [입력 앱](../../../../packages/cli/scripts/activation/App.jsx)

Node 24.20.0, React 19.2.8, Xcode 26.2와 iPhone 17 Pro iOS 26.2 Simulator에서 실행했다. [제품 뷰](../../../../packages/cli/native/ios.mm)의 앱 대리자를 상속한 시험 전용 앱을 빌드했다. React 프로덕션 번들과 Rust release·V8을 사용했다. 앱은 마운트 1.6초 후 두 요소의 key를 바꿔 같은 위치에 새 요소를 놓는다. 시험 코드는 교체 전 UIKit 객체를 보관했다가 교체 후 접근성 프레임이 같고 이전 이름이 사라졌을 때 직접 accessibilityActivate를 호출한다. 각 호출 사이에 450ms 이상 대기하고 누계와 반환값을 기록했다.

```sh
runner=packages/cli/scripts/activation/check.mjs
node "$runner" "$OUT/vite" "$UDID" vite button
node "$runner" "$OUT/rspack" "$UDID" rspack link
node "$runner" "$OUT/vite-late" "$UDID" vite link --queue
node "$runner" "$OUT/rspack-late" "$UDID" rspack button --queue
```

|첫 호출|수정 전|수정 후|순서를 바꾸고 대기 중 불일치 주입|
|---|---|---|---|
|Vite 8.3.1 버튼|[2·1](vite-before.json) · [화면](vite-before.png)|[1·1](vite-after.json) · [화면](vite-after.png)|[링크 우선](vite-queue.json) · [화면](vite-queue.png)|
|Rspack 2.2.7 링크|[1·2](rspack-before.json) · [화면](rspack-before.png)|[1·1](rspack-after.json) · [화면](rspack-after.png)|[버튼 우선](rspack-queue.json) · [화면](rspack-queue.png)|

- 숫자는 버튼·링크 순서다. 각 번들러 안에서 JS, 소스맵, HTML의 크기·해시와 V8 리비전은 같다. 수정 전은 d68acad84의 ios.mm이다. 최초 호출이 입력 epoch를 변경해 바로 다음 이전 객체는 거절됐다. 따라서 이전 버튼과 링크를 각각 첫 순서로 실행했다.
- 수정 전에는 타이머로 위치의 대상이 바뀌어도 입력 epoch가 유지돼 이전 객체가 새 객체의 동작을 요청했다. 수정 후 두 이전 객체, 비활성 버튼과 성공한 버튼의 중복 호출은 false였다. 현재 버튼과 링크만 각각 한 번 성공했다.
- --queue에서는 보관한 동작 블록 자체를 다시 호출해 false를 확인했다. 시험 코드가 현재 좌표와 일치하지 않는 순번을 렌더 큐로 보내고 접근성 객체를 다시 받은 다음, 누계가 0·0으로 보존되고 이후 정상 호출이 가능한지 확인했다. 이 주입은 불일치 처리 검증에 한정한다.
- 같은 뷰의 일반 입력은 [회전 시험](../s11-document-rotation-2026-12-28/README.md)을 수정 후 두 번들러에서 다시 실행했다. [Vite](vite-rotation.json)와 [Rspack](rspack-rotation.json)에서 노드와 JS 식별값을 보존하고 네 번 모두 정상 처리했다. OS의 VoiceOver 읽기나 실제 기기 측정은 포함하지 않는다.
