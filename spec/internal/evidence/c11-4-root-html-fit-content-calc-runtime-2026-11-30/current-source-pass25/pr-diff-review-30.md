# C11.4 Root HTML `fit-content(calc())` PR diff 적대적 검토

- **기준 커밋:** `46763dc90254c7d04aae50707822ad736bf1202a`
- **코드 기준:** [현재 소스 manifest](source-manifest.txt), SHA-256 `a6831b7901278c11a4979ac997039dc68c18309afb6e2cb6b8fc01e3e4ff5fb3`
- **검토 범위:** 제한된 Cascade·projection·Taffy layout·RuntimeSession 경로, Android/iOS opt-in fixture 연결, API/상태/계획/로드맵 및 실행·Tailnet 근거. 계획 검토와 구현/runtime 검토는 PR diff 검토로 재사용하지 않았다.
- **판정:** PR 차원의 아래 30개 실패 관점을 따로 확인했다. 지원 범위의 blocker는 찾지 못했다. 미실행 또는 제한된 증거는 완료 주장을 막는 제한으로 남겼다.

| # | 적대적 관점 | 확인 및 판정 |
|---:|---|---|
| 1 | 네 장면만 검증하고 일반 CSS `calc()` 지원으로 표현하는가 | 상태 대장·CSS 호환표·내부 계약은 exact bounded profile이며 C11.4/WPT 완료로 승격하지 않는다. 통과 |
| 2 | calc AST에 음수·중첩·추가 항·비유한 값이 들어오는가 | Cascade typed math와 projection/layout admission이 직접 두 항의 유한한 비음수 percentage 1개와 px 1개만 받는다. focused negative cases가 로그에 있다. 통과 |
| 3 | 행과 열의 unsupported calc가 같은 property로 오진되는가 | 축별 property helper와 pass26 회귀가 row-only를 `grid-template-rows`, column-only를 columns로 귀속한다. 두 축 모두 있을 때는 열 우선이다. 통과 |
| 4 | calc가 없는 Grid가 새 오류 경로를 타는가 | helper는 calc가 없으면 property를 반환하지 않으며 기존 track admission 경로를 유지한다. 통과 |
| 5 | 행 calc 진단 수정이 CSS 지원 범위를 넓히는가 | pass26 수정은 거부 오류의 property 선택에 한정되고 supported-shape 검사는 유지된다. 통과 |
| 6 | 다른 runtime profile이 이 후보의 정렬·intrinsic 예외를 얻는가 | style projection의 예외는 `RuntimeRootHtmlTextPaintV1` 및 exact candidate gate에 연결된다. layout의 직접 public input에도 독립 validation이 있다. 통과 |
| 7 | Calc ID가 다른 node나 property 소유로 바뀌어도 Taffy로 전달되는가 | layout 검사는 math registry에서 ID 존재, node owner, `GridTemplateColumns/Rows` property, AST를 확인한다. 통과 |
| 8 | 중복되거나 없는 Calc ID가 임의 값으로 해석되는가 | registry 인덱싱은 중복을 거부하고 각 축 validator는 누락 binding을 오류로 반환한다. 회귀 로그를 확인했다. 통과 |
| 9 | style 재계산 후 이전 calc AST 또는 projection이 재사용되는가 | incremental cascade의 Grid math invalidation과 snapshot math 보존 diff를 대조했고, RuntimeSession 실패 후 같은 문서 수정·재계산 시나리오가 있다. 통과 |
| 10 | projection만 통과하고 직접 `LayoutInput`은 profile을 우회하는가 | `GridPlacementMode::RootHtmlFitContentV1`의 Taffy 진입 전에 calc track, track pair, owner 및 scene shape를 다시 검사한다. 통과 |
| 11 | cyclic percentage basis를 임의로 definite 값에 고정하는가 | cyclic column/row와 definite control은 독립 Chrome 158 기준 및 고정 viewport/DPR에 비교된다. 네 scene RuntimeSession 결과가 기록됐다. 통과 |
| 12 | row·column 축 중 하나의 cyclic sizing이 다른 경로로 누락되는가 | cyclic row와 column, definite column, small-cap control을 모두 확인했고 row diagnostic 결함은 재현 후 수정했다. 통과 |
| 13 | fit-content cap와 used track 값이 서로 달라도 frame만 맞아 통과하는가 | typed calc track, root/item/content frame, revision key를 함께 비교한다. 허용치는 CSS px 0.02다. 통과 |
| 14 | Grid item의 자동 최소 크기가 Taffy 변환에서 달라지는가 | 제한 profile의 auto dimension·zero minimum과 한 직접 content child의 fixed px 크기, min/max·aspect-ratio 조건을 검사한다. 통과 |
| 15 | gap·padding·margin·border·overflow 또는 sizing dimension이 결과를 바꾸는가 | Root HTML projection과 직접 layout 입력이 고정된 크기 및 무 box-edge·zero-gap·visible-overflow 조건을 검사한다. 이웃 경계 테스트가 있다. 통과 |
| 16 | unsupported track 조합이 profile admission 뒤에 섞이는가 | auto-repeat, named line, 추가 intrinsic track, 0px/24px/37px 반대 축 등 negative neighbor가 fail-closed다. 통과 |
| 17 | 컨테이너에 두 번째 item 또는 item에 두 번째 child가 있어도 제한 장면으로 처리하는가 | layout `validate_scene`은 컨테이너 child와 item child 각각 정확히 하나를 요구하고, content child의 추가 child·text·nested grid를 거부한다. 통과 |
| 18 | placement·order·positioning·중첩 Grid가 제한 경로를 우회하는가 | container/item/content의 position 및 item placement, order, self-alignment, nested grid 제약을 확인했다. 통과 |
| 19 | CSS 정렬과 typed layout 정렬의 의미가 다르게 매핑되는가 | `start`는 `Position(Start, safety=None)`으로 제한하고 `normal`·`flex-start` 등 유사 값은 direct input에서 허용하지 않는다. Chrome geometry와 함께 확인했다. 통과 |
| 20 | 증분 revision 중 stale Ready snapshot이 새 문서 결과로 노출되는가 | 같은 RuntimeSession에서 초기 Ready revision 1, invalid revision 2 실패, 복구 revision 3 Ready 순서를 두 플랫폼 로그에서 확인했다. 통과 |
| 21 | 실패 revision에서 이전 완료 결과가 새 revision 완료로 표시되는가 | 실패 report의 requested key와 completed key를 비교하고 실패 revision의 Ready 게시를 거부한다. 복구 뒤 scene geometry가 초기 값과 같다. 통과 |
| 22 | DOM 변경 fixture가 실제 HostDocument에 반영되지 않고 합성 실패만 검사하는가 | Android/iOS adapter가 동일 RuntimeSession에서 inline style 변경과 원복을 수행하고 snapshot의 속성을 확인한다. 통과 |
| 23 | 테스트/fixture 코드가 기본 제품 빌드에 들어가는가 | Android/iOS default Debug와 opt-in fixture Debug marker scan을 분리했다. Release artifact 포함 여부는 주장하지 않는다. 통과 |
| 24 | Android 전용 실행 경로가 opt-in flag 없이 노출되는가 | Gradle source set, BuildConfig gate, intent route, JNI 선언·구현이 C04 runtime GPU fixture-test flag로 보호된다. Android AVD 실행 로그가 있다. 통과 |
| 25 | iOS route가 Objective-C++ 선언/구현 guard와 맞지 않는가 | Swift argument route, Objective-C header declaration, Objective-C++ implementation 및 Rust FFI macro 경계를 대조했다. iOS Simulator build/run 로그가 있다. 통과 |
| 26 | native report buffer나 오류 상태가 PASS처럼 보이는가 | Android/iOS adapter는 status와 fixture pass marker·scene 수·같은 session marker를 검사하고 실패 보고서를 화면/로그에 남긴다. 16 KiB FFI buffer를 사용한다. 통과 |
| 27 | Simulator 화면을 pixel parity나 하드웨어 GPU 증거로 과장하는가 | README와 리뷰 문서는 화면을 진단 요약으로 한정한다. surface readback, compositor parity, 실기기, Release 및 hardware GPU는 미검증이다. 부분 확인 |
| 28 | source hash가 검증한 Rust·platform 코드를 가리키지 않는가 | manifest의 각 source file SHA-256을 현재 working files와 대조했다. 불일치는 없고 manifest hash가 구현/runtime 검토와 일치한다. 통과 |
| 29 | 실패한 초기 실행·scanner 결과가 성공 근거로 혼합되는가 | 첫 Android launch 및 초기 marker scan 실패를 별도 보존하고 최종 cold launch·platform-specific scan과 분리했다. strict Clippy의 변경 밖 기존 lint도 숨기지 않았다. 통과 |
| 30 | 계획·내부 계약·공식 상태·로드맵·Tailnet 문서가 지원 범위를 다르게 말하는가 | `0.1.0`, 공식 `78/214`, C11.4/C11 미완료 및 제외 범위를 대조했다. Tailnet 경로 감사에서 과거 pass25·pass02 보고서 누락을 찾아 pass07 explicit map에 추가했다. README 내부 링크 65개 누락 0, local/Tailnet 181/181 HTTP·SHA 일치, 삭제 0을 확인했다. backup과 no-delete 규칙을 유지하고 GitHub Pages를 배포하지 않는다. 통과 |

## 남은 검증 경계

- `spinon-style-to-layout` strict Clippy는 변경 밖 기존 `named_line/implicit.rs:59`의 `unneeded_wildcard_pattern` 때문에 실패한다. 해당 lint 하나를 명시 제외한 scoped 실행은 통과했다.
- 이 검토는 GitHub CI 성공이나 PR 병합을 뜻하지 않는다. 현재 근거는 bounded runtime slice와 Android API 37 ARM64 AVD 및 iPhone 17 Pro/iOS 26.2 Simulator 실행이다.
- WPT 적합성, 실기기, Android hardware GPU, Release APK/IPA, iOS Metal surface pixel readback, compositor 이후 parity, 전체 CSS/C11.4 지원은 미검증이다.
