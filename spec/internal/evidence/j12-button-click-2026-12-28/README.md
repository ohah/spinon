# 버튼 입력의 전파 순서

2026-12-28 · 0.1.0-draft · [계약](../../0144-button-click.md) · [앱](../../../../packages/cli/scripts/click/App.jsx) · [수집과 재검사](../../../../packages/cli/scripts/check-click.mjs)

Node 24.20.0과 React 19.2.8에서 Vite 8.3.1과 Rspack 2.2.7로 프로덕션 앱을 생성했다. 수정 전에는 [Chrome 159](before/web-2.json)의 CTBRD에 대응하는 [Android 첫 탭](before/android-2.json)에 R만 남았다. Rust에서 화면 입력과 일반 숫자 전송에 같은 함수를 사용해 DOM 리스너가 호출되지 않았다.

| 단계 | 기대한 화면 | 확인한 내용 |
| --- | --- | --- |
| JS에서 전송 | 합성 0 | 문서 캡처에서 신뢰되지 않은 전송을 중단 |
| 비활성 버튼 탭 | 합성 0 | 변화 없음 |
| 실행 | 기록 1 CTBRD 1 | 문서 캡처, 대상 캡처와 버블, React, 문서 버블 |
| 문서에서 중단 | 기록 2 C 1 | 대상에 도달하지 않음 |
| 대상에서 취소 | 기록 3 CTBRP 2 | React 호출 후 문서에서 취소 확인 |
| AbortSignal로 해제 | 기록 4 R 3 | React만 호출 |

[웹](vite/web-4.json), [Android 17 API 37 ARM64 AVD](vite/android-4.json), [iPhone 17 Pro iOS 26.2 Simulator](vite/ios-4.json)와 Rspack의 [웹](rspack/web-4.json), [Android](rspack/android-4.json), [iOS](rspack/ios-4.json)에서 여섯 단계씩 일치했다. 접근성 트리에서 버튼 둘의 크기와 활성 여부를 확인하고 중앙을 눌렀다. 모바일 앱의 실제 화면 좌표를 사용했다. 픽셀 동일성은 판정하지 않았다.

[별도 UIKit 앱](../../../../packages/cli/scripts/activation/Button.jsx)은 [Vite에서 이전 버튼부터](vite/activation.json), [Rspack에서 이전 링크부터](rspack/activation.json) 실행했다. 교체 전에 예약한 동작, 기존 객체 둘, 비활성 및 다시 사용한 객체가 거부됐다. 버튼·링크 콜백과 버튼 전파 누계가 1·1·1이다. VoiceOver는 사용하지 않았다.

```sh
for bundler in vite rspack
do
  node packages/cli/scripts/check-click.mjs "$OUT/$bundler" "$AVD" "$UDID" "$IDB_SOCKET" "$bundler"
done
node packages/cli/scripts/activation/check.mjs "$OUT/ax-vite" "$UDID" vite button --queue --dom
node packages/cli/scripts/activation/check.mjs "$OUT/ax-rspack" "$UDID" rspack link --queue --dom
for bundler in vite rspack
do
  for ext in png json
  do
    cp "$OUT/ax-$bundler/result.$ext" "$OUT/$bundler/activation.$ext"
  done
done
node packages/cli/scripts/check-click.mjs "$OUT" --verify
node packages/cli/scripts/check-click.mjs spec/internal/evidence/j12-button-click-2026-12-28 --verify
```

전용 기기와 SPINON_SIM_DEVICE_SET, agent-browser, idb_companion이 필요하다. UIKit 검사는 별도의 동일 모델 Simulator에서 실행했다. 수집 때 번들·지도·HTML 해시를 실제로 비교했다. 저장본 재검사는 앱 원본 해시, 빌드 목록과 해시 형식, 단계별 접근성 트리, UIKit 결과와 이미지 헤더를 검사한다. Rust에서 이전 화면을 거부하는 테스트를 포함해 관련 45개가 통과했다. Android와 iOS의 V8 세션에서 기존 숫자 전송, 콜백 예외와 그 뒤 재호출을 재검사했다.
