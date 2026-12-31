# 저장소 회귀 검사

D06 · 0.1.0-draft · [비교 기준](../../plan/d06-host-regression.md) · [로컬 확인](../../spec/internal/evidence/d06-regression-2026-12-29/README.md)

[프로젝트 도구](../../mise.toml)를 설치하고 저장소 루트에서 실행한다.

```sh
mise exec -- bun install --frozen-lockfile --ignore-scripts
mise exec -- bun run test:ci
```

이 명령에서 Rust 증분 빌드는 기본적으로 꺼진다. `CARGO_INCREMENTAL=1`을 지정하면 해당 설정을 유지한다. 이전 빌드의 캐시는 삭제하지 않는다. 다른 Cargo 명령에는 영향을 주지 않는다.

문서 예제는 `bun run test:js`가 두 TypeScript 시험 파일을 Node 24.20.0의 독립 프로세스로 실행한다. [전역 객체 격리](../../spec/internal/evidence/d06-bootstrap-process-2026-12-29/README.md) 뒤에도 Linux에서 Bun이 개별 시험 통과 후 중단돼 [V8의 검사 수와 오류 전파](../../spec/internal/evidence/d06-bootstrap-v8-2026-12-29/README.md)를 대조했다. 신호 종료를 재시도하거나 무시하지 않는다.

[GitHub Actions](../../.github/workflows/regression.yml)는 main 갱신, main 대상 PR과 수동 요청에서 같은 [명령](regression.sh)을 실행한다. 읽기 권한으로 체크아웃하며 배포 경로와 분리한다. 도구 버전이 다르거나 중간 명령이 실패하면 해당 단계에서 멈춘다. Rust와 JS의 빌드 의존성은 Cargo.lock과 bun.lock에 고정한다. 로컬 발행과 수신 검사는 일회용 임시 디렉터리와 개발 키, 루프백 HTTP 서버를 사용한다.

