# C11.4 `fit-content(calc())` 구현/runtime 적대적 검토 pass26

- **검토 기준:** pass26 현재 소스 manifest SHA-256 `a6831b7901278c11a4979ac997039dc68c18309afb6e2cb6b8fc01e3e4ff5fb3`
- **계획 기준:** `plan/c11-4-cyclic-fit-content-calc-root-html-runtime.md` SHA-256 `1e07b7e2839b5984b89186138434448956885ff87d99207a7a08a44ab94c5f1a`; pass07 계획 검토 20개가 이 hash를 대상으로 한다.
- **검토 범위:** pass25 이후 추가한 행/열 오류 property 진단 수정과 전체 제한 slice의 관문, 회귀, 플랫폼 경계. CSS 지원 범위는 바꾸지 않았다.
- **판정:** 구현/runtime 20개 관점에서 blocker는 찾지 못했다. PR diff 적대 검토는 별도 문서에서 한다.

| # | 공격 관점 | 검토·근거 | 판정 |
|---:|---|---|---|
| 1 | calc track이 열에만 있을 때 오류가 행으로 잘못 귀속되는가 | `calc_track_property`와 projection property helper가 열 우선으로 판정한다. 열 전용 회귀 테스트 및 기존 열 거부 경로를 확인했다. | 통과 |
| 2 | calc track이 행에만 있을 때 기존 열 하드코딩이 남아 있는가 | row scene의 Root HTML 밖 거부 test 기대값을 `grid-template-rows`로 바꾸고 RuntimeSession에서 실제 오류 property를 확인했다. `pass26-runtime-profile-negative.log`. | 통과 |
| 3 | calc가 없는 Grid를 calc 진단 대상으로 오인하는가 | projection helper가 두 축을 확인한 뒤 없으면 `None`을 반환한다. 같은 테스트가 이 경우를 확인한다. | 통과 |
| 4 | 두 축에 calc가 함께 있을 때 오류 property가 비결정적인가 | 진단은 열을 우선한다. 양 축 calc 회귀 assertion으로 우선순위를 고정했다. | 통과 |
| 5 | `fit-content(px)`나 percentage가 새 calc helper에 잘못 포함되는가 | helper는 `FitContent(Calc(_))`만 검사한다. 기존 `fit-content(calc())` 후보 테스트와 일반 track 검사를 확인했다. | 통과 |
| 6 | 미지원 layout mode에서 진단 수정이 지원 admission을 넓히는가 | 수정은 `LayoutError` property 문자열 선택만 바꾼다. `is_supported_calc_shape`와 mode 검사 코드는 그대로다. `pass26-layout-fit-content-calc.log`. | 통과 |
| 7 | unsupported row shape가 오류 전에 columns AST 검사에 가려지는가 | `validate_scene`은 shape를 검사하고 축별 `calc_track_property`를 사용한다. row-only 거부 runtime 회귀가 통과했다. | 통과 |
| 8 | content size 계산 실패가 열 calc로 잘못 표시되는가 | defensive `content_size` 오류 경로도 같은 axis helper를 사용한다. 이 경로는 admitted scene에서는 도달하지 않으며, 독립적인 fault injection은 하지 않았다. | 코드 경계 확인 |
| 9 | Calc ID 누락 시 행/열 property가 혼합되는가 | `validate_tracks`는 각 축에서 자체 ID·property를 확인한다. 누락 binding과 축 불일치 테스트가 기존 property를 보존한다. | 통과 |
| 10 | 다른 노드가 소유한 Calc 값이 통과하는가 | 노드 owner 검사는 진단 helper와 분리되어 있다. 기존 wrong-owner regression을 확인했다. | 통과 |
| 11 | `grid-template-rows`에 열 property binding을 재사용할 수 있는가 | layout AST property를 각 track axis에서 검증하며 row/column 양쪽 calc의 회귀가 포함되어 있다. | 통과 |
| 12 | 음수·중첩·비유한·추가 항이 이 제한 slice에서 허용되는가 | layout 9개 calc 테스트 및 cascade의 직접 두 항 검사를 pass26에서 실행했다. | 통과 |
| 13 | 고정 반대 축 24px·37px가 projection만 통과하는 이전 불일치가 되돌아오는가 | pass25에서 양 축을 20px로 제한한 테스트를 다시 실행했다. projection 3/3 및 layout 검증은 pass25 기록에 있고 최신 pass26도 4/4 통과했다. | 통과 |
| 14 | 지원 scene의 직접 content child·item 제약이 바뀌는가 | 1축 배치 직접 content child profile 테스트 5/5를 다시 확인했다. 이번 수정은 그 검사에 영향을 주지 않는다. | 통과 |
| 15 | cyclic column의 percentage basis/track geometry가 변하는가 | Chrome 158 고정 기대와 RuntimeSession geometry test 1/1을 실행했다. Android/iOS 앱 로그에서도 root/item/content frame이 기준과 같다. | 통과 |
| 16 | cyclic row의 축 오류 수정이 row sizing 결과를 바꾸는가 | RuntimeSession과 Android/iOS 앱 보고서에서 row cap `22px`, root/item/content frame `[20,40]`을 확인했다. | 통과 |
| 17 | definite column 및 작은 cap 경계가 회귀하는가 | 네 고정 scene 전체가 Android API 37 AVD와 iOS 26.2 Simulator에서 4/4 통과했다. `pass26-android-app.log`, `pass26-ios-app.log`. | 통과 |
| 18 | invalid revision 뒤 오래된 성공 snapshot이 새 성공처럼 노출되는가 | 같은 RuntimeSession에서 initial 1, invalid 2, recovery 3을 확인했고 네 scene을 다시 검증했다. 양 플랫폼 로그에 `same_runtime_session=1`이 있다. | 통과 |
| 19 | Android 기본 산출물에 fixture 코드가 섞이거나 opt-in 경로가 빠지는가 | Debug product APK marker 부재와 opt-in APK marker 존재를 별도 scan으로 확인하고 opt-in APK를 AVD에서 실행했다. 이는 Release APK 검증이 아니다. | 통과 |
| 20 | iOS 기본 산출물에 fixture 코드가 섞이거나 Simulator 실행이 누락되는가 | Debug product app marker 부재, opt-in app marker 존재, iPhone 17 Pro Simulator 4-scene 실행을 확인했다. Metal surface pixel readback은 하지 않았다. | 통과 |

