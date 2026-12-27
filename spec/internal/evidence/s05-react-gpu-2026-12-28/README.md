# 같은 React 화면의 웹과 모바일 실행

2026-12-28 한국 시각. [사전 판정](../../../../plan/s05-react-gpu.md) · [계약](../../0108-react-gpu.md) · [빌드 방법](../../../api/cli.md#react-문서-빌드)

Node 24.20.0과 React 19.2.8에서 [예제](../../../../packages/cli/examples/document/App.jsx)의 production 단일 번들을 사용했다. 모바일용 Rust 1.100.0 release 빌드에 V8 `7b50b62cb18f28617959e8452e2cd18195b38bcf`를 연결했다. Android는 API 37 arm64 AVD 1080×2400, 밀도 2.625, OpenGL ES다. iOS는 iPhone 17 Pro iOS 26.2 arm64 Simulator 1206×2622, 배율 3, Metal이다. Chrome은 agent-browser 0.31.1로 400×740 뷰포트를 설정했다.

## 실행 순서

1. 저장소에서 [앱과 App.css](../../../../packages/cli/examples/document)를 빌드했다. 겹침 실험은 프로젝트를 새 디렉터리로 복사하고 [추가 스타일](../../../../packages/cli/test/fixtures/document-overlap.css)을 App.css 끝에 붙였다. 각 조합에서 새 출력 경로와 다른 앱 식별자를 사용했다. 표의 이름은 파일 접두어다.
2. 웹은 index.html을 열고 스냅샷에서 찾은 Start와 Reset을 클릭했다. 모바일은 adb install과 simctl install로 설치하고 각 패키지를 시작했다. adb shell input tap과 idb ui tap으로 실제 앱 창에 입력했다. OS 캡처는 adb exec-out screencap과 simctl io screenshot으로 얻었다.
3. 일반 배치는 Android (400,552), iOS (152,225)의 Start 글자를 누른 뒤 같은 곳과 바깥 (975,563), (357,235)를 차례로 눌렀다. 마지막으로 Android (405,735), iOS (152,294)의 Reset을 눌렀다. iOS 좌표 단위는 포인트다. 두 플랫폼에서 문서 revision은 2 → 3 → 3 → 3 → 4였다.
4. 겹침 배치는 웹 (110,178), Android (289,597), iOS (110,240)를 두 번 눌렀다. CSS의 z-index가 바뀔 때 같은 자리에 있는 두 버튼 중 위에 그려진 버튼이 입력을 받았다. [Chrome의 elementFromPoint](overlap-web.log) 및 모바일 문서 revision 2 → 3 → 4가 일치했다.

| 화면과 빌드 | 처음 | Start 후 | Reset 후 | 실행 기록 |
|---|---|---|---|---|
| [Chrome Vite](web.json) | [Ready](web-ready.png) | [Active](web-active.png) | [Ready](web-reset.png) | [브라우저](browser.log) |
| [Android Vite](android4.json) | [Ready](android4-ready.png) | [Active](android4-active.png) | [Ready](android4-reset.png) | [로그](android4.log) · [비활성](android4-disabled.png) · [바깥](android4-outside.png) |
| [iOS Rspack](ios2.json) | [Ready](ios2-ready.png) | [Active](ios2-active.png) | [Ready](ios2-reset.png) | [로그](ios2.log) · [비활성](ios2-disabled.png) · [바깥](ios2-outside.png) |
| [겹침 Chrome Vite](web3.json) | [Start](web3-ready.png) | [Reset](web3-active.png) | [Start](web3-reset.png) | [브라우저](overlap-web.log) |
| [겹침 Android Rspack](android5.json) | [Start](android5-ready.png) | [Reset](android5-active.png) | [Start](android5-reset.png) | [로그](android5.log) |
| [겹침 iOS Vite](ios3.json) | [Start](ios3-ready.png) | [Reset](ios3-active.png) | [Start](ios3-reset.png) | [로그](ios3.log) |

Android 겹침 앱에서 다시 Start를 누르고 홈으로 갔다가 같은 Activity에 돌아왔다. [같은 프로세스의 표면 재생성](android-resumed.log) 뒤에도 [Active](android-resumed.png)와 revision 5가 유지됐고 같은 좌표를 누르자 [Ready](android-resumed-reset.png)와 revision 6이 됐다. 프로세스 종료나 iOS의 복귀를 검증한 범위는 아니다.

## 프로젝트 생성과 분석

`create --renderer document`로 저장소 밖에 새 프로젝트를 만들고 renderer 옵션을 다시 주지 않은 채 웹과 Android는 Vite, iOS는 Rspack으로 빌드했다. [생성 직후의 원본 해시](generated.log)는 위 일반 배치 세 빌드의 JS, 소스맵, index.html 또는 shell.html과 9개 모두 같다. 빌드마다 식별자와 서명이 달라질 수 있는 APK와 앱 전체의 해시를 비교하지 않았다. CLI 회귀 검사에서 모바일 셸의 크기 집계, MCP 프로젝트 호스트, dev·graph 오용 거절도 확인했다.

## 검사와 발견 사항

이 폴더에서 macOS의 ImageIO로 원본 PNG를 검사할 수 있다. [검사 코드](check.cc)는 화면의 색을 sRGB에서 채널당 오차 3 이내로 확인한다. 상태 텍스트 영역이 실제로 바뀌었는지, 초기와 복구 후 본문이 같은지, 비활성·바깥 입력 전후 모바일 본문이 같은지 검사한다. 문구와 레이아웃은 캡처에서 별도로 확인했다. [측정값](pixels.log)에서 겹친 자리는 세 환경 모두 #254cdc → #12423f → #254cdc였다.

```sh
out=$(mktemp -d)
xcrun --sdk macosx clang++ -std=c++20 -O2 check.cc -framework ImageIO -framework CoreFoundation -framework CoreGraphics -o "$out/check"
"$out/check"
```

- Android 첫 실행에서 너비를 배율로 두 번 나눠 156.73 CSS 픽셀이 되고 불필요한 가로 스크롤이 생겼다. 표면의 물리 픽셀을 보내도록 고친 후 너비 411.43과 가로 한계 0을 확인했다. [첫 화면](viewport-before.png)과 [수정 전 logcat 발췌](viewport-before.log)와 [수정 뒤 로그](android4.log)를 비교한다.
- 저장소 밖 Vite 앱에서 react-reconciler/constants.js를 찾지 못했다. CLI에 설치한 버전을 해석하도록 변경하고 [두 번들러 회귀 검사](../../../../packages/cli/test/document.test.mjs)와 iOS 실행을 다시 했다.
- [Rust와 JS 검사](checks.log)와 [정적 라이브러리](symbols.log)를 별도로 확인했다. 각 대상의 `libspinon_ffi.a`에서 llvm-nm --defined-only로 new_app, tap, eval_fixture, s05_counter_new를 찾고 strings -a로 S05_COUNTER_DOM 포함 줄 수를 셌다. 문서용은 0이고 [기존 Android](counter-android.json)와 [기존 iOS](counter-ios.json) 카운터 빌드는 각각 1이다. 기존 앱은 이번에 빌드만 했다.
- 문서 모드에서는 네 요소와 버튼 클릭, 스타일 변경을 확인했다. 동적 import, 일반 DOM 호환성, 폰트별 픽셀 일치, 실기기, 접근성, 처리 시간과 출시 성능을 판정하지 않는다.
