# C11.4 `minmax(calc())` 뺄셈 구현·runtime 검토 pass04

**계획 SHA-256:** `0f2a86ad7df6ad2e8abb29246f590b865220ed7967904dfd4368b582f6d5f738`  
**source tree SHA-256:** `62326613a246f54d901cfbe3487ff2f5d2eacf9ae528d2ec0cb2fc557f27af33`  
**고정 실행 결과:** [pass03 receipt](./pass03-results.json) · [source manifest](./implementation-source-manifest-pass04.json)

이번 검토는 pass03 이후 변경된 Taffy Rust 주석 4곳과, 그 주석이 설명하는 같은 source tree의 구현을 대상으로 한다. 변경은 주석 언어만 고쳤으므로 native 실행 결과는 pass03 receipt에 연결하며 테스트를 다시 실행하지 않았다.

| # | 실패 관점 | 판정과 근거 |
|---:|---|---|
| 1 | 구현 검토가 수정 전 source hash를 승인하는가 | **통과.** pass04 manifest는 26개 source의 현재 bytes/hash를 새 집계 hash에 고정했다. |
| 2 | 한글 주석 수정이 동작 코드도 바꾸는가 | **통과.** pass03 manifest 대비 변경 파일은 Taffy `grid_track.rs`, `style/grid.rs` 두 개뿐이며 네 변경은 `///` 문장이다. |
| 3 | `GridContainerStyle` 기본값이 일반 사용처 동작을 바꾸는가 | **통과.** 새 hook 기본값은 `false`이며 기존 구현체는 opt-in하지 않는다. |
| 4 | Root HTML profile 검증 전에 hook이 켜지는가 | **통과.** Root HTML shape 및 허용 축별 최대값 검사가 만족될 때만 compact style 값이 설정된다. |
| 5 | 지원하지 않는 track까지 cyclic marker가 퍼지는가 | **통과.** marker는 해당 grid 계산의 track에만 적용되고 track은 percentage minimum 조건을 다시 검사한다. |
| 6 | track 재사용 뒤 이전 marker가 남는가 | **통과.** track 초기화 경로가 marker를 false로 되돌린다. |
| 7 | 특정 axis 상수가 다른 axis로 허용되는가 | **통과.** cascade, projection, layout validator가 열 4px·행 2px 상수와 signed 20px/−20% 식을 따로 검사한다. |
| 8 | 잘못된 AST term 순서·항 수가 허용되는가 | **통과.** 각 canonical AST는 정확히 두 항이며 다른 term count와 이웃 상수는 거부 경계에 있다. |
| 9 | NaN·무한 값이 profile 검사를 우회하는가 | **통과.** 허용 숫자마다 finite 검사 후 정확한 계수·상수를 비교한다. |
| 10 | `LayoutCalcId`가 엉뚱한 node/property에 귀속되는가 | **통과.** projection 결과가 node ID와 columns/rows property 소유자를 함께 저장하고 검증한다. |
| 11 | calc maximum 또는 max-content 이외 최대 함수가 추가 허용되는가 | **통과.** 제한 profile은 calc 최소값과 `max-content` 최대값만 인정한다. |
| 12 | 일반 Grid의 cyclic calc 동작이 바뀌는가 | **통과.** 새 Taffy hook 기본값은 꺼져 있고 일반 Root HTML shape 검사 밖에서는 설정되지 않는다. |
| 13 | cyclic 축과 definite 축이 같은 intrinsic 계산으로 합쳐지는가 | **통과.** 고정 8 scene이 두 axis 각각의 cyclic/definite 조건을 분리하며 pass03 RuntimeSession 결과에 연결된다. |
| 14 | intrinsic 단계에서 calc의 절대 항 처리 주장이 코드와 다른가 | **통과.** opt-in marker가 켜지고 cyclic basis가 없을 때만 최소값을 auto로 처리한다. 해당 허용 범위는 8 scene oracle·focused test로 제한된다. |
| 15 | 실패한 인접 calc 뒤 오래된 snapshot이 새 성공으로 보이는가 | **통과.** 같은 RuntimeSession negative control에서 실패 revision의 completed snapshot 부재와 새 revision 복구를 확인했다. |
| 16 | CSS 파서 시험이 실제 Root HTML 기본 경로를 건너뛰는가 | **통과.** fixture는 `RuntimeSession::new_runtime_gpu_with_root_html`에서 parsed HTML부터 layout snapshot까지 실행한다. |
| 17 | CFT private sidecar가 기본 feature test 의존성으로 되돌아오는가 | **통과.** sidecar 비교는 별도 opt-in Cargo feature로 분리되고 pass03 positive control을 보존한다. |
| 18 | Android/iOS fixture route가 기본 artifact에 들어가는가 | **통과.** 두 플랫폼 모두 opt-in flag가 없으면 route가 `fixture-disabled`이고 pass03 기본 artifact에는 asset/adapter가 없음을 확인했다. |
| 19 | native 화면 캡처가 scene 기하·pixel parity 증거로 확대 해석되는가 | **통과.** 앱 로그는 문서 수준 `layout=ready`/draw를 뜻하고 scene geometry는 Chrome/Rust tests, pixel readback은 미검증으로 기록한다. |
| 20 | broad suite·Clippy의 기준 실패를 기능 완료로 숨기는가 | **부분.** pass02 broad suite와 strict Clippy는 baseline과 같은 실패를 포함해 non-green이다. pass03 focused/native 결과는 이를 전체 green으로 바꾸지 않으며 이 제한 후보는 미완료다. |

## 판정

**PASS 19 / PARTIAL 1 / BLOCKER 0.** 주석 수정은 동작을 바꾸지 않는다. 이 검토는 제한 profile과 pass03 실행 경계만 다루며 전체 CSS Grid/C11.4 완료, WPT 적합성, 실기기, hardware GPU, Release artifact 또는 pixel parity를 승인하지 않는다. 공식 완료 `78/214`, 내부 계약 `0.1.0`을 유지한다.
