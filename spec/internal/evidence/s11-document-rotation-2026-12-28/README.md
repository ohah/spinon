# S11·U09 · 회전, 안전 영역과 앱 전환

2026-12-28 · 0.1.0-draft · [계약](../../0135-document-rotation.md) · [계획](../../../../plan/s11-document-rotation.md) · [모바일 수집](../../../../packages/cli/scripts/check-rotation.mjs) · [XCTest](../../../../packages/cli/scripts/rotation/Tests/Rotation.swift) · [웹 수집](../../../../packages/cli/scripts/rotation/web.mjs) · [재검사](../../../../packages/cli/scripts/rotation/verify.mjs)

Node 24.20.0, React 19.2.8, Android 17 API 37 ARM64 AVD, iPhone 17 Pro iOS 26.2 Simulator, Xcode 26.2, XcodeGen 2.45.4와 Chrome 159를 사용했다. 모바일은 개발 앱과 CLI inspect tree, 웹은 프로덕션 번들이다. 아래 명령은 새 경로와 전용 가상 기기를 사용한다. iOS는 기본 기기 집합에 만든 별도 Simulator를 사용했다.

```sh
for bundler in vite rspack
do
  mkdir -p "$OUT/$bundler"
  node packages/cli/scripts/check-rotation.mjs "$OUT/$bundler/android" "$bundler" android "$AVD"
  node packages/cli/scripts/check-rotation.mjs "$OUT/$bundler/ios" "$bundler" ios "$UDID"
  node packages/cli/scripts/rotation/web.mjs "$OUT/$bundler/web" "$bundler"
done
node packages/cli/scripts/rotation/verify.mjs "$OUT"
node packages/cli/scripts/rotation/verify.mjs spec/internal/evidence/s11-document-rotation-2026-12-28
```

|번들러|Android|iOS|Chrome|
|---|---|---|---|
|Vite 8.3.1|[8단계](vite/android/result.json)|[8단계](vite/ios/result.json)|[3단계](vite/web/result.json)|
|Rspack 2.2.7|[8단계](rspack/android/result.json)|[8단계](rspack/ios/result.json)|[3단계](rspack/web/result.json)|

- 각 모바일 경로에 initial → first → wide → second → resumed → third → portrait → fourth의 JSON과 PNG를 보존했다. 네 입력에 대한 클릭·타이머·프레임 누계는 각각 0, 1, 1, 2, 2, 3, 3, 4다. 네 실행에서 버튼은 같은 실행 안에서 노드 20, PID·세대·모듈의 식별값도 유지됐다. Home 전후 활성 해제 누계는 0에서 1로 변했다. Android의 기존 회전 설정 free와 각도 0을 복원했다.
- [Android 가로](vite/android/wide.json)의 화면은 2400×1080px, 안전 영역 안은 2264×943px, 배율은 2.625다. 버튼 중앙은 화면 기준 (1268, 684)이다. [iOS 가로](vite/ios/wide.json)는 874×402pt, 안전 영역 안은 750×382pt, 배율 3, 버튼 중앙은 (437, 232)다. [기기 표면 캡처](vite/ios/wide.png)는 세로 기준이다. 재검사에서 이때만 PNG의 두 축을 교환한다.
- Chrome의 599→600→599px 경계에서 높이는 48→56→48px, 색은 #244fca→#057a42→#244fca였다. 양쪽 모바일의 실제 회전에서 같은 값이 제출됐다. 배율로 환산한 OS 버튼의 네 좌표와 제출 상자는 물리 픽셀 기준 차이 2 미만이었다. 색은 브라우저 계산값과 제출한 배경색을 비교했다. GPU가 합성한 모든 픽셀을 비교하지 않았다.
- [Rust release 7개 발췌](runtime.txt)는 [무효화와 제출, 입력 소유권](../../../../crates/spinon-ffi/src/runtime_gpu/tests.rs)을 다룬다. 같은 Rust 소스의 워크스페이스 release 검사에서 발췌했다. 이 하위 검사는 모바일 회전 중 이전 세대 프레임을 주입한 결과가 아니다.
- 시험 도구를 바꾸기 전 [가로 입력](initial/rot-i1.json)은 [세로 기준 표면](initial/rot-i1.png)에서 idb로 가로 창의 중심을 전달했을 때 누계가 1에 머물렀다. 그 뒤 세 번은 [첫 화면](initial/rot-i2.png)에 버튼이 보이고 제출 트리가 있는데도 [첫째](initial/rot-i2.json), [둘째](initial/rot-i3.json), [셋째](initial/rot-i4.json)에서 수집기의 앱 이름·제목 조건에 맞는 접근성 목록을 얻지 못했다. 좌표 변환을 넣은 뒤에도 첫 단계에서 멈춰 그 변환은 검증하지 못했다. 이 네 시도는 여백 문구와 미디어 규칙을 추가하기 전이다. 최종 시험은 XCTest가 지정한 앱의 버튼을 직접 읽고 같은 좌표계에서 중앙을 탭했다. idb 조회 실패 원인은 미확인이다. VoiceOver나 TalkBack은 실행하지 않았다.
