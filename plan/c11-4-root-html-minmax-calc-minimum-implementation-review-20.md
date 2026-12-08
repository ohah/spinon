# C11.4 Root HTML `minmax(calc(), max-content)` 구현·실행 적대 검토

**검토 대상 계획 SHA-256:** `015947662f734a86ce7d7677ef17a5d1d4660fc55a6438dd1d14818f8504a640`
**코드·fixture source manifest SHA-256:** `5fff2037bb40acf2b851fc14ae7cec61a41c0228de3bad7506b06bcae5113f26`
**실행:** Android API 37 ARM64 AVD / iPhone 17 Pro, iOS 26.2 Simulator
**검토 성격:** 계획 pass03을 반복 승인하지 않고, 변경된 Rust 모듈 구성·현재 소스·최신 앱 실행과 artifact 경계를 20개 실패 관점으로 대조했다. PR diff review와 merge 판정은 아니다.

| # | 공격 관점과 실패 반례 | 실행 결과와 판정 |
| --- | --- | --- |
| 1 | AST가 Calc `Sum`이 아니거나 term이 더 있어도 수치가 같다는 이유로 통과할 수 있다. | projection/layout 테스트는 `Percentage(2.0)`와 축별 exact `LengthPx` 두 항만 허용한다. **PASS** |
| 2 | CSS math handle이 다른 node에서 왔어도 값만 같으면 재사용될 수 있다. | node·property owner가 현재 Grid와 맞는지 검사하고 mismatch·missing handle negative cases가 있다. **PASS** |
| 3 | 열/행 축을 바꾸거나 Calc property를 반대로 연결해도 결과 숫자만 보고 놓칠 수 있다. | 축마다 CSS property, term 상수, used-track, node trace를 결합한다. **PASS** |
| 4 | `max-content`가 최소보다 작을 때 minimum floor가 적용되지 않아 track이 10px로 줄 수 있다. | final used track은 열 24px·행 22px와 exact string/count로 비교된다. **PASS** |
| 5 | auto-repeat, 추가 track, named line, template area가 narrow profile admission을 우회할 수 있다. | profile·projection negative tests가 topology 변형을 거부한다. **PASS** |
| 6 | definite control 결과가 cyclic scene의 성공 근거로 잘못 재사용될 수 있다. | 2 cyclic scene과 2 definite control을 별도로 생성하고 각각 frame/used tracks를 검증한다. **PASS** |
| 7 | root frame만 맞고 item overflow나 payload frame이 잘못되어도 통과할 수 있다. | 네 scene 모두 root/item/payload frame을 ±0.02 CSS px로 각각 검사한다. **PASS** |
| 8 | item frame은 커졌지만 Taffy used track list 자체는 작거나 implicit track이 추가될 수 있다. | 각 scene의 양 축 used-track list, explicit count, implicit counts, collapsed indices를 따로 검사한다. **PASS** |
| 9 | font·text·image intrinsic contribution이 고정 10px payload 대신 결과를 바꿀 수 있다. | fixed block payload 외의 content topology는 허용하지 않고 intrinsic contribution은 10px로 확인한다. **PASS** |
| 10 | dark-media invalid revision이 이전 성공 layout을 새 revision으로 재게시할 수 있다. | 동일 RuntimeSession에서 success→invalid rejection→recovery를 실행하고 key와 document/environment revision을 대조한다. **PASS** |
| 11 | RuntimeSession 외부 helper만 실행하고 parsed Root HTML 경로를 거치지 않을 수 있다. | Rust tests는 `new_runtime_gpu_with_root_html`로 fixture를 파싱해 검사한다. 앱 화면 route도 동일 HTML asset을 C0410 Root HTML 경로에 전달한다. **PASS** |
| 12 | 앱 route의 asset 내용이 Chrome fixture와 달라도 같은 route 이름만으로 통과할 수 있다. | Android/iOS 로그의 1,995-byte asset SHA가 fixture SHA와 일치한다. **PASS** |
| 13 | 화면 route의 14 boxes aggregate를 개별 typed track·node geometry 검증이라고 과장할 수 있다. | 계획과 evidence가 화면 로그의 scope를 `layout-ready`, `boxes=14`, root frame, draw/present로 한정하고 개별 값은 RuntimeSession test/recovery report에 둔다. **PASS** |
| 14 | opt-in recovery report를 화면 route와 같은 실행이라고 혼합할 수 있다. | Android/iOS recovery route의 별도 launch와 FFI report를 분리 저장했다. report에는 4 scene frame/used track과 same-session revision이 있다. **PASS** |
| 15 | 화면이 surface를 생성했지만 실제 draw/present를 하지 않았을 수 있다. | Android와 iOS 로그에 `SPINON_C0410_DRAW ... status=0 presented boxes=14`가 있고 캡처에서도 scene이 보인다. **PASS** |
| 16 | Android launch가 이미 떠 있는 기본 Activity에 hot intent만 보내 실제 route를 실행하지 않을 수 있다. | `am start -W -S`로 cold launch했고 asset hash, root-html layout, draw markers가 새 PID에서 기록됐다. **PASS** |
| 17 | 기본 artifact에도 test route가 포함되어 사용자가 opt-in feature에 의존할 수 있다. | 새 Debug 기본 build에서 Android asset/DEX route 및 iOS asset/binary marker가 없고 positive control에는 있다. 해시와 overwrite 순서를 기록했다. **PASS** |
| 18 | 모듈 분리 중 helper 접근 경로나 Rust 파일 크기 규칙을 깨뜨리거나 FFI feature에서 compile 오류가 생길 수 있다. | verifier 346줄과 assertion module 211줄로 나눴고, `cargo check -p spinon-ffi --features c04-runtime-gpu-fixture-test`와 `cargo fmt --all -- --check`가 통과했다. **PASS** |
| 19 | 최종 숫자가 맞다는 이유로 Taffy의 cyclic intrinsic pass→final definite pass 순서까지 구현 증거라고 주장할 수 있다. | 일반 Grid trace가 내부 호출 순서를 노출하지 않는다. final track은 검증했지만 phase attribution은 미확정이다. **PARTIAL** |
| 20 | simulator image를 hardware GPU/pixel parity로 확대하거나 기존 broad regression 실패를 변경 성공으로 포장할 수 있다. | Android는 SwiftShader software AVD, iOS는 Simulator Metal이다. raw surface readback·실기기는 없고 broad fit-content baseline 실패 2건은 남았다. C11.4/C11은 미완료로 유지한다. **PARTIAL** |

## 판정

이 구현 후보의 고정 Root HTML 입력, RuntimeSession 수치, 앱 route, Debug artifact 경계, Rust 모듈 컴파일을 20개의 별도 관점에서 대조했다. **18 PASS, 2 PARTIAL, 0 BLOCKER**다. PARTIAL은 Taffy 내부 phase sequence의 미관측과 simulator/기존 baseline의 검증 한계다. 이 결과는 네 scene의 후보 구현 근거이며 일반 `minmax(calc())`, WPT, 전체 C11.4 또는 C11 완료 판정이 아니다.
