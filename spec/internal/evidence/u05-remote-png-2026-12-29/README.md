# U05 · 공개 PNG 내려받기와 표시

2026-12-28~29 KST · 0.1.0-draft · [계획](../../../../plan/u05-remote-png.md) · [API](../../../api/network.md#원격-png를-읽어-표시하기) · [호스트](../../0123-network-host.md#이미지-검사) · [전체 결과](results.json)

Node 24.20.0, Bun 1.4.2, React 19.2.8, Vite 8.3.1과 Rspack 2.2.7 프로덕션 문서 앱을 사용했다. [테스트 서버](../../../../packages/cli/scripts/png/run.mjs)는 실행별로 127.0.0.1의 빈 포트에 바인딩했다. Android는 해당 에뮬레이터에만 포트를 연결하고 종료 후 해제했다. [입력 생성기](../../../../packages/cli/scripts/png/input.mjs)는 제품 코드와 별도로 zlib과 CRC32로 기준 RGB 및 RGBA PNG를 만든다. 각 build.json은 앱 입력과 결과 파일 해시를 기록한다.

| 단계 | 관찰한 요청과 화면 |
| --- | --- |
| 준비 | 요청 0건. 이미지 없음 |
| 처음 | 같은 주소의 세 호출 중 하나를 취소하고 두 호출은 한 응답을 공유했다. [48×32 남색](vite/web/stage-1.png) |
| 재사용 | 추가 요청 0건. [같은 주소와 크기](vite/android/stage-2.json) |
| 교체 | 먼저 요청한 /slow.png가 /b.png보다 늦게 완료됐다. [마지막으로 선택한 72×48 녹색 유지](rspack/ios/stage-3.json) |
| 오류 복구 | 잘못된 압축·필터·부족한 행·과도한 행·404·리다이렉트·과대 본문 7개를 거절했다. [그림 유지](rspack/android/stage-4.png) |
| 다시 받기 | 캐시를 비우고 첫 주소에 두 번째 요청을 보냈다. [60×36 주황색](rspack/web/stage-5.png) |

여섯 앱, 36단계의 기록에서 앱별 HTTP GET은 11건이다. 로그인 정보나 쿠키를 전달하지 않았고 리다이렉트 목적지는 요청하지 않았다. Chrome 159의 DOM과 Android 17 ARM64 AVD(배율 2.625), iOS 26.2 Simulator(배율 3)의 접근성 이미지 이름과 네 변의 좌표를 대조했다. 오차는 Android 최대 0.5물리픽셀, 웹과 iOS는 0이다. 표시한 이미지 중앙 30점은 각 채널이 일치했다. 위치와 색은 같은 원본의 고정된 불투명 영역에 한한다.

## 실패 분석과 회귀 검사

1. [초기 Chrome](before/web/stage-4.json)은 잘못 압축된 파일도 Image.decode가 성공하여 앱의 검사에 실패했다. 웹에서 IDAT를 압축 해제하고 필터와 행 길이도 비교했다.
2. 8×8 헤더에 9행을 넣은 [Android](before/android/stage-4.json)와 [iOS](before/ios/stage-4.json)는 렌더러의 기존 PNG 디코드만으로는 거절하지 못했다. 전송 호스트에 한해 [추가 길이 검사](../../../../crates/spinon-runtime/src/session/network.rs)를 적용했다. 두 문제를 모두 포함한 원본으로 여섯 앱을 다시 실행했다.
3. [캐시 단위 검사](../../../../packages/platform/test/png.test.mjs)는 경로와 응답 차단, 늦은 완료, 취소, 동시 요청, 용량과 만료를 확인한다. 브라우저 모형은 실제 디코더 검증에서 제외한다. [컴파일 검사](../../../../packages/cli/test/touch.test.mjs)는 세 프레임워크·두 번들러·세 플랫폼의 소스맵을 확인한다. Rust 네트워크 10개, 이미지 28개, 전송 호스트 FFI 56개와 fmt·워크스페이스 Clippy 기본 및 network-host를 통과했다.
4. [기존 전송 검사](../../../../packages/cli/scripts/check-network.mjs)도 재실행했다. 두 번들러의 웹 98개와 모바일 앱별 121개, 비활성 상태의 보류와 복귀를 확인했다. [Vite](network/vite.txt) · [Rspack](network/rspack.txt). 전송을 켜지 않은 [Android](network/vite-android-default.json)의 INTERNET 권한은 없고 [iOS](network/rspack-ios-default.json)와 Android 모두 fetch가 없었다.

## 재현

[앱](../../../../packages/cli/scripts/png/App.jsx) 수집에 새 출력 경로·번들러·플랫폼·전용 기기 ID·idb 소켓을 순서대로 준다. 웹은 두 마지막 자리에 하이픈을 사용한다. [비교기](../../../../packages/cli/scripts/png/verify.mjs)는 보관된 원본·입력 해시·단계별 요청 수·응답 순서·사각형과 색을 대조한다.

```sh
node packages/cli/scripts/png/run.mjs "$OUT/vite/android" vite android "$AVD" -
node packages/cli/scripts/png/verify.mjs spec/internal/evidence/u05-remote-png-2026-12-29
```

실기기, 공개 인터넷 전송, 최대 크기에서 UI 지연과 장기 메모리, 임의 PNG의 색상 관리와 보조 기술의 낭독은 검증하지 않았다.
