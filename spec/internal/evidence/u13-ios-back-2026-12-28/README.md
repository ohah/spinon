# U13 · iOS 문서 앱의 가장자리 이동

2026-12-28 · [계획](../../../../plan/u13-ios-back.md) · [앱](../../../../packages/cli/examples/history/App.jsx) · [검사기](../../../../packages/cli/scripts/check-ios-back.mjs)

전용 iPhone 17 Pro iOS 26.2 Simulator 402×874포인트에서 프로덕션 빌드에 idb로 탭과 한 손가락 드래그를 보냈다. 각 단계는 현재 화면을 캡처한 다음 동작을 보낸다. 다음 단계의 OS 접근성 제목으로 이동을 판정한다. 최초 화면을 조회할 때 앱 이름만 먼저 보이는 경우에는 텍스트 노드를 기다린다.

- [변경 전 Vite](before/result.json)와 [변경 후 Vite](vite/result.json)의 앱 번들·소스맵·셸은 같다. 변경 전 상세 43에서 왼쪽 2pt부터 282pt까지 밀어도 그대로였다. 변경 뒤 [Vite](vite/returned.json)와 [Rspack](rspack/returned.json)은 처음 목록으로 돌아왔다. 앱이 방문 키와 주소, 두 검색값과 해시를 확인했다. 두 빌드에서 화면 버튼으로도 돌아왔다.
- 루트에서의 같은 동작과 상세에서 x=130 또는 x=18에서 출발한 긴 끌기, x=2부터 68까지의 짧은 끌기는 화면을 유지했다. Vite의 [미지정](unmarked/result.json), [비활성](disabled/result.json), [중복 지정](duplicate/result.json)도 상세 43을 유지했다.
- [세로 이동](scroll/result.json)에서는 x=2에서 위로 밀어 상세 끝을 보인 뒤 다시 맨 위로 돌아와 가로로 밀었다. 목록으로 한 번 돌아왔고 화면의 버튼으로도 복귀했다.
- 첫 시도는 UIScreenEdgePanGestureRecognizer를 붙였지만 [상세 화면](first-unchanged.json)이 유지됐다. 임시 [인식 기록](first-recognizer.txt)의 첫 열 1은 컨트롤 갱신, 2는 터치 수신이다. 두 번째 열이 1인 수신에서 x=2가 들어왔지만 시작 판정 3과 동작 4는 없었다. 별도 기록 코드는 제품에서 뺐다. 일반 UIKit 팬 인식기로 시작 위치와 방향을 구분한 후 다시 비교했다.

실기기와 오른쪽에서 왼쪽으로 쓰는 화면, 시스템의 전환 애니메이션 및 VoiceOver 동작은 확인하지 않았다. 기존 앱의 입력 시퀀스로 확인한 범위이며 UIKit이 첫 시도의 동작을 시작하지 않은 내부 이유까지 특정하지 않았다.

## 재검사

저장소 루트에서 실행한다. OUT은 새 결과 폴더, ID는 별도 Simulator의 식별자이고 SOCKET은 해당 기기에 연결한 idb 소켓이다. IDB와 SPINON_SIM_DEVICE_SET으로 검사기와 기기 집합을 지정한다.

```sh
d=spec/internal/evidence/u13-ios-back-2026-12-28
python3 -I -S "$d/verify.py"
for tool in vite rspack; do
  node packages/cli/src/main.mjs build --project packages/cli/examples/history --platform ios --bundler "$tool" --out "$OUT/$tool"
  node packages/cli/scripts/check-ios-back.mjs "$OUT/$tool" "$OUT/result-$tool" "$ID" "$SOCKET"
done
python3 -I -S "$d/../u13-android-back-2026-12-28/variants.py" "$OUT/controls"
python3 -I -S "$d/scroll.py" "$OUT/controls/scroll"
for mode in unmarked disabled duplicate scroll; do
  node packages/cli/src/main.mjs build --project "$OUT/controls/$mode" --platform ios --bundler vite --out "$OUT/build-$mode"
  node packages/cli/scripts/check-ios-back.mjs "$OUT/build-$mode" "$OUT/result-$mode" "$ID" "$SOCKET" "$mode"
done
```
