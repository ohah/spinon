# J14 · 화면 상태와 편집기 수명

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/j14-platform-state.md) · [API](../../../api/platform.md) · [앱](../../../../packages/cli/examples/platform/App.jsx) · [검사기](../../../../packages/cli/scripts/check-platform.mjs)

Node 24.20.0과 React 19.2.8, Vite 8.3.1과 Rspack 2.2.7의 문서 앱을 사용했다. 각 실행에서 번들과 소스맵의 해시를 확인하고 같은 이름의 JSON과 PNG를 함께 기록했다. 전용 시뮬레이터에서 하드웨어 키보드를 분리하고 화면 키보드를 사용한다. 한 장치에 두 검사기를 동시에 연결하지 않는다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-platform.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
node packages/cli/scripts/check-platform.mjs "$OUT/disabled" "$AVD" "$UDID" "$IDB_SOCKET" vite disabled
node --test packages/platform/test/*.test.mjs packages/cli/test/platform.test.mjs
xcrun clang++ -std=c++20 -DSPINON_ENABLE_C04_RUNTIME_GPU=1 -DSPINON_PLATFORM_EVENTS=1 \
  -Ipackages/cli/native -Ipackages/cli/scripts/platform -Icrates/spinon-ffi/include \
  packages/cli/scripts/platform/check.cc -o "$OUT/check"
"$OUT/check"
```

|환경|Vite|Rspack|관찰|
|---|---|---|---|
|Chrome 159|[입력](vite/web-initial.json) · [다른 탭에서 복귀](vite/web-resume.json)|[입력](rspack/web-initial.json) · [복귀](rspack/web-resume.json)|가시성 변경으로 활성 → 정지 → 활성, 키보드와 창 가장자리 미상|
|Android 37.1 ARM64 AVD|[처음](vite/android-initial.json) · [키보드](vite/android-keyboard.png) · [입력](vite/android-edit.json)|[입력](rspack/android-edit.json) · [닫기](rspack/android-dismiss.json) · [복귀](rspack/android-resume.json)|배율 2.625에서 위 51.81, 아래 24, 키보드 336.381 → 0|
|iOS 26.2 ARM64 시뮬레이터|[처음](vite/ios-initial.json) · [키보드](vite/ios-keyboard.png) · [입력](vite/ios-edit.json)|[입력](rspack/ios-edit.json) · [닫기](rspack/ios-dismiss.json) · [복귀](rspack/ios-resume.json)|위 62, 아래 34, 창과 키보드의 겹침 335 → 0|

웹 2단계와 모바일 각 5단계를 두 번들러에서 통과했다. 첫 문단의 실제 좌표를 위·왼쪽의 여백과 24픽셀 패딩의 합과 비교했다. 모바일은 필드를 탭한 뒤 OS를 통해 73을 입력했다. JS 문단과 네이티브 편집기의 값이 일치했다. 키보드 닫기와 홈에서 복귀한 뒤 값이 유지되고 해제된 구독은 호출되지 않았다. 별도 Vite 앱은 설정을 생략해 [Android](disabled/android-unavailable.json)와 [iOS](disabled/ios-unavailable.json)에서 모두 미지원으로 표시됐다. 실기기와 물리 키 입력의 결과는 포함하지 않는다.

## 초기 실패와 수정

- 첫 iOS [입력 탭 결과](initial/ios-keyboard.png)와 [트리](initial/ios-keyboard.json)에 키보드가 남지 않았다. 하드웨어 키보드를 분리한 뒤에도 재현됐다. 별도 진단 앱의 [변경 전 순서](initial/ios-before.txt)에서 키보드가 열렸지만 그리기 직후 컨트롤을 읽지 못해 편집이 종료됐다. 새 문서가 반영된 뒤 같은 번호의 입력란을 다시 만들었다.
- [조회](../../../../crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs)가 이전 화면을 거절하면 [앱 호스트](../../../../packages/cli/native/app.h)가 최신 장면을 표시한 경우에만 다시 읽는다. [변경 후 진단](initial/ios-after.txt)에서 동일한 노드 22의 편집기와 포커스가 유지됐다. [별도 C++ 검사](../../../../packages/cli/scripts/platform/check.cc)는 빈 목록, 조회 실패, 최신 장면, 재조회 실패와 표시 실패를 구분한다. 진단 코드는 앱에 넣지 않았다.
- 예제에 입력 확인 문단을 추가할 때 웹 기대 목록도 갱신했다. 진단과 일반 실행이 겹쳐 이름이 같은 다른 시험 앱의 화면을 읽을 수 있었던 iOS 실행은 제외했다. 검사기가 전용 장치의 다른 스피논 시험 앱 설치 여부를 확인한다. 표에는 독립 실행만 포함했다.
