# R12 · J01 실험 재실행

[판정 기준](../../plan/r12-js-compat.md)과 [관측 결과](../../spec/internal/evidence/r12-js-compat-2026-12-27/README.md)를 참고한다. Bun 1.4.2, Node 24.20.0, Apple Silicon macOS에서 이 디렉터리를 기준으로 실행한다. 루트 문서 사이트의 의존성은 사용하지 않는다.

```sh
bun install --frozen-lockfile --ignore-scripts
node --test
node compare.mjs ../../spec/internal/evidence/r12-js-compat-2026-12-27
```

새로 측정할 때는 [고정 V8](../../tools/v8/v8-revision.txt)과 두 플랫폼의 정적 라이브러리, 고정 Android NDK, Xcode, agent-browser와 Chrome이 필요하다. `SPINON_V8_DIR`는 V8 저장소 루트다. 저장소 기본 경로는 `build/v8-source/v8`이다. `IOS_UDID`는 부팅한 iPhone 17 Pro 시뮬레이터, `ANDROID_SERIAL`은 전용 ARM64 에뮬레이터의 식별자로 설정한다.

```sh
set -eu
out="$(mktemp -d)"
bash build-engine.sh "$out"
node probe.mjs node > "$out/node.json"
node probe.mjs web > "$out/web.json"
node probe.mjs ios "$out" "$IOS_UDID" > "$out/ios.json"
node probe.mjs android "$out" "$ANDROID_SERIAL" > "$out/android.json"
node compare.mjs "$out"
```

각 모바일 사례는 새 프로세스에서 같은 Isolate에 두 번 진입한다. 첫 평가에서 초기화하고 두 번째 평가가 JS 값을 직렬화해 `spinon.setText` 콜백으로 보낸다. 실험 CLI는 실제 문서 조작 콜백을 연결하지 않는다. 임시 JS와 AVD에 복사한 파일은 실행 뒤 제거한다. 로컬 출력의 GN 설정과 결과 JSON은 검토를 위해 보존한다. `compare.mjs`는 현재 입력으로 번들을 다시 만들고 원본 네 개의 모듈과 해시, 예상한 성공·실패, 두 모바일의 값을 대조한다.

## J02 세션 비교

위의 V8, Bun, 기기 환경에 Rust 두 대상과 Android NDK 도구 설정을 추가한다. [릴리스 빌드 설정](../../tools/build-android.sh)에 맞춰 Android 도구 체인을 지정한다. 두 번째 인수로 Cargo 출력 루트를 주면 실제 Rust 세션을 연결한다.

```sh
set -eu
out="$(mktemp -d)"
export CARGO_TARGET_DIR="$out/target" CARGO_PROFILE_RELEASE_PANIC=abort
cargo build --manifest-path ../../Cargo.toml --locked -p spinon-ffi --release \
  --target aarch64-apple-ios-sim --target aarch64-linux-android
bash build-engine.sh "$out" "$CARGO_TARGET_DIR"
node run-session.mjs web
node run-session.mjs ios "$out" "$IOS_UDID"
node run-session.mjs android "$out" "$ANDROID_SERIAL"
```

Chrome과 내장 V8은 같은 timers.js와 [diagnostics.js](diagnostics.js)를 받는다. 세 환경에서 세 번씩 실행해 [거절 수와 콘솔 진단](../../spec/internal/evidence/j02-diagnostics-2026-12-27/README.md)을 비교한다. 모바일에서는 모의 큐 없이 실제 세션으로 mobile.jsx 번들도 실행한다. [첫 측정](../../spec/internal/evidence/j02-runtime-timers-2026-12-27/README.md)의 실패 원본과 수정 후 세 차례 결과를 비교한다.

위 실행 프로그램은 세션을 교체한 뒤 [S05.2 렌더러](button-host.mjs)도 검사한다. `renderer.jsx`는 실제 문서, `mobile.jsx`는 기존 메모리 대조군이다. [결과 해석과 범위](../../spec/internal/evidence/s05-react-button-2026-12-27/README.md)를 참고한다.

