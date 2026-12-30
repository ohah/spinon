# C02 · 모바일 지연 스타일과 서명 앱

2026-12-30 · [구현 전 비교와 판정 기준](../../../../plan/c02-mobile-lazy-css.md) · [내부 계약](../../0134-style-import.md#모바일-지연-모듈의-전용-스타일)

## 진입 시점과 지연 시점

macOS arm64와 Node 24.20.0에서 [변경 전후의 컴파일 출력](comparison.json)을 기록했다. 일반 Vite는 진입과 지연 JS의 CSS를 분리했다. Spinon 324f46866의 웹은 두 번들러에서 성공했다. Android와 iOS는 모두 panel.js 1행 8열에서 BUILD로 중단했다. 변경 후 여섯 조합에서 모두 panel.css의 소유 청크를 찾았다. 모바일의 files는 그래프 생성 전 JS와 맵이다. 각 실행 폴더의 manifest.json에는 최종 CSS 자원과 연결도 있다.

[실행용 React 앱](../../../../packages/cli/scripts/check-mobile-styles.mjs)은 진입 CSS와 별개로 동적 모듈에서 first.css와 panel.css를 가져온다. panel.css가 child.css를 참조한다. [첫 Android 시도](before/observed.json)는 [버튼 크기](before/tap.png)가 맞았지만 첫 정적 자식이 계산 색상을 읽을 때 InvalidStateError가 발생했다. 화면 제출 전의 읽기였다. 새 장면을 기다린 뒤 같은 입력으로 다시 확인했다.

| 환경 | Vite | Rspack | 처음 → 클릭 후 관찰한 버튼 크기 |
| --- | --- | --- | --- |
| Android 17 API 37 에뮬레이터, 배율 2.625 | [결과](android-vite/observed.json) | [결과](android-rspack/observed.json) | 305 × 105 → 221 × 126 기기 픽셀 |
| iOS 26.2 시뮬레이터, 배율 3 | [결과](ios-vite/observed.json) | [결과](ios-rspack/observed.json) | 116 × 40 → 84 × 48 포인트 |

네 조합 모두 클릭 전 Start를 표시했다. 첫 클릭은 같은 모듈을 동시에 두 번 요청한다. 정적 자식에서 읽은 색상은 [웹 기준](../c02-web-lazy-css-2026-12-30/README.md)과 같은 rgb(0, 128, 0)이었고 두 요청은 같은 모듈을 돌려줬다. 재클릭 뒤에도 실행 횟수는 1이었다. 화면 기록과 운영체제의 접근성 결과, 모듈이 직접 읽어서 표시한 값을 비교했다.

## 서명 앱의 교체와 복구

[Vite로 생성한 로컬 서명 앱](../../../../packages/cli/scripts/check-ota-app.mjs)의 버전마다 새 문서가 열릴 때 버튼의 가로 시작 위치는 16 CSS px다. 열기를 누르면 내장 A는 28, 정상 B는 44, 다음 F는 36으로 바뀐다. F는 B의 JS와 문자열을 재사용한다. B와 F의 theme.css가 가져오는 spacing.css의 본문만 다르다.

| 기록 | A에서 B로 보낸 바이트 | B에서 F로 보낸 바이트 | F에서 받은 객체와 재사용한 객체 |
| --- | ---: | ---: | --- |
| [Android 21단계](ota/android/result.json) | 103,903 | 2,449 | 24바이트 CSS 1개, 기존 4개 재사용 |
| [iOS 21단계](ota/ios/result.json) | 103,895 | 2,441 | 24바이트 CSS 1개, 기존 4개 재사용 |

전송 바이트는 매니페스트와 서명 등을 포함한 로컬 SPU 파일 길이다. HTTP나 이동통신망의 전송량은 측정하지 않았다. 변조와 재전송에서는 B를 유지했다. C의 JS 예외, D의 실행 시간 초과와 E의 승인 전 종료에서 B로 돌아왔다. F가 승인된 뒤 복구 상태 파일을 손상시키면 A가 다시 시작됐다. 각 앱을 종료한 뒤에만 파일을 바꿨다. 실기기, 운영 키·서버와 스토어 배포는 검증하지 않았다.

## 재검사

아래 실행은 전용 Android 에뮬레이터, 격리한 iOS 기기 집합과 해당 IDB 소켓을 사용한다. OUT 아래의 대상 폴더는 실행기가 만든다. 앱과 스냅샷 ID, 서명은 매번 새로 생성한다. 저장한 기록의 재검사는 PNG와 매니페스트의 해시 및 관찰값을 대조한다. 모바일 앱을 다시 실행하거나 서명을 재검증하는 단계는 별도다.

```sh
for bundler in vite rspack; do
  node packages/cli/scripts/check-mobile-styles.mjs "$OUT/android-$bundler" android "$bundler" "$ANDROID_ID"
  node packages/cli/scripts/check-mobile-styles.mjs "$OUT/ios-$bundler" ios "$bundler" "$IOS_ID" "$IDB_SOCKET"
done
node packages/cli/scripts/check-ota-app.mjs "$OUT/ota" "$ANDROID_ID" "$IOS_ID" "$IDB_SOCKET" vite deferred
node packages/cli/scripts/verify-mobile-styles.mjs spec/internal/evidence/c02-mobile-lazy-css-2026-12-30
```
