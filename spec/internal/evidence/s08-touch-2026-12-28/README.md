# SC-INPUT-001 · 탭 진행 중 버튼 교체

2026-12-28 · 0.1.0-draft · [사전 판정](../../../../plan/s08-touch.md) · [입력 경계](../../0144-button-click.md) · [앱](../../../../packages/cli/scripts/gesture/App.jsx)

React 19.2.8, Node 24.20.0, Vite 8.3.1과 Rspack 2.2.7의 프로덕션 빌드다. iPhone 17 Pro iOS 26.2 Simulator와 Android 17 API 37 ARM64 AVD에 같은 위치와 크기의 버튼 하나를 표시했다. 첫 클릭 뒤 50ms 타이머마다 키를 바꾸고 81에서 멈춘다. 각 기록의 호출 수는 처음·교체 중·마지막 버튼 순서다.

| 경로 | 이동 후 | 정상 탭 및 교체 중 180ms 접촉 후 | 마지막 180ms 접촉 후 | 핸들러 제거 후 |
| --- | --- | --- | --- | --- |
| 수정 전 Vite [Android](before/android-steps.json)·[iOS](before/ios-steps.json) | 0 0 0 | 1 1 0 | 1 1 1 | 1 1 1 |
| 수정 후 Vite [Android](vite/android-steps.json)·[iOS](vite/ios-steps.json) | 0 0 0 | 1 0 0 | 1 0 1 | 1 0 1 |
| 수정 후 Rspack [Android](rspack/android-steps.json)·[iOS](rspack/ios-steps.json) | 0 0 0 | 1 0 0 | 1 0 1 | 1 0 1 |
| Chrome 159.0.8154.113 [Vite](vite/web.json)·[Rspack](rspack/web.json) | 0 0 0 | 1 1 0 | 1 1 1 | 1 1 1 |

Chrome의 별도 headless 프로필에서 CDP로 실제 터치 이벤트를 보냈다. 두 번 모두 교체 중 document 캡처에 기록된 touchstart의 대상 번호는 14, click은 18이었다. 이 구간의 touchend는 document에서 관찰되지 않았다. 일반 브라우저의 결과와 모바일의 재지정 금지 조건이 다르다. 웹은 재지정 금지 기준에 실패했으며 브라우저 동작을 그대로 유지했다. 설치된 별도 HeadlessChrome 153으로 한 사전 실행은 표의 비교에서 제외했다.

## 취소 경로

- [Android Vite](vite/android.txt)·[Rspack](rspack/android.txt)에서 별도 앱의 UiAutomation으로 이동 후 취소, 이동 없는 취소, 두 번째 포인터의 진입과 해제를 보냈다. 각 단계 후 원래 버튼과 호출 0을 확인했다. 숫자는 MotionEvent 동작 값이고 +는 OS 입력 주입 성공, -는 주입 거부다. 취소 뒤 MOVE·UP과 중복 UP은 OS에서 거부했다. 앱에 도착했다고 판정하지 않는다.
- [iOS Vite](vite/ios.txt)·[Rspack](rspack/ios.txt)는 XCTest 전용 iPhone 17 Pro iOS 26.2 Simulator에서 twoFingerTap 후 원래 버튼의 위치와 호출 0을 확인했다. 바로 이어 한 번 탭한 결과는 1이다. 단일 접촉은 별도 동일 모델에서 idb로 확인했다. UIKit에 임의로 중복 종료나 취소 이벤트를 주입하지 않았다.
- Chrome의 별도 페이지에서 이동·취소 후 접촉 2개를 보냈다. 버튼은 그대로이며 두 번 모두 호출 0이다. 모바일의 일반 이동은 버튼 중앙에서 높이만큼 위로 이동한 후 손을 뗐다.

검사로 보장하는 것은 위 입력의 결과다. 모바일에서 타이머 교체 중 들어간 각 손가락의 시작·끝 프레임 ID, 실제 표시 지연, 큐 사이 경합의 발생 빈도, 물리 기기, 공개 PointerEvent 순서는 측정하지 않았다.

## 재현

[프로젝트](../../../../packages/cli/scripts/gesture/spinon.json)를 같은 번들러로 웹·Android·iOS 각각 빌드한다. 디렉터리 이름은 web, android, ios로 두고 각 빌드의 JSON 출력은 같은 상위 경로에 web.json, android.json, ios.json으로 저장한다. 미리 설치된 앱이 없는 전용 기기, 절대 경로와 새 출력 폴더를 사용한다.

```sh
g=packages/cli/scripts/gesture
node "$g/mobile.mjs" "$base" android "$avd" "$socket" "$base-android"
node "$g/mobile.mjs" "$base" ios "$sim" "$socket" "$base-ios"
sh "$g/android.sh" "$avd" "$base/android" "$base-multi"
sh "$g/ios.sh" "$xctest_sim" "$base/ios" "$base-two"
node "$g/web.mjs" "$base" "$chrome" "$base-web"
node "$g/check.mjs" "$out/$bundler" "$bundler" "$base" "$base"
```

저장한 기록의 재검사에서는 앱과 입력 코드, 네이티브 소스 해시, 단계, 호출 수, 브라우저 이벤트 순서와 신뢰 여부, OS의 주입 결과를 대조한다. 캡처는 PNG 서명만 검사한다.

```sh
for b in vite rspack; do
  node packages/cli/scripts/gesture/check.mjs "spec/internal/evidence/s08-touch-2026-12-28/$b" --verify
done
```
