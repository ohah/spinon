# C02 · 기능 이름을 붙인 지연 화면

2026-12-30 · [사전 기준](../../../../plan/c02-feature-entries.md) · [앱 설정](../../../../packages/cli/scripts/feature-entries/fixture.mjs) · [화면 입력](../../../../packages/cli/scripts/style-folders/fixture.mjs) · [규칙](../../0105-bundler-graph.md#문서-앱의-기능별-의존성)

## 변경 전과 후

macOS arm64, Node 24.20.0, Vite 8.3.1, Rspack 2.2.7의 프로덕션 문서 청크에 같은 설정을 사용했다. App.jsx에서 버튼을 누르면 ui/panel/show.js를 가져온다. 이 파일을 panel로 지정했다.

- [7edefcfa6의 결과](before/result.json)에서는 기능 설정이 보고서에 없었고 모바일의 features에는 main만 있었다. [현재 결과](after/result.json)는 각각 chunk-BeCawSiW.js와 chunk-2.js에 panel을 대응시킨다. 모바일에서는 새 기능과 청크의 분류, 임의 스냅샷 ID를 제외한 매니페스트 전체를 대조했다. main에서 panel로 들어오는 동적 요청과 파일 내용이 유지됐다.
- [기존 앱 네 개](../c02-style-folders-2026-12-30/README.md)의 매니페스트와 객체로 만든 별도 입력은 [기존 호스트](baseline.json)와 [현재 호스트](host.json)에서 각각 12건을 대조했다. 각 앱의 원본, 기능만 등록한 경우, 그 청크를 entry로도 바꾼 경우의 순서다. 두 버전의 spinon_graph::open_local과 내장 스타일 해석기 document_styles를 호출했다. 두 번째 입력은 모두 Reference다. 세 번째 입력은 지연 스타일 연결 오류에서 초기 스타일 없음과 지연 루트 세 개로 바뀌었다. 기존 runtimeId로 호출한 이 비교는 로컬 해석기 검사에 한정한다.
- Chrome 159.0.8154.113에서 버튼을 누르기 전에는 panel의 JS와 스타일, 그림, 글꼴을 요청하지 않았다. 클릭 후 각각 한 번 요청했고 [기준 HTML](after/reference.png), [Vite](after/vite.png), [Rspack](after/rspack.png)의 화면 해시가 같았다. panel의 의존 파일은 네 CSS, PNG, 글꼴과 JS를 합쳐 일곱 개다. main은 이 일곱 개와 자신의 JS, 번들러가 따로 만든 시작 파일까지 포함한다.

## 모바일 앱과 변경 묶음

Android 17 API 37 arm64-v8a 에뮬레이터와 iOS 26.2 arm64 시뮬레이터에서 runtime:0.1.0:feature-styles로 내장 앱을 빌드했다. Open에서 버튼 중앙을 탭했다. Ready의 버튼 크기 120×44와 다음 그림의 네 색, 글자 띠 80×20을 화면 배율로 환산해 대조했다. Open에서는 이 띠가 보이지 않았다. 각 폴더에 앱의 manifest.json, 빌드의 features.json, 프레임 정보와 두 화면을 기록했다.

| 앱 | 메타데이터 | 새 본문 | 전송 합계 | 재사용 원본 |
| --- | ---: | ---: | ---: | ---: |
| [Android Vite](android-vite/observed.json) | 3,997 | 117 | 4,114 | 398,167 |
| [iOS Vite](ios-vite/observed.json) | 3,989 | 117 | 4,106 | 398,167 |
| [Android Rspack](android-rspack/observed.json) | 4,373 | 117 | 4,490 | 481,510 |
| [iOS Rspack](ios-rspack/observed.json) | 4,365 | 117 | 4,482 | 481,510 |

표의 단위는 바이트다. [로컬 서명과 패키징](../../../../tools/css-reference/script-style-packet.mjs)은 자식 parts/theme.css의 색상 한 자리만 바꿨다. 전체 자식 파일 하나가 새 객체였다. 실제로 기록한 묶음 길이와 같은 한도에서 성공했고 1바이트 낮춘 모의 실행에서 Size로 거부했다.

[영향 비교](changes.json)는 같은 네 입력을 다시 빌드해 원본 매니페스트와 변경 후 객체 ID를 대조했다. [Rust 비교기](../../../../crates/spinon-graph/src/changes.rs)의 changes_since에 같은 채널과 논리 ID를 가정하면 main과 panel이 영향을 받았고 새 객체는 하나였다. 연속성을 모른다고 지정하면 앱 전체와 모든 객체가 후보였다. 이 가정은 실제 채널 승인에 쓰지 않았다.

## 서명 앱의 복구

[별도 앱](../../../../packages/cli/scripts/check-ota-app.mjs)의 features 입력은 record.js를 동적으로 두 번 불러오고 모듈이 한 번만 실행됐을 때 확인 문구를 표시한다. Vite의 [Android 앱](ota/android/result.json)과 [iOS 앱](ota/ios/result.json)에서 각각 여섯 매니페스트를 [기능을 지정하지 않은 실험](../c02-mobile-lazy-css-2026-12-30/README.md)과 대조했다. 런타임과 스냅샷 ID, 추가한 기능과 해당 청크의 분류를 제외한 내용이 일치했다.

- 각 앱에서 21개 화면과 저장 상태를 확인했다. 내장 A에서 서명 B를 적용하고 재시작한 뒤, 변조한 묶음과 이미 쓴 승인을 다시 넣어도 B를 유지했다. C의 JS 예외, D의 시간 초과와 E의 확인 전 종료 뒤에도 B로 복구했다. 실패 이유와 각각 4, 6, 8인 복구 순번을 확인했다.
- 다음 승인 F에서는 진입할 때 여백 16을 유지하다가 열기를 눌렀을 때 36으로 바뀌었다. B에서 바뀐 파일은 24바이트인 spacing.css 하나였다. 객체 네 개를 재사용했고 전송 길이는 Android 2,500바이트, iOS 2,492바이트였다. 마지막으로 상태 파일을 손상시켰을 때 내장 A가 열렸다.
- 전용 앱의 로컬 파일로 묶음을 주입했다. 서버를 통해 전달하거나 실기기에서 실행하지 않았다.

## 재검사

```sh
node --test packages/cli/test/graph-feature-entries.test.mjs
node packages/cli/scripts/asset-urls/verify.mjs spec/internal/evidence/c02-feature-entries-2026-12-30 features
node packages/cli/scripts/verify-mobile-styles.mjs spec/internal/evidence/c02-feature-entries-2026-12-30 features
```

[브라우저 실행기](../../../../packages/cli/scripts/asset-urls/capture.mjs)에 새 출력 경로, before 또는 after, features를 전달한다. before는 기존 소스에 현재 실행기와 입력을 붙인다. after는 로컬 발행 도구가 필요하다. [모바일 실행기](../../../../packages/cli/scripts/asset-urls/mobile.mjs)는 새 출력 경로, 플랫폼, 번들러, 전용 기기 ID, iOS용 소켓 경로와 features를 받는다. Android는 소켓 자리를 빈 문자열로 둔다. 서명 앱을 다시 실행할 때는 check-ota-app.mjs에 새 출력 경로, Android ID, iOS ID, 소켓 경로, vite와 features를 전달한다. [대조 도구](../../../../packages/cli/scripts/asset-urls/verify.mjs)는 저장된 입력과 결과를 검사한다. 실기기 실행, 원격 OTA 설치와 운영 배포는 이 비교에 포함되지 않는다.
