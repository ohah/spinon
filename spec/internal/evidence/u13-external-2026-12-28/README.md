# U13 · 문서 앱에서 외부 링크 열기

2026-12-28 · 0.1.0-draft · [계획](../../../../plan/u13-external.md) · [계약](../../../api/router.md#외부-링크) · [입력](../../../../packages/cli/scripts/external-input.jsx) · [검사기](../../../../packages/cli/scripts/check-external.mjs)

React 19.2.8의 같은 화면을 Node 24.20.0에서 Vite 8.3.1과 Rspack 2.2.7로 각각 빌드했다. Chrome 159와 Android 37.1 ARM64 AVD, iPhone 17 Pro iOS 26.2 시뮬레이터를 사용했다. 전용 가상 기기의 idb 소켓과 SPINON_SIM_DEVICE_SET, 빌드용 V8을 설정하고 새 결과 경로로 실행한다.

```sh
node packages/cli/scripts/check-external.mjs "$OUT/vite" "$AVD" "$SIMULATOR" "$IDB_SOCKET" vite
node packages/cli/scripts/check-external.mjs "$OUT/rspack" "$AVD" "$SIMULATOR" "$IDB_SOCKET" rspack
```

| 확인한 경로 | Vite | Rspack |
|---|---|---|
| 웹 내부 링크 뒤 일반 링크로 이동하고 목적지의 제목·전체 URL 확인 | [도착](vite/web-result.json) | [도착](rspack/web-result.json) |
| Android에서 쿼리만 바꾼 주소 거부, 등록한 주소의 확인창과 취소 후 복귀 | [거부](vite/android-blocked.png) · [취소](vite/android-cancel.png) · [복귀](vite/android-again.json) | [거부](rspack/android-blocked.png) · [취소](rspack/android-cancel.png) · [복귀](rspack/android-again.json) |
| iOS에서 같은 순서로 확인 | [거부](vite/ios-blocked.png) · [취소](vite/ios-cancel.png) · [복귀](vite/ios-again.json) | [거부](rspack/ios-blocked.png) · [취소](rspack/ios-cancel.png) · [복귀](rspack/ios-again.json) |
| 열기를 누른 뒤 브라우저 전환 및 수신 | [Android](vite/android-result.json) · [iOS](vite/ios-result.json) · [서버](vite/server.json) | [Android](rspack/android-result.json) · [iOS](rspack/ios-result.json) · [서버](rspack/server.json) |
| 원래 앱으로 돌아온 뒤 내부 이동 표시 유지 | [Android](vite/android-return.json) · [iOS](vite/ios-return.json) | [Android](rspack/android-return.json) · [iOS](rspack/ios-return.json) |

양쪽 모두 OS 트리에서 확인한 버튼 중심을 눌렀다. 열기 전까지 서버에 요청이 없었다. 모바일에서 탭을 앱 클릭으로도 전달하면 나오는 ‘중복 처리’ 표시는 없었다. 웹과 Safari는 각 주소의 item=42로 한 번씩 GET을 보냈다. 프래그먼트는 HTTP 요청에 포함되지 않는다. Android는 Chrome 첫 실행 화면이 포커스를 받았다. 약관 동의나 계정 설정을 진행하지 않았으며 Android에서 서버 수신과 페이지 로드는 확인하지 못했다. 로컬 HTTP로만 검사했다. 운영 도메인 연결, 실기기와 보조 기술 음성 출력은 범위 밖이다.

첫 웹 실행에서는 링크가 만들어지기 전에 조회해 준비 대기를 넣었다. Rspack의 한 iOS 시작에서는 [앱 창만 조회](ios-first.json)되고 [화면](ios-first.png)이 비어 있었다. 같은 바이너리의 [추가 3회 관찰](ios-timing.txt)은 차례로 실행 번호, 조회 번호, 시작 후 경과 밀리초, 앱 요소 수다. 2,029·2,838·2,024ms에 각각 6개를 확인했다. 이후 검사기는 첫 화면에서 최대 24회까지 시간과 요소 수를 함께 기록한다. [Vite](vite/ios-start.json)와 [Rspack](rspack/ios-start.json) 재실행에서는 모두 준비 상태를 관찰했다. 첫 실패의 원인과 발생 빈도는 확정하지 않았다.