## 확인된 버튼의 비동기 접수

위와 같은 Rust 대상, V8과 Android NDK를 준비한다. 다음 예제는 전용 Cargo feature로만 빌드한다. [검증 범위와 결과](../../spec/internal/evidence/s05-button-queue-2026-12-27/README.md)에 따라 화면 표시 확인과 좌표를 프로그램 안에서 공급한다.

```sh
set -eu
out="$(mktemp -d)"
bash build-queue.sh "$out"
node run-queue.mjs ios "$out" "$IOS_UDID"
node run-queue.mjs android "$out" "$ANDROID_SERIAL"
```

## 모바일 앱의 타이머 보류와 재개

위의 두 대상용 기본 spinon-ffi 정적 라이브러리와 같은 V8, JDK 17, Android SDK 36과 build-tools 36.0.0, Xcode가 필요하다. 새 출력 하위 디렉터리를 사용한다. 전용 시뮬레이터에서 실행한다. 장치에 같은 시험 패키지가 있으면 중단한다.

```sh
set -eu
appdir="$(mktemp -d)/lifecycle"
bash lifecycle/build.sh "$appdir" "$CARGO_TARGET_DIR"
python3 -I -S lifecycle/run.py ios "$IOS_UDID" "$appdir"
python3 -I -S lifecycle/run.py android "$ANDROID_SERIAL" "$appdir"
```

실행기는 dev.spinon.j02 시험 앱을 설치해 세 번 전환하고 제거한다. iOS는 설정 앱, Android는 홈 화면으로 이동한다. [동작 근거와 보류를 제거한 대조군](../../spec/internal/evidence/j02-timer-lifecycle-2026-12-27/README.md)을 참고한다.

위 시험 앱은 [스케줄러 입력](scheduler-live.js)을 포함한다. 같은 디렉터리에서 run-session.mjs와 앱용 번들을 빌드해야 Vite의 소스 경로 주석까지 일치한다. build.sh가 이 위치를 지정한다. 콘솔 첫 줄의 scheduler.sha256을 web·ios·android 세션의 첫 줄과 비교한다. [시계와 작업 순서 검증](../../spec/internal/evidence/j03-scheduler-clock-2026-12-27/README.md)에 정상 앱과 비교에서 제외한 빌드를 구분해 두었다.

## 프레임 요청

`node run-frames-web.mjs`로 브라우저의 취소·예외·중첩 실행을 세 번 확인한다. 위 세션 빌드와 run-session.mjs의 ios, android 실행은 같은 frames.js를 읽는다. 앱 전환 검사는 복귀마다 플랫폼의 연속된 두 신호를 받아 첫 요청과 중첩 요청이 다른 신호에서 실행되는지 검사한다. 독립된 시뮬레이터 장치 집합은 SPINON_SIM_DEVICE_SET으로 경로를 지정할 수 있다. [프레임 실행 결과](../../spec/internal/evidence/j04-frames-2026-12-27/README.md)를 참고한다.

[신호 교체 검사](weighted/frame-order.inc)는 `bash weighted/build.sh <새 출력 경로>`로 만든 각 장치용 실행 파일에 `strict --frame-order`, `weighted --frame-order`를 전달한다. 명령 두 건 사이에서 대기를 시작한 프레임을 두 번째 명령 뒤에 갱신한다. JS 작업자의 차단을 취소한 뒤 콜백 순서, 시각과 프레임 선택 횟수를 확인한다. [비교 기준](../../plan/e05-frame-coalescing.md)에는 입력과 판정 범위를 기록했다.

## J05 웹 기본형

`node web-reference.mjs encoding`으로 Chrome의 encoding.js 관측 배열을 추출한다. 변경 전 같은 입력으로 기준을 확인한다. 위 세션 빌드와 run-session.mjs의 ios, android 실행은 내부 근거에 저장한 chrome.json과 각 행을 대조한다. 다르면 인덱스와 양쪽 값을 보고한다.

