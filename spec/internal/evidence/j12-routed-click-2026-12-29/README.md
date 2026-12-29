# J12 · 내부 링크의 취소와 버튼 전파

2026-12-29 · 0.1.0-draft · [검증 계획](../../../../plan/j12-routed-click.md) · [처리기 계약](../../0144-button-click.md#내부-링크와-처리기-인자) · [개발 앱](../j12-routed-async-2026-12-29/README.md)

## 문제와 결과

07635add7에서 문서 캡처가 첫 링크를 취소하도록 설정했다. [웹](react-vite-web/1.json)은 처리기 호출 한 번과 이동 0회를 기록했다. [Android](before-react-vite-android/1.json)와 [iOS](before-react-vite-ios/1.json)는 문서 리스너를 거치지 않고 /news로 이동했다. 뒤로 가는 버튼은 전파를 시작했지만 처리기에 Event가 없었다. [변경 전 iOS](before-react-vite-ios/3.json)에서는 문서 버블이 실행됐다.

[동일한 앱 코드](../../../../packages/cli/scripts/routed-click/trace.js)는 createMemoryRouter의 현재 주소와 변경 통지, canBack, 처리기 호출 누계를 직접 출력한다. 매 단계의 C는 문서 캡처, A와 P는 각각 취소 전과 후의 앱 호출이다. S는 대상 캡처의 즉시 중단, X와 D는 취소 여부에 따른 문서 버블, F는 경로와 단계가 해제된 뒤의 신뢰된 이벤트다. 처리기가 이벤트를 받지 못하거나 대상이 다르면 M이다.

| 단계 | 동작 | 전파 | 호출 누계 | 경로 | 이동 누계 | 뒤로 가기 |
| --- | --- | --- | ---: | --- | ---: | --- |
| 0 | 설치 | 없음 | 0 | / | 0 | 불가 |
| 1 | 캡처에서 취소 | CPXF | 1 | / | 0 | 불가 |
| 2 | passive에서 취소 시도 | CAXF | 2 | /news | 1 | 가능 |
| 3 | 버튼에서 전파를 멈추고 복귀 | CAF | 3 | / | 2 | 불가 |
| 4 | 링크의 대상 캡처에서 즉시 중단 | CSF | 3 | / | 2 | 불가 |
| 5 | 링크에서 이동 | CAXF | 4 | /news | 3 | 가능 |
| 6 | 버튼에서 취소 후 문서 버블 | CAXF | 5 | /news | 3 | 가능 |
| 7 | 리스너 해제 후 같은 경로에 다시 이동 | AF | 6 | /news | 4 | 가능 |

[React](react-vite-android/1.json), [Vue](vue-rspack-ios/4.json), [Svelte](svelte-vite-android/7.json)에서 Vite와 Rspack을 각각 사용했다. Chrome 159의 마우스 입력과 Android 17 API 37 ARM64 AVD, iOS 26.2 Simulator의 화면 탭이 같은 결과를 냈다. 수정 전 모바일 16단계, 웹 48단계와 수정 후 모바일 96단계다. 비교는 화면의 문자열과 접근성 구조, 실제 앱의 방문 기록에 한정했다. 프레임워크별 중첩 리스너 순서 전체와 픽셀 동일성은 판정하지 않았다.

## Svelte의 첫 문서

이벤트를 연결한 첫 [Android 실행](mount-before/0.png)에서는 [화면 표면만 있고 컨트롤이 없었다](mount-before/0.json). 수집기는 준비 상태를 찾지 못해 중단했다. 그 실행의 app.js를 [문서 호출 순서를 기록하는 Node 시험](../../../../packages/cli/scripts/routed-click/mount-order.mjs)에 넣었다. [onMount의 두 조회](mount-before/order.json)가 모두 null이었고 첫 변경 명령을 보내지 못했다. 예외 문구는 Node에서 확인한 것이다.

Svelte 5.63.0의 동기 mount가 반환한 직후, flushSync가 효과를 실행하기 전에 첫 묶음을 보냈다. [수정 후](svelte-vite-android/order.json) 명령 26건, 두 조회 성공, 상태 문구 갱신 1건의 순서다. [실제 첫 화면](svelte-vite-android/0.png)을 포함해 네 모바일 앱에서 전체 단계를 다시 검사했다. [별도 테스트](../../../../packages/svelte/test/document.test.mjs)로 거절한 첫 발행과 해제·재마운트를 확인했다.

## 기존 입력 회귀

[버튼 앱](../../../../packages/cli/scripts/click/App.jsx) 여섯 개에서 합성 전송, 비활성 버튼, 정상 입력, 캡처 중단, 취소, 구독 해제를 36단계로 재검사했다. UIKit의 accessibilityActivate는 [이전 버튼부터 호출](buttons/vite/activation.json)하거나 [이전 링크부터 호출](buttons/rspack/activation.json)했다. 이전 동작과 오래된 객체, 비활성·재사용한 버튼은 거절했다. 새 버튼과 링크의 처리기에서 각각 문서 캡처와 같은 이벤트를 받았다. 실제 기기와 VoiceOver·TalkBack은 사용하지 않았다.

## 재현

```sh
d=spec/internal/evidence/j12-routed-click-2026-12-29
node packages/cli/scripts/routed-click/verify.mjs "$d"
node packages/cli/scripts/check-click.mjs "$d/buttons" --verify
node --test --test-name-pattern '링크 이동과 취소' tools/conformance/check.test.mjs
```

[수집기](../../../../packages/cli/scripts/routed-click/collect.mjs)는 비어 있는 상위 폴더 아래 새 빌드와 기록 경로를 받는다. FRAMEWORK는 react, vue, svelte 중 하나이고 BUNDLER는 vite 또는 rspack이다. PLATFORM은 web, android 또는 ios다. 전용 가상 기기의 식별자와 iOS용 idb 소켓을 지정한다. 웹에서는 뒤의 두 인수를 생략할 수 있다.

```sh
node packages/cli/scripts/routed-click/collect.mjs "$BUILD" "$RECORD" "$FRAMEWORK" "$BUNDLER" "$PLATFORM" "$DEVICE" "$SOCKET"
node packages/cli/scripts/routed-click/mount-order.mjs "$BUILD/out/app.js"
```

마지막 명령은 여기서 직접 빌드한 Android용 Svelte Vite 앱에서만 실행한다. [기존 수집법](../j12-button-click-2026-12-28/README.md)으로 버튼과 UIKit을 다시 검사했다. 재현 검사는 이전 기록과 새 실행을 분리하며 13가지 잘못된 결과를 주입했다가 원본 복구 후 다시 실행한다.