## 실행 결과와 남은 경계

- pass26 focused 테스트: layout calc 9/9, 직접 content child profile 5/5, projection calc 4/4, 축 진단 1/1, cascade 1/1, RuntimeSession Chrome geometry 1/1, Root HTML 밖 거부 1/1, rustfmt와 diff check 통과. 로그는 `pass26-*.log`에 있다.
- Android 및 iOS Debug product/opt-in 앱 빌드가 통과했다. 기본 artifact에서 fixture marker가 빠지고 opt-in artifact에 존재하는 것을 각각 확인했다. 시뮬레이터 실행과 화면은 진단 요약이다.
- `spinon-layout`·`spinon-runtime` scoped Clippy가 통과했다. `spinon-style-to-layout` strict Clippy는 변경 밖 기존 `named_line/implicit.rs:59`의 `unneeded_wildcard_pattern`에서 실패했다. 해당 lint만 명령행에서 제외한 scoped Clippy는 통과했다. 코드는 수정하지 않았다.
- PR check rollup, 실기기, Release artifact, Android hardware GPU, iOS Metal pixel readback, compositor 이후 pixel parity, Spinon WPT 적합성 및 일반 CSS/Grid 전체 지원은 이 검토에서 주장하지 않는다.
- 최초 Android 스크린샷 시도는 이미 떠 있던 Activity로 intent가 전달되어 fixture route가 열리지 않았다. 그 실패 로그를 보존하고 `am start -S -W`로 cold launch한 뒤 marker·화면을 재수집했다. 최초 화면은 최종 증거로 사용하지 않는다.