주소는 `node web-reference.mjs url` 및 `node -e "require('./url.js'); console.log(globalThis.urlCheck)"`로 Chrome과 Node의 독립 결과를 수집한다. 두 기준이 다른 행은 [비교 계획](../../plan/j05-url.md)의 판정을 고정한다.

`node web-reference.mjs abort`는 timeout의 파생 이벤트가 끝난 뒤 Chrome 결과를 출력한다. 모바일 검사에서는 같은 관측값 외에 타이머 보류·재개와 세션 재생성도 검사한다.

## J06 요청과 응답

`node web-reference.mjs fetch`로 네트워크 전송 없이 헤더·복제·본문 소비를 수집한다. 두 모바일 세션은 같은 Promise 관측을 대조하고 전송 호스트가 없는 상태에서 fetch가 노출되지 않는지 검사한다.

## J08 플랫폼 난수

`node web-reference.mjs crypto`는 임시 루프백 페이지에서 보안 컨텍스트를 확인하고 Chrome 결과를 추출한다. 원본 난수와 UUID를 출력하지 않는다. 모바일에서는 동일한 검사를 실행한다.

## J07 바이너리와 폼

`node web-reference.mjs binary`로 메모리의 Blob·File·FormData, 본문 직렬화와 재해석을 수집한다. 모바일 세션에서 같은 비동기 결과와 잘못된 본문의 소비 여부를 비교한다.

## J07 기본 읽기 스트림 및 앱 복귀

`node web-reference.mjs streams`로 기본 독자와 메모리 본문을 대조한다. 앱 검사에서는 복귀할 때마다 scheduler-ok와 body-ok를 확인한 다음 고유한 플랫폼 시각 두 건을 검사한다. 동일한 OS 시각은 다시 기다리며, 재현 입력은 frame-checks.inc가 별도로 공급한다.

## J13 로컬 모듈

[재현 절차](../../spec/internal/evidence/j13-v8-modules-2026-12-28/README.md)에 따라 verify-module-web.mjs로 Chrome의 실제 클릭 결과를 얻고 verify-modules.mjs로 iOS 시뮬레이터와 Android 에뮬레이터에서 V8 세션을 실행한다. 두 결과의 sha256 행을 비교해 같은 빌드 파일인지 확인한다.

## 오프라인 복구

[재현 절차](../../spec/internal/evidence/d04-offline-recovery-2026-12-28/README.md)에 따라 verify-ota.mjs를 실행한다. 시험용 키는 프로세스에서 생성하며 CLI가 만든 React 그래프를 Android 에뮬레이터와 iOS 시뮬레이터에서 복구한다. 로컬 서버가 보고를 확인할 때까지 재전송하는 절차를 포함한다.

## 브라우저 종료 검사

2027-01-01 · 0.1.0-draft · [관찰값과 한계](../../spec/internal/evidence/d06-js-compat-close-2027-01-01/README.md)

이 디렉터리의 웹 원본·예제 검사는 매번 새 세션을 만들고 전용 Chrome을 닫은 뒤 목록을 다시 확인한다. 명령이나 종료가 실패하면 검사가 실패한다. SIGINT, SIGTERM, SIGHUP을 받으면 실행 중인 명령이 끝난 뒤 정리하고 신호를 다시 보낸다. 시간 측정과 CLI 그래프의 모바일 비교는 웹 종료를 확인한 다음에 시작한다.

다음 명령은 이 디렉터리에서 실행한다. 첫 두 검사는 Chrome을 열지 않는다. 전체 중단 검사에는 위 설치와 `../css-bundler`에서 같은 잠금 파일 설치 명령이 필요하다.

```sh
node --test browser-close.test.mjs
node browser-close.test.mjs --bundled
node verify-timing.mjs --web-only
node verify-cli-graph.mjs --web-only
```

마지막 두 명령은 각각 Chrome의 시간 측정과 두 번들러의 웹 동작만 확인한다. 모바일을 포함할 때는 [시간 측정](../../spec/internal/evidence/j08-user-timing-2026-12-28/README.md)과 [CLI 그래프](../../spec/internal/evidence/x01-cli-graph-2026-12-28/README.md)의 기존 기기 인수를 사용한다.