| 단계 | 성공의 의미 |
| --- | --- |
| Rust | 코어의 문서 소유권·회수, 스타일 계산, 그래프, 개발용 발행과 OTA 설치·복구의 테스트 통과 |
| [런타임 문서와 편집기](../../spec/internal/evidence/d06-document-host-2026-12-30/README.md) | 현재 코드로 문서의 소유권·회수, 선택과 활성 입력을 직접 검사한다. 활성 입력 조회, [포커스에 따른 스타일과 배치](../../plan/c20-editor-state.md), [조건에 맞는 형제 순번](../../plan/c20-filtered-position.md), [필수 입력과 선택 입력에 따른 형제 배치](../../plan/c20-required.md), [유효성 변경 뒤 형제 배치](../../plan/c20-validity.md), [입력 종류 전환과 속성 보유량](../../plan/u06-input-modes.md), [이메일 형식과 목록 편집, 보유량과 형제 배치](../../plan/c20-email-validity.md), [URL 형식 조회와 형제 배치](../../plan/c20-url-validity.md), [앱 오류에 따른 형제 배치](../../plan/c20-custom-validity.md), [탭의 배치 변경과 해제 기한 및 예외 처리](../../plan/c20-tap-state.md), [프레임 신호 교체와 대기 순서](../../plan/e05-frame-coalescing.md), [세대 변경과 종료 시의 프레임 집계](../../spec/internal/evidence/e05-frame-pressure-2026-12-31/README.md) 중 하나라도 빠진 실행은 실패한다. 이 테스트 이름을 바꾸면 [실행 명령](runtime-document.sh)과 [명령 연결 검사](runtime-document.test.mjs)도 갱신한다. |
| [OTA 발행기 응답의 원문](../../spec/internal/evidence/d03-publisher-utf8-2027-01-01/README.md) | 잘못된 UTF-8과 유효한 대체 문자를 빌드 경로와 스냅샷 이름에서 구별한다. 개발 CLI의 결과 공개와 재시도를 확인한다. |
| [OTA 수신 명령 취소](../../spec/internal/evidence/d03-download-cancel-2026-12-31/README.md) | 기한이 있는 수신 시험을 별도로 실행한다. 신호로 인한 수신 취소와 기한 만료, 자식 회수와 출력 경로를 검사하고 네 가지 서명 묶음에서 검증을 취소한 뒤 다시 받는다. |
| [OTA 시작 중 강제 종료](../../spec/internal/evidence/d06-ota-process-2026-12-30/README.md) | Unix에서 실제 전송 묶음을 설치한 자식을 9개 조건에서 종료한다. 재시작 후 원문·출처·최고 순번·보고 대기열과 수신 확인을 검증한다. |
| Bun과 Node | 문서 묶음, 입력과 터치 처리, React 렌더러, 플랫폼 모듈, 업데이트 대상·서명과 실제 로컬 발행·수신 확인 |
| [웹 기록 저장과 라우터](../../spec/internal/evidence/u10-history-write-2026-12-31/README.md) | Node에서 쓰기 취소, 중첩 이동, 기록 소유권과 복귀, 메모리 기록과 Svelte 구독·링크를 검사한다. 실제 Chrome의 navigate 취소는 별도 실행한다. |
| [버튼 개발 서버](../../spec/internal/evidence/d06-button-close-2027-01-01/README.md)와 [CSS 규칙 조회](../../spec/internal/evidence/d06-rules-close-2027-01-01/README.md) | 대역으로 서버 준비 중단, 브라우저 명령 지연과 동시 실패를 검사한다. 실제 Chrome과 MCP 검사는 각 문서에서 별도로 확인한다. |
| [빈 문서와 파일 선택](../../spec/internal/evidence/d06-mixed-picker-close-2027-01-01/README.md) | 빈 문서 두 실행 사이의 종료와 파일 선택 중단을 다룬다. 실제 파일 전송과 웹 관찰은 별도 Chrome 실행에서 확인한다. |
| [Chrome 155 수집 명령의 종료](../../spec/internal/evidence/d06-css-pinned-close-2027-01-01/README.md) | 여섯 명령의 버전 검사 순서, 첫 요청과 연결 중단, 보관한 이미지로 출력하는 경로를 대역으로 검증한다. |
| [CSS 비교 명령의 종료](../../spec/internal/evidence/d06-css-capture-close-2027-01-01/README.md) | 일곱 명령의 첫 요청 도중 종료, 조회 중 신호와 오류를 대역으로 재현한다. 실제 Chrome 대조는 링크의 실행 절차를 따른다. |
| [JS 호환성 도구의 종료](../../spec/internal/evidence/d06-js-compat-close-2027-01-01/README.md) | 기본 검사에서 브라우저를 여는 중의 신호, 조회와 종료 실패를 확인한다. 모듈과 번들까지 포함할 때는 [전체 중단 검사](../../spikes/js-compat/README.md#브라우저-종료-검사)를 실행한다. |
| [외부 링크 비교의 웹 종료](../../spec/internal/evidence/d06-external-close-2027-01-01/README.md) | Chrome을 닫은 뒤 Android 포트를 예약한다. 등록 실패와 모바일 빌드 실패를 구분해 해제를 확인한다. CI는 명령 기록기를 쓰며 로컬에서는 `node packages/cli/test/local-web-close.test.mjs --chrome`으로 웹 앱을 직접 연다. |
| [크기 관찰 기준의 세션 종료](../../spec/internal/evidence/d06-observer-close-2027-01-01/README.md) | 같은 빈 문서 검사에서 세 배율을 순서대로 열고, 중단과 재시도 뒤 전용 세션이 사라졌는지 확인한다. J12의 크기와 교차 관찰 기록은 별도로 읽는다. |
| [빈 문서의 브라우저 종료](../../spec/internal/evidence/d06-blank-browser-2026-12-31/README.md) | DOM 배율과 CSS 진단 수집을 중단하면 전용 Chrome만 닫고 목록에서 사라졌는지 검사한다. CI는 명령 기록기를 사용한다. 로컬 Chrome은 `node packages/cli/test/blank-close.test.mjs --chrome`으로 확인한다. |
| [입력 기준 수집기 종료](../../spec/internal/evidence/d06-input-close-2026-12-31/README.md) | 두 기준의 정상 저장, 기존 파일 보존과 열기 응답 대기 중 종료를 명령 기록기로 검사한다. 로컬에서는 `node packages/cli/test/input-close.test.mjs --chrome`으로 실제 세션 종료와 기존 Chrome 출력 일치를 확인한다. |
| [Chrome 종료 재확인과 문자열 보존](../../spec/internal/evidence/d06-record-retry-2026-12-31/README.md) | 두 종료 검사에서 전용 세션의 재시도와 원래 오류, 짝 없는 서로게이트의 전달을 확인한다. |
| [기본 카운터·제목·폭 변경·버튼 이름](../../spec/internal/evidence/d06-example-browsers-2026-12-31/README.md) | 전용 브라우저의 열기와 동작 중 신호, 동작과 종료 실패, 이전 버튼 이름 수집기의 지문을 확인한다. CI는 명령 기록기를 쓰고 실제 Chrome 중단 검사는 로컬에서 실행한다. |
| [공통 웹 수집기 종료](../../spec/internal/evidence/d06-record-close-2026-12-31/README.md) | 전용 세션의 생성과 종료, 신호 처리, 중복 호출과 목록 오류를 대조한다. CI에서는 명령 기록기를 쓴다. 로컬에서 `node packages/cli/test/record-close.test.mjs --chrome`으로 Chrome에서 종료와 중단을 확인한다. |
| [Android 표면 연결의 입력 거절](../../spec/internal/evidence/d06-attach-exit-2026-12-31/README.md) | 잘못된 관찰값과 깨진 JSON, 누락 파일의 진단 및 종료 경로를 구별한다. |
| [개발 검사 중단](../../spec/internal/evidence/d06-dev-interrupt-2026-12-31/README.md) | 모듈 교체, Vue·Svelte 개발 검사와 [CSS 예제 검사](../../spec/internal/evidence/d06-css-browser-2026-12-31/README.md)를 중단할 때 해당 세션만 닫고 개발 서버에 종료를 요청한다. 실제 Chrome 검사는 `node packages/cli/test/dev-interrupt.test.mjs --chrome`으로 실행한다. |
| [모듈 교체 검사 종료](../../spec/internal/evidence/d06-hot-close-2026-12-31/README.md) | 브라우저를 열기 전후와 기록 저장·닫기 실패에서 수집기가 해당 세션에만 종료를 요청하고 시험 서버를 정리한다. CI에서는 명령을 기록하는 시험 도구를 사용한다. 실제 Chrome 검사는 별도다. |
| [일반 요소 생성](../../spec/internal/evidence/j10-element-names-2026-12-29/README.md) | 유니코드 이름과 옵션, 이름공간 생성과의 차이를 두 번들러와 세 플랫폼의 기록에서 확인 |
| [HTML 이름공간 생성과 조회](../../spec/internal/evidence/j10-create-element-ns-2026-12-29/README.md) | 혼합 대소문자, 부모 변경과 조회, 예외를 앱 6개에서 확인하고 관련 입력 3종은 적합성 검사에서 재검사 |
| [앱의 링크와 버튼](../../spec/internal/evidence/j12-routed-click-2026-12-29/README.md) | 세 프레임워크의 앱 이벤트, 취소와 경로, Svelte 첫 문서, UIKit의 새 요소와 교체 전 요소 구분 |
| [속성 조회와 제거](../../spec/internal/evidence/j10-attribute-namespace-2026-12-29/README.md) | 속성 이름의 정확한 철자, 제거와 다른 속성 API의 동기화, 저장된 앱 6개 확인 |
| [이름공간 검색](../../spec/internal/evidence/j10-namespace-2026-12-29/README.md) | HTML 요소 이름의 대소문자, 이동·분리·복제에 따른 자손 검색과 저장된 앱 6개의 결과 확인 |
| [Enter 키 표시](../../spec/internal/evidence/u06-enter-key-2026-12-29/README.md) | 힌트의 변경·제거, 입력값과 OS 편집기 속성을 저장한 기록에서 확인 |
| [제어 입력의 값과 선택](../../spec/internal/evidence/u06-selection-2026-12-29/README.md) | 웹과 모바일의 편집기 상태 181단계, 현재 앱에서 재수집한 조합과 일반 입력 46단계를 대조 |
| [한 줄 입력의 조합 종료](../../spec/internal/evidence/u06-composition-end-2026-12-29/README.md) | 두 플랫폼의 변경 전후 조합·입력 취소·새 편집과 일반 앱의 입력 및 초기화 기록 70단계를 대조 |
| [iOS 한국어 키보드](../../spec/internal/evidence/u06-keyboard-screen-2026-12-29/README.md) | 변경 전후 Vite와 Rspack 앱의 키 이름, 값, 닫기와 재열기, 입력기 종류를 대조 |
| [서명 앱의 한도](../../spec/internal/evidence/d04-preview-limit-2026-12-29/README.md) | 같은 서명에서 큰 파일의 거부와 재시도, 앱 재시작과 복구 상태의 기록 비교 |
| [모바일 Rust 패키지](../../spec/internal/0160-mobile-rust.md) | Cargo.lock과 표, 대상별로 보관한 선언 목록의 요약값 비교. Cargo 트리 재생성은 의존성이 준비된 환경에서 별도로 실행한다. |
| [적합성 검사](../../spec/0009-conformance-scenarios.md) | 웹의 버튼 교체·키보드·조합 종료·선택·요소 생성 옵션·이름공간 생성·속성 조회와 제거를 포함한 [14개 시나리오](../../spec/internal/evidence/x16-selection-2026-12-29/README.md) 재현, 자료 손상·누락 검출과 엄격 판정의 차이 확인 |
| [DOM 앱 41종](../../spec/internal/evidence/x16-dom-grid-2026-12-29/README.md) | 웹·Android·iOS 두 번들러의 화면·입력 기록과 기존 Chrome 원본 및 1,082개 항목의 수와 순서 검증 |

저장한 결과를 재현해도 엄격 판정에는 실패·부분 검증·판정 차단이 남을 수 있다. `bun run test:conformance --strict`의 종료값은 모든 해당 항목이 일치하면 0, 자료나 실행 오류면 1, 알려진 명세 차이 또는 차단이 있으면 2다. 예상하지 않은 판정 변화는 회귀 검사에서 따로 확인한다.

새 모바일 빌드와 가상 기기 입력은 [DOM 앱 일괄 검사](../../spec/0009-conformance-scenarios.md#dom-앱-일괄-검사)로 실행한다. 실기기 GPU 표시와 OS 입력, 장시간 누수, 실제 배포 키와 서버를 사용한 복구는 여전히 별도 검증 대상이다.

[저장한 기기 기록](../../spec/internal/evidence/d06-devices-2026-12-29/README.md) 중 장시간 시험의 iOS 누수 도구는 판정 불가였다. 저장소 검사는 해당 자료의 종료값 2와 판정 불가의 원인, 각 단계와 전체 지문을 대조한다. 장시간 시험의 새 실행에는 이 예외를 적용하지 않는다. 한쪽 수집에서 오류가 발생해도 다른 기기는 실행하고, 전체 요약은 두 기기에서 모두 수집한 경우에만 쓴다. [Android 연속 입력](../../spec/internal/evidence/e05-android-inputs-2026-12-29/README.md)도 네 조합에서 입력 횟수와 JS 큐 통계를 다시 비교한다.

## 전용 가상 기기 회귀

D06 · 0.1.0-draft · [실행 기준](../../plan/d06-mobile-regression.md) · [결과와 남은 차이](../../spec/internal/evidence/d06-devices-2026-12-29/README.md)

앱을 설치·실행하고 입력을 보내는 macOS 전용 명령이다. Android 17 ARM64 AVD와 iPhone 17 Pro iOS 26.2 Simulator에서 확인했다. V8·Android SDK와 NDK·Xcode·XcodeGen·Chrome 159 및 [모바일 개발 도구](../../spec/api/cli.md)를 준비한다. 두 기기는 다른 테스트가 사용하지 않는 전용 가상 기기를 지정한다. 화면은 회전하고 앱이 백그라운드로 이동할 수 있다. 물리 기기의 일련번호나 임의의 booted 대상은 허용하지 않는다.

```sh
export SPINON_SIM_DEVICE_SET="$SIMULATOR_DIRECTORY"
bun run test:ci:devices --run "$NEW_RUN" "$ANDROID" "$IOS" "$IDB_SOCKET"
bun run test:ci:devices --verify "$NEW_RUN"
```

- ANDROID는 실행 중인 AVD의 emulator-번호, IOS는 해당 세트에서 부팅한 Simulator의 UUID, IDB_SOCKET은 그 Simulator의 idb 소켓 경로다. 실행 경로 NEW_RUN은 존재하지 않아야 하며 부모 폴더는 미리 만든다.
- 두 번들러에서 웹과 두 모바일에 프로덕션 앱을 만들고 PNG 표시·교체·잘못된 입력·다시 받기, 이어 모바일의 내장본과 개발용 서명 업데이트·거부·오류·복구를 검사한다. 앱별 로컬 패킷과 시험 키만 사용한다. 호스트의 배포 자격은 필요하지 않다.

```sh
export SPINON_SIM_DEVICE_SET="$HOME/Library/Developer/CoreSimulator/Devices"
bun run test:ci:devices --soak "$NEW_SOAK" "$ANDROID" "$XCTEST_IOS"
bun run test:ci:devices --verify-soak "$NEW_SOAK"
```

- 장시간 검사는 XCTest가 찾을 수 있는 시스템 세트에 별도로 만든 Simulator의 UUID를 XCTEST_IOS로 지정한다. 먼저 iOS, 이어 Android에서 개발 앱의 회전과 홈 복귀를 각각 30회, 탭을 각각 120회 수행한다. 각 플랫폼에서 10분 이상 소요된다. 빌드 오류와 JS 오류 뒤에는 정상 앱으로 되돌려 추가 탭을 확인한다. Android에서 SPINON_E07_THREADS=1로 실행하면 스레드별 표본도 수집한다.
- 성공한 수집은 records에 화면·관찰 원본을 복사하고 summary.json에 결과와 지문을 쓴다. build는 로컬 작업용이다. 수집이 중단된 폴더를 이어 쓰지 않는다. 실패한 단계의 기록은 남기고 다른 경로에서 새로 실행한다.
- --verify, --verify-soak와 --verify-recovery는 기기에 접근하지 않는다. 저장한 화면과 관찰 순서, 개수, 입력 상태, 요약과 파일 지문을 다시 대조한다. 기록 자체의 출처 인증은 제공하지 않는다.
- 종료값 0은 이 입력에서 대조 성공이다. 잘못된 인자, 수집·대조 실패, 확인된 누수는 1이다. 장시간 검사에서 누수 도구가 두 표본 모두를 판정하지 못했거나 메모리·스레드 변화에 추가 조사가 필요하면 2다. 누수 도구가 일부 결과만 제공했을 때도 2로 처리한다. Android의 힙 누수는 측정하지 않는다. 결과를 실기기 누수 부재나 배포 승인으로 사용할 수 없다.

## OTA 한도와 복구

D06·D04 · `0.1.0-draft` · [판정 기준](../../plan/d06-ota-recovery.md) · [이전 설치물과 관찰 기록의 대조](../../spec/internal/evidence/d06-ota-recovery-2026-12-31/README.md)

```sh
export SPINON_SIM_DEVICE_SET="$SIMULATOR_DIRECTORY"
bun run test:ci:devices --recovery "$NEW_RUN" "$ANDROID" "$IOS" "$IDB_SOCKET"
bun run test:ci:devices --verify-recovery "$NEW_RUN"
```

새 수집은 위의 전용 가상 기기 설정과 존재하지 않는 새 경로를 사용한다. Vite·Rspack과 Android·iOS의 조합마다 전송 한도 초과 후 압축본 재시도 23단계, 임시 저장 한도 초과와 손상 객체 거절 후 재사용 25단계를 순서대로 검사한다. 두 시험 모두 JS 오류·시간 초과·시작 중단 이후의 복구 보고와 후속 업데이트, 내장본 복귀까지 검사한다. 한 시험이 실패해도 다른 시험은 진행한다.

설치물의 정책과 패킷은 수집 시 확인한다. build에는 설치물과 개발 설정이 있으므로 로컬에 남긴다. 두 시험이 모두 성공한 경우에만 records의 209개 파일을 대조한 뒤 summary.json에 지문·한도·바이트 수·복구 건수를 쓴다. 재검사에는 이 두 항목만 필요하다. 기기 인자를 주거나 기록이 누락·변경된 경우, 허용하지 않은 파일이 있는 경우에는 종료값 1로 실패한다. 정상 대조는 0이다. 기기를 사용하지 않는 CI는 [저장한 새 기록](../../spec/internal/evidence/d06-recovery-run-2026-12-31/README.md)을 재검사하고 [잘못 바꾼 화면과 설치 정보](recovery.test.mjs)가 거절되는지도 확인한다.

[화면 기준](../../plan/d06-recovery-screens.md)은 같은 기기 설정에서 얻은 이전 전송 한도 시험의 일곱 화면을 사용한다. 전체 PNG 지문과 함께 Android에서는 1080×2400의 148~593행, iOS에서는 1206×2622의 221~702행을 0부터 세어 모든 열의 RGBA를 비교한다. 다른 화면으로 바꾼 뒤 파일 지문만 갱신해도 실패한다. 이전 설치 공간 시험의 밝은 화면 두 장은 당시 앱에서 해당 단계의 원본만 허용한다. 새 기기나 새 화면 크기는 기준을 별도로 검토해야 한다.

수집 시 내장 앱의 preview.json과 관찰한 앱 식별자를 비교한다. 여덟 앱의 식별자는 모두 달라야 한다. 재검사에서는 설치 파일을 열지 않으므로 보관된 식별자, 지문과 관찰 기록에 한해 비교한다.
