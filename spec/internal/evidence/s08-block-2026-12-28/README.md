# SC-CSS-001 · 블록의 배치와 제출 표면

2026-12-28 · S08, C08 · `0.1.0-draft` · [사전 입력과 발견한 문제](../../../../plan/s08-block.md) · [C08](../../0046-c08-block-paint.md) · [엄격 비교 원본](results.jsonl)

## 두 배율에서의 관찰

Chrome 154.0.8037.98의 [고정 기준](../../../../tests/fixtures/css/references/c08-block-flow-v1.json)과 각 결과를 비교했다. 320×240 CSS px, DPR 1과 2로 표면은 320×240과 640×480 픽셀이다. 동일한 문서 순서의 9개 요소마다 계산값 5개와 직사각형의 4개 필드를 검사했다. 표의 수치는 배율 한 개당 결과로 두 배율에서 같았다.

| 대상 | 계산값 일치 | 배치 최대 오차 | 표본 일치 | 원본 |
|---|---:|---:|---:|---|
| [Chrome 159.0.8154.113](web/browser.json) | 45/45 | 0 CSS px | 6/6 | [1배](web/1.json) · [2배](web/2.json) · [PNG](web/2.png) |
| Android 17 API 37 ARM64 AVD | 38/45 | 0 CSS px | 6/6 | [1배](android/1.txt) · [2배](android/2.txt) · [PixelCopy](android/2.png) |
| iPhone 17 Pro iOS 26.2 Simulator | 38/45 | 0 CSS px | 6/6 | [1배](ios/1.txt) · [2배](ios/2.txt) |

모바일 두 곳 모두 기본 font-family가 serif였다. 고정 브라우저의 "Apple SD Gothic Neo"와 다른 곳은 root, group, first, second, hidden, hidden-child, last다. 지정한 Arial, sans-serif와 이를 상속한 자식은 일치했다. 이 입력에는 글자가 없으므로 글리프 비교는 할 수 없다. 0009의 엄격 비교는 웹 일치, 두 모바일 실패다. C08의 기존 기준에서는 기본 글꼴을 진단용으로 구분한다. 브라우저의 macOS 글꼴 이름을 모바일에 강제하거나 기준 데이터를 갱신하지 않았다.

브라우저는 en-US, UTC, 밝은 화면, 거친 포인터, hover 없음으로 설정했다. 모바일은 기기의 언어·시간대를 바꾸지 않고 C08의 밝은 모바일 미디어 환경을 지정했다. 실제 기기 배율 2.625와 3을 대신하는 검증용 표면을 만들었다. Android는 GL Rgba8Unorm과 sRGB PixelCopy, iOS는 Metal Bgra8Unorm에서 읽은 RGBA다. 색상 관리는 고정한 내부 6개 좌표만 비교한다. iOS에서 읽은 6개 픽셀은 draw 보고에 있다. 실기기, 최종 화면 합성·표시 완료와 일반 앱의 글꼴은 판정하지 않는다.

## 오류 경로

- 최초 Android 검사에서 [그리기 직후 렌더러를 해제](before/android.cc.txt)하고 [UI에서 표면 복사](before/SpinonActivity.java.txt)를 요청해 [코드 3](before/android-1.txt)을 받았다. 표면과 렌더러를 콜백 완료까지 유지하고 별도 스레드로 결과를 받아 [1배](before/android-retry/1.txt)와 [2배](before/android-retry/2.txt)에서 0을 받았다. 이 실행과 [초기 iOS](before/ios/1.txt)는 아직 환경 번호가 0이어서 미래 번호만 거부했다.
- 최종 모바일 앱은 반대 배율에서 JS를 평가해 문서 36, 렌더 9와 환경 0의 배치를 얻은 뒤 실제 배율로 바꿨다. 환경만 1이 됐다. draw 직전의 조회와 제출 후 이전 환경 0의 조회는 -12였고 현재 환경은 0으로 성공했다. 장면은 7개 상자를 담았으며 숨김 둘은 크기와 좌표가 모두 0이다.
- [기록 검사](../../../../tools/css-reference/s08/verify.mjs)는 누락·중복, 숨김 노출, 지정 글꼴 오류, 허용 오차 초과, 빨강·초록 표본 혼입, 배율 혼용을 주입한다. 기록을 바꿔 검사기 반응을 확인하는 과정과 실제 앱의 이전 배치 거부를 구별한다.

