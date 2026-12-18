# C11.4 `minmax(calc() - …, max-content)` PR 변경 검토 pass01

**기준 커밋:** `280bd97c02c4b06ec24d175bc5fe9dc84fb55a84`  
**검토 대상 staged diff SHA-256:** `8b5e7b9d581fe6a76687d3882e924bd46e4aba61f427bfdf9384577c88d17faf`  
**검토 대상 파일:** 128개. 이 문서 자체는 순환 해시를 피하기 위해 위 diff 해시에서 제외한다.  
**구현 대상:** [pass04 source manifest](./implementation-source-manifest-pass04.json) · source tree SHA-256 `62326613a246f54d901cfbe3487ff2f5d2eacf9ae528d2ec0cb2fc557f27af33`.

| # | 공격 관점 | 판정과 근거 |
|---:|---|---|
| 1 | PR의 계획·구현 범위가 검토된 계획과 같은가 | 통과. 계획 SHA-256 `0f2a86ad7df6ad2e8abb29246f590b865220ed7967904dfd4368b582f6d5f738`와 pass02 계획 검토의 대상 hash가 같다. |
| 2 | 구현 검토가 PR의 현재 source tree를 가리키는가 | 통과. 26개 manifest 항목을 현재 파일 bytes로 다시 hash했고 pass04 집계 hash와 일치했다. |
| 3 | 브라우저 기준 fixture와 앱 fixture가 서로 달라지는가 | 통과. CSS fixture SHA-256은 기준 `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`와 일치하고 Android asset도 같은 입력이다. |
| 4 | PR에 C11.4의 다른 실험이나 C12.4 코드가 섞였는가 | 통과. staged 경로는 이 후보의 26개 source와 전용 계획·명세·근거 및 한 줄 로드맵 갱신으로 제한했다. |
| 5 | 시험이 기본 parsed Root HTML 경로를 우회하는가 | 통과. 주요 runtime 시험은 `RuntimeSession::new_runtime_gpu_with_root_html`로 HTML parsing부터 snapshot 생성까지 실행한다. |
| 6 | 열의 `calc(200% - 4px)`가 다른 상수도 허용하는가 | 통과. 열의 비율·길이·항 수를 computed AST와 layout projection 양쪽에서 정확히 검사한다. |
| 7 | 행의 `calc(200% - 2px)`가 열의 상수를 재사용하는가 | 통과. rows는 2px, columns는 4px을 각각 확인한다. |
| 8 | `calc(20px - 20%)`가 signed percentage로 보존되는가 | 통과. `Percentage(-0.2)`와 `LengthPx(20)` 형태 및 같은 10px basis 결과를 fixture와 테스트가 대조한다. |
| 9 | 항 추가·중첩식·NaN·무한대가 제한 profile을 우회하는가 | 통과. 승인 AST는 두 항의 exact pattern이며 수치의 finite 여부와 값도 검사한다. |
| 10 | calc minimum이 잘못된 Grid 축에 연결되는가 | 통과. `grid-template-columns`/`rows` property를 cascade부터 layout까지 전달하고 각 축 상수를 따로 검사한다. |
| 11 | CSS math가 다른 노드 또는 property의 `LayoutCalcId`를 재사용하는가 | 통과. node ID와 property binding 불일치 및 누락은 layout 단계에서 거부한다. |
| 12 | 중복 ID나 연결되지 않은 math registry 항목이 허용되는가 | 통과. projection 테스트가 ID 소유권·잘못된 대상·누락 경계를 검사한다. |
| 13 | 단일 track 외 repeat·area·다중 item이 profile에 들어오는가 | 통과. profile validator가 fixed shape만 인정하며 unsupported track topology는 오류로 끝난다. |
| 14 | root의 크기·gap·border·writing mode 차이가 허용되는가 | 통과. root/item/payload 스타일과 topology를 정확한 제한값에 고정한다. |
| 15 | minmax 최대값이 `max-content`가 아닌데 허용되는가 | 통과. calc minimum과 `max-content` maximum 조합만 대상이다. |
| 16 | 두 개 이상의 CSS Grid 계산 경로에서 계산 결과가 섞이는가 | 통과. 기본 Root HTML의 기존 cascade·projection·Taffy 경로를 사용하고 direct frame 대입을 하지 않는다. |
| 17 | Taffy의 cyclic calc 동작 변경이 일반 Grid에도 적용되는가 | 통과. 새 marker 기본값은 꺼져 있고 제한 profile에서만 설정된다. |
| 18 | cyclic percentage와 definite percentage의 sizing phase가 혼동되는가 | 통과. 8개 scene이 열·행과 cyclic·definite 조합을 분리해 final track/frame을 검사한다. |
| 19 | track 재사용 뒤 cyclic marker가 남아 다음 layout에 영향을 주는가 | 통과. initialization 경로에서 marker를 초기화하고 회귀 검토가 이를 확인했다. |
| 20 | `auto-repeat` helper가 축 property 전달 후 다른 profile을 허용하는가 | 통과. caller가 축을 전달하고 기본 bounded/intrinsic gate를 그대로 보존한다. |
| 21 | 일반 Grid 또는 기존 length-percentage 덧셈 경로가 바뀌는가 | 통과. opt-in marker와 Root HTML shape 검증 밖에서는 기존 Taffy 동작을 사용한다. |
| 22 | 범위 밖 값을 적용한 뒤 이전 성공 snapshot이 새 결과처럼 노출되는가 | 통과. 같은 RuntimeSession negative control이 실패 revision의 completed snapshot 부재를 검사한다. |
| 23 | 실패 뒤 CSS 복구가 이전 revision 결과를 재사용하는가 | 통과. 복구 뒤 새 revision key와 성공 snapshot을 확인한다. |
| 24 | layout 테스트가 trace 값만 보고 실제 frame을 놓치는가 | 통과. root·item·payload frame, computed/final track과 revision key를 함께 대조한다. |
| 25 | sidecar 개인 자료가 clean checkout의 기본 test feature를 깨뜨리는가 | 통과. sidecar 의존 CFT candidate-pair 검사를 별도 opt-in feature로 분리하고 기본 focused 경로와 positive control 근거를 기록했다. |
| 26 | Android fixture route가 production 기본 빌드에 포함되는가 | 통과. route와 asset은 fixture-test 빌드 flag에서만 추가되고 default route는 차단된다. |
| 27 | iOS fixture route가 flag 없이 실행되거나 asset 누락을 숨기는가 | 통과. compile flag별 경로와 fixture-disabled/asset-error 진단이 분리되어 있다. |
| 28 | Android/iOS 화면 기록이 pixel parity 또는 hardware GPU 결과로 과장되는가 | 부분. runtime 로그는 `layout=ready`, 26 boxes, draw status만 입증하며 캡처는 pixel readback이 아니다. Android AVD는 SwiftShader이고 문서가 한계를 명시한다. |
| 29 | broad suite·strict Clippy가 후보에서 실패했는데 완료로 표시되는가 | 부분. 여러 broad suite와 Clippy는 non-green이지만 선택한 baseline replay 결과와 미완료 상태를 STATUS·명세에 공개한다. 완료 checkbox와 `78/214`는 유지한다. |
| 30 | 원본 로그의 공백이 코드 whitespace 오류로 오인되거나 조용히 정규화되는가 | 부분. `git diff --check`는 원본 Gradle/Xcode 로그 및 Markdown hard-break의 trailing whitespace를 보고한다. 원본 실행 로그는 손대지 않았으며 이 경고는 제품 source 결함 판정과 분리한다. |

## 판정

**통과 27 / 부분 3 / 차단 0.** 차단 결함은 확인하지 않았다. 부분 항목은 구현 결함으로 숨기지 않고 PR 본문에 제한으로 적는다. 이 검토는 pass04 구현 검토 20관점과 별개이며, 전체 CSS Grid·WPT·실기기·hardware GPU·pixel parity 또는 non-green broad suite의 완료를 승인하지 않는다.
