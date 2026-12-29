# Spinon

Spinon은 웹과 유사한 개발 경험으로 모바일 앱을 만드는 멀티플랫폼 UI 프레임워크 실험입니다. 공통 UI 코어는 Rust, 모바일 주 화면은 GPU 렌더러로 구현하기로 결정했습니다. 공개 API와 GPU 구현 기술은 아직 확정되지 않았습니다.

공개 동작의 첫 규범 문서: [스피논 명세 0.1 초안](spec/README.md). 현재 명세는 구현 완료 또는 스토어 배포 가능성을 뜻하지 않습니다.

[구현 상태 대장](spec/STATUS.md)에서 상위 항목과 세부 작업의 진행 상황을 확인할 수 있습니다. 완료 항목에는 명세와 동작 근거를 연결합니다. 공개 지원 범위는 [지원 완료 API 명세](spec/api/README.md)에서 확인합니다.

Android AVD와 iOS Simulator의 단일 문서 앱에서 `dev --inspector`를 사용하면 [Chrome DevTools에서 JS를 디버깅](spec/api/cli.md#모바일-v8-inspector)할 수 있습니다. 출력 주소는 앱 실행 권한이 있으므로 개인 개발 환경에만 보관하세요.

저장소의 [로컬 CLI](spec/api/cli.md)로 React 카운터를 만들고 실행할 수 있습니다. 의존성을 설치한 뒤 `bun run spinon create my-counter`와 `bun run spinon dev --project my-counter --platform web`을 차례로 실행하세요. 모바일 개발 경로는 전용 가상 기기를 사용합니다.

[여러 요소가 있는 React 화면](spec/api/cli.md#react-문서-빌드)은 `bun run spinon build --renderer document --project packages/cli/examples/document --platform web --out studio-web`로 빌드합니다. 같은 프로젝트의 Android·iOS 빌드에서는 GPU로 화면을 그리고 터치 입력으로 상태를 바꿉니다.

[출석 기록 예제의 아홉 요소](spec/api/html-observations.md)는 `node packages/cli/scripts/check-html.mjs "$OUT" "$SERIAL" "$UDID" "$SOCKET"`으로 세 플랫폼에서 Vite와 Rspack 빌드를 검사합니다. [전용 가상 기기 설정과 저장된 결과 재검사](spec/internal/evidence/x16-html-matrix-2026-12-28/README.md#재현)를 참고하세요.

[저장소 회귀 검사](tools/ci/README.md)는 `bun run test:ci`로 실행합니다. main과 main 대상 PR에서 문서와 스타일, 입력, 로컬 업데이트 복구, 기존 모바일 기록을 검사합니다. 기기에서 새로 실행하는 명령은 아래와 같습니다.

[초기 적합성 시나리오](spec/0009-conformance-scenarios.md#보관-기록-재검사)는 `bun run test:conformance`로 기존 결과를 재검사합니다. `--strict`를 붙이면 명세 차이와 판정 차단도 종료 코드에 반영합니다. 두 명령 모두 가상 기기를 시작하지 않습니다.

[DOM 입력 32종](spec/0009-conformance-scenarios.md#dom-앱-일괄-검사)은 `bun run test:conformance:dom --run "$out" "$avd" "$sim" "$IDB_SOCKET"`으로 빈 출력 경로에 새로 빌드해 실행합니다. 전용 Android 가상 기기와 iOS Simulator에서 앱을 설치하고 탭합니다. `bun run test:conformance:dom --verify "$out"`은 수집한 결과만 재검사합니다.

웹 문서: [스피논 API 문서](https://ohah.github.io/spinon/). `spec/` Markdown을 Rspress로 정적 생성하며, 명세·구현 상태와 API 목록을 웹에서 검색할 수 있습니다. 작업 중 미리보기는 [Tailscale 문서 페이지](https://macstudio.tailed42f2.ts.net/spinon/docs/)입니다.

문서 생성기의 `@rspress/core`는 `2.0.22`에 고정합니다. 스피논의 첫 공식 릴리스 전에는 RSPress를 업데이트하지 않습니다.

```sh
mise install
mise exec -- bun install --frozen-lockfile
mise exec -- bun run docs:dev
mise exec -- bun run docs:build
mise exec -- node packages/docs/check-site.mjs
mise exec -- bun run test
mise exec -- bun run verify:r06-priority:simulators
```

## 네이티브 빌드 부트스트랩

Android 앱과 iOS 시뮬레이터 앱은 고정된 V8 소스와 Rust FFI를 함께 묶습니다. 기본 시작에서는 기존 JavaScript smoke와 별도로 `examples/bootstrap/index.html`을 HTML document로 파싱하고 `root-app.js`를 같은 V8 document session에서 실행합니다. 제한 viewport/media 환경과 root Canvas background를 연결해 지원하는 HTML Block·inline text subset을 기본 GPU 화면에 렌더링합니다. 이는 전체 HTML/CSS 호환성, 입력·이벤트 연결 또는 full page-scale/zoom 지원이 아닙니다. 실제 기본 route와 light/dark content-edge 근거는 [C04.12 default-app evidence](spec/internal/evidence/c04-12-default-app-launch-2026-10-19/README.md), 제한 HTML·text 범위는 [C04.12 runtime evidence](spec/internal/evidence/c04-12-root-html-default-rendering-2026-10-19/README.md), scene 좌표 변환은 [C04.12 page-scale evidence](spec/internal/evidence/c04-12-page-scale-rendering-2026-10-17/README.md)를 참고하세요. 먼저 `mise install`과 Android SDK·Xcode 설치를 마친 뒤 [V8 소스와 플랫폼별 빌드 준비](native/v8/VERSION.md)를 따릅니다. 자세한 SDK 패키지와 로그 확인법은 [Android](platforms/android/README.md), [iOS](platforms/ios/README.md), [내부 V8 인터페이스](spec/internal/0001-v8-bootstrap.md)를 참고하세요.

```sh
mise exec -- bun run build:android
mise exec -- bun run build:ios-sim
```

이 부트스트랩은 앱 빌드 연결을 검증합니다. GPU 렌더링, 제품 UI, OTA, 공개 API 지원 완료를 의미하지 않습니다.

현재 Android 실기기와 iOS 시뮬레이터에서 확인한 부팅 결과 및 검증 범위는 [네이티브 부트스트랩 기록](docs/evidence/native-bootstrap-2026-09-28.md)에 있습니다.

### 실제 V8 우선순위 시뮬레이터 검증

실행 중인 Android 에뮬레이터 하나와 iOS 시뮬레이터 하나를 선택해 실제 V8 우선순위·등급별 FIFO 진단을 빌드부터 실행까지 반복합니다. Android 대상은 `emulator-*` serial만 허용하며, 실기기는 선택되지 않습니다. 여러 시뮬레이터가 켜져 있다면 `SPINON_ANDROID_EMULATOR_SERIAL`과 `SPINON_IOS_SIMULATOR_UDID`로 대상을 지정합니다. 로그와 화면 캡처는 Git에 포함되지 않는 `build/spinon/priority-validation/<UTC 시각>/`에 저장합니다.

```sh
mise exec -- bun run verify:r06-priority:simulators
mise exec -- bun run verify:r06-priority:fairness:simulators
```

여러 대상이 부팅되어 있으면 serial과 UDID를 고정해 실행할 수 있습니다.

```sh
SPINON_ANDROID_EMULATOR_SERIAL=emulator-5554 \
SPINON_IOS_SIMULATOR_UDID=ACA7BF91-E2D5-4CF7-909A-08D1AD95FF3D \
  mise exec -- bun run verify:r06-priority:simulators
```

테스트 목적·단일 배치의 범위와 남은 한계는 [R06 우선순위 검증 기록](spec/internal/evidence/r06-priority-simulators-2026-09-30.md)에 있습니다.

Android 16 ARM64 에뮬레이터와 iPhone 17 Pro / iOS 26.2 Simulator에서 혼합 우선순위/FIFO와 유한 높은 등급 유입을 각각 5회 확인하려면 `mise exec -- bun run verify:r06-priority:fairness:simulators`를 실행합니다. 이 명령은 Android `emulator-*`와 부팅된 iOS Simulator만 사용하며, 고정 V8 revision과 양쪽 `v8_jitless=false` 설정을 빌드 전에 검사합니다. Android 전용 반복 진단은 `SPINON_ANDROID_EMULATOR_SERIAL=emulator-5554 mise exec -- bun run verify:r06-priority:fairness:android`입니다. [교차 플랫폼 실행 근거](spec/internal/evidence/r06-priority-fairness-simulators-2026-10-08.md)는 유한 입력만 검증하며 성능 우위나 무한 유입 기아를 판정하지 않습니다.

로컬에서 [현재 초안 문서](spec/versions.md)를 보관하려면 저장소 루트에서 `bun run docs:version --out ./spinon-docs-draft`를 실행합니다. 새 폴더만 사용할 수 있고 실패한 출력도 자동으로 덮어쓰지 않습니다. 이 빌드는 다섯 고지 원문과 출처·길이·SHA-256 목록을 함께 보관합니다. 결과 폴더를 정적 HTTP 서버의 루트로 열고 `/spinon/`에서 문서 버전을 선택합니다. `/spinon/versions.json`에는 버전과 상태 원본의 SHA-256이 있습니다. 버전별 로드맵은 함께 저장한 상태 대장을 읽습니다. 이 명령은 빌드와 검사만 수행합니다.

문서 사이트는 첫 공식 릴리스 전까지 자동 배포하지 않습니다. GitHub Pages 워크플로는 수동 실행만 허용하며, 별도 요청 없이 실행하지 않습니다. `packages/docs/rspress.config.ts`의 기본 경로는 `/spinon/`입니다.

화면 이동과 딥링크의 공통 의미: [라우팅 명세](spec/0006-routing.md)

구현 경계와 순서: [Rust 코어 아키텍처 결정](docs/architecture.md)

변경된 청크·에셋만 전송하는 기능별 OTA 목표: [청크 기반 OTA 설계](docs/ota-design.md)

프로젝트 명령과 에이전트용 진단 인터페이스: [CLI·MCP 설계](docs/cli-mcp.md)

앱 코드의 태그·속성·이벤트 기준: [작성 문법 초안](docs/authoring-contract.md)

웹 태그·CSS와 JavaScript API 대응표: [HTML·CSS 명세](https://macstudio.tailed42f2.ts.net/spinon/compatibility.html), [JS API 명세](https://macstudio.tailed42f2.ts.net/spinon/js-api.html)

첫 번째 언어 선택 실험: [V8 연동 비교](spikes/v8-language-bridge/README.md)

CSS 빌드 변환과 Taffy 레이아웃의 최소 연결: [스타일·레이아웃 실험](spikes/style-layout/README.md)

Vite·Rspack CSS 산출 그래프 비교: [CSS 번들러 실험](spikes/css-bundler/README.md)