## 재현

Node 24.20.0, Rust 1.100.0, Temurin 17, NDK 27.1.12297006, ARM64 Simulator와 AVD, 저장소의 고정 V8을 사용한다. [정적 라이브러리와 실행 파일 해시](artifacts.json)는 두 대상에서 기본, c04-runtime-gpu, s08-block-fixture-test로 release를 각각 빌드하고 LLVM 23의 llvm-nm -gU와 llvm-strings -a로 표시한 심볼과 입력 표식을 대조한 결과다. 검증용 두 함수와 고정 JS, 관찰 JSON 표식은 검증용에서만 발견했다. Xcode nm의 Rust LLVM 비트코드 판독 오류로 모든 조합을 LLVM 23에서 확인했다. 최종 제품 앱 번들 검사는 포함하지 않는다.

저장소 루트에서 실행한다. OUT은 빈 절대 경로, TARGET은 Cargo 출력 경로다. 앱을 빌드할 때마다 별도 임시 ID를 쓴다. 전용 기기에서만 실행하고 iOS는 SPINON_SIM_DEVICE_SET을 지정한다. 모바일 대상은 각각 aarch64-linux-android와 aarch64-apple-ios-sim이다. Rust 빌드는 Android 교차 도구와 SPINON_V8_DIR를 설정한 후 실행한다.

```sh
node tools/css-reference/s08/web.mjs "$OUT/web"
CARGO_PROFILE_RELEASE_PANIC=abort IPHONEOS_DEPLOYMENT_TARGET=18.0 cargo build --locked --release --target-dir "$TARGET" -p spinon-ffi --features s08-block-fixture-test --target "$TRIPLE"
export SPINON_CLI_PLATFORM="$PLATFORM" SPINON_ENABLE_S08_BLOCK_FIXTURE_TEST=1
export SPINON_CLI_ID="dev.spinon.preview.p$(openssl rand -hex 8)"
bash spikes/js-compat/counter-app/build.sh "$OUT/build-$PLATFORM" "$TARGET" s08
bash tools/css-reference/s08/run.sh "$PLATFORM" "$DEVICE" "$OUT/build-$PLATFORM" "$SPINON_CLI_ID" "$OUT/$PLATFORM"
node tools/css-reference/s08/verify.mjs spec/internal/evidence/s08-block-2026-12-28
node tools/css-reference/s08/verify.mjs spec/internal/evidence/s08-block-2026-12-28 --strict
```

마지막 명령은 기본 글꼴 차이로 종료 코드 1이다. 앞 명령은 6개 결과의 세부 차이를 출력하고 새로운 차이가 있으면 실패한다. 다시 캡처한 경우 마지막 두 명령의 기록 경로를 OUT으로 바꾼다.

검증용 Cargo 기능에서 드러난 C11.4 테스트의 빈 배치 두 곳에 상자 가장자리 빈 맵을 채웠다. 기존 그리드의 하이픈 테스트는 명명된 필드로, 가나 테스트는 최소·최대 치수 쌍으로 입력을 정리했다. 테스트의 판정값은 유지했다. 기본과 검증용 전체 대상 Clippy, Rust 서식, FFI 211개, 별도 anonymous_grid 필터에서 FFI 3개와 runtime 29개가 통과했다. FFI에서 제외된 기존 V8 대상 세 개는 이 실행에 포함하지 않았다.
