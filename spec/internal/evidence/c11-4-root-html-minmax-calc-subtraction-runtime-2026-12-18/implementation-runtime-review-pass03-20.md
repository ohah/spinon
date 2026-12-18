# C11.4 `minmax(calc())` 뺄셈 구현·runtime 적대 검토 pass03

**검토 대상:** 계획 SHA-256 `0f2a86ad7df6ad2e8abb29246f590b865220ed7967904dfd4368b582f6d5f738` · source tree SHA-256 `5b069c656b56ec3de2747c80130a96067c70242883f780706051d37ab4c5e0a5` · [pass03 결과](./pass03-results.json)

| # | 실패 관점 | 판정과 근거 |
|---:|---|---|
| 1 | 구현한 범위가 검토된 계획과 달라지는가 | **통과.** 계획 hash와 8 scene 입력 hash를 다시 확인했다. 계획 범위 밖의 CSS/Grid 계약은 추가하지 않았다. |
| 2 | 검토 대상 source가 고정 manifest와 달라지는가 | **통과.** 26개 source 파일 각각의 bytes/hash와 집계 tree hash가 pass02 manifest와 일치한다. |
| 3 | Chrome oracle와 앱 fixture가 다른 HTML을 실행하는가 | **통과.** Android/iOS opt-in asset은 모두 2,831 bytes이며 pinned SHA-256이 `bad5be…b2fdf`와 일치한다. |
| 4 | CSS 파싱이 뺄셈을 다른 typed AST로 바꾸는가 | **통과.** 열·행 `% - px`와 `px - %` canonical AST가 cascade focused 2/2 및 기존 pass02 cascade 행렬과 일치한다. |
| 5 | 열·행 상수 또는 Grid property가 뒤섞이는가 | **통과.** 각 axis별 상수를 검사하고 인접 상수·wrong-axis negative control을 거부한다. |
| 6 | `LayoutCalcId`가 다른 owner나 property에 결합되는가 | **통과.** projection/layout validator가 node 및 `grid-template-columns`/`grid-template-rows` 소유권을 다시 검사한다. |
| 7 | 계산 결과가 10px basis의 독립 기대값과 다른가 | **통과.** projection 및 layout focused tests와 8-scene RuntimeSession 검증에서 16px·18px track 기대값을 확인한다. |
| 8 | cyclic percentage와 definite percentage basis를 같은 경로로 처리하는가 | **통과.** 고정 8 scene이 열·행 각각의 cyclic/definite 조건을 구분한다. |
| 9 | `max-content` 최소값 보정으로 used track floor가 사라지는가 | **통과.** 최종 track 및 item/payload geometry를 Chrome oracle와 focused layout/runtime 테스트에서 대조했다. |
| 10 | 임의 calc 값이나 calc maximum이 허용되는가 | **통과.** 이웃 상수·계수, wrong-axis 상수, 추가 표현과 calc maximum을 cascade/projection/layout에서 거부한다. |
| 11 | 단일-track profile 밖의 Grid topology가 새 admission을 얻는가 | **통과.** multi-track·repeat·area·추가 item·text·중첩 Grid와 다른 basis는 후보 범위에서 계속 거부한다. |
| 12 | opt-in Taffy hook이 일반 컨테이너에 영향을 주는가 | **통과.** hook 기본값은 꺼져 있고 검증된 Root HTML profile에서만 켠다. |
| 13 | 실패한 revision에서 이전 snapshot을 새 성공처럼 재사용하는가 | **통과.** 동일 RuntimeSession의 accepted→rejected→recovered 시퀀스 2/2에서 실패 snapshot 비게시와 새 revision 복구를 확인했다. |
| 14 | CFT sidecar가 기본 test feature에서 다시 요구되는가 | **통과.** sidecar 없는 RuntimeSession focused tests 2/2와 sidecar 제공 positive control 40/40을 유지했다. |
| 15 | Android 기본 artifact에 fixture 자산/adapter가 포함되는가 | **통과.** 기본 APK에는 fixture asset이 없고 강제 route는 `fixture-disabled`다. opt-in APK는 asset hash를 포함한다. |
| 16 | Android opt-in route가 실제 runtime을 거쳐 draw하는가 | **통과.** API 37 ARM64 AVD에서 source hash가 맞는 26 boxes 문서가 `layout=ready`, draw `status=0`으로 실행됐다. backend는 ANGLE/Vulkan SwiftShader다. |
| 17 | iOS 기본 artifact가 fixture를 싣거나 route를 실행하는가 | **통과.** iOS 26.2 Simulator 기본 executable에서 fixture asset/marker가 없고 강제 route는 `fixture-disabled`다. |
| 18 | iOS opt-in route가 Metal draw/present까지 도달하는가 | **통과.** iPhone 17 Pro Simulator에서 같은 2,831-byte fixture가 `layout=ready`, 26 boxes, Metal draw `status=0`으로 실행됐다. |
| 19 | 화면 캡처를 geometry 또는 pixel parity 증거로 과장하는가 | **통과.** Android/iOS 캡처는 화면 표시만 보여 준다. per-scene geometry는 Chrome/Rust 근거, pixel readback/parity는 미확인으로 구분했다. |
| 20 | 전체 suite와 lint의 non-green 상태를 숨기고 완료 처리하는가 | **부분.** pass02 broad suite에서 관측된 실패는 기준 커밋에서 동일하게 재현됐지만 suite와 strict Clippy는 non-green이다. 이번 pass03는 focused tests와 native route만 재실행했으며 WPT·실기기·hardware GPU·Release artifact는 검증하지 않았다. |

## 판정

**PASS 19 / PARTIAL 1 / BLOCKER 0.** 제한 slice의 focused test와 Android/iOS opt-in route, 기본/opt-in fixture 경계를 확인했다. broad suite와 strict Clippy가 non-green이므로 이 기록으로 C11.4/C11 또는 이 slice의 공식 완료를 표시하지 않는다. 공식 완료 수 `78/214`와 내부 계약 `0.1.0`을 유지한다.
