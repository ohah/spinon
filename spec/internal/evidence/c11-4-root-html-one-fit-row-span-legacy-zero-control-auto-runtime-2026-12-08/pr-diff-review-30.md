# PR #1407 변경분 실패 관점 검토

**검토 대상 범위:** `c6f8ce06a47bf2c0ac345ad884f3019300af2a30` (`main`)부터 `48d3312b7f0fd4a1b9ce921e4c74197d00102aa2`까지의 PR diff. 이 기록을 추가한 뒤 최종 diff에는 이 문서 파일 하나만 더해진다. 계획 검토 및 구현/runtime 검토와 별도다.

| # | 공격 관점 | 변경분·근거 대조 | 판정 |
|---:|---|---|---|
| 1 | 버그 수정이 one-fit 밖 기능까지 넓힌다 | 변경 predicate는 one-fit track list와 기존 repeated-text span profile 내부에만 연결한다. | 통과 |
| 2 | legacy 예외가 모든 fit position에 열린다 | Style projection은 authored position `[2]` 또는 `[3]`만 받고 Layout도 동일 위치를 검사한다. | 통과 |
| 3 | position 번호가 0-based로 비교된다 | 두 구현이 `enumerate() + 1`로 CSS position을 만들고 position 1 반례를 거부한다. | 통과 |
| 4 | three-row 예외가 six-row topology에 열린다 | Layout helper가 정확히 3 implicit rows를 요구하고 six-row all-zero/control-auto negative를 실행했다. | 통과 |
| 5 | position 4만 차단하고 5·6을 누락한다 | helper 단위 회귀가 4·5·6을 각각 확인하고 4,320 scene 행렬도 통과했다. | 통과 |
| 6 | fit 개수가 하나보다 많아도 legacy가 열린다 | six-member span list 및 정확히 한 `fit-content()` 확인을 유지한다. | 통과 |
| 7 | control-auto + mixed span mask가 허용된다 | 모든 span item이 exact zero일 때만 legacy predicate가 참이며 dedicated negative RuntimeSession test가 통과했다. | 통과 |
| 8 | control-auto + all-auto mask가 허용된다 | `auto` span minimum은 exact zero 비교를 실패하고 기존 automatic-minimum rejection도 통과했다. | 통과 |
| 9 | span minimum 값이 0으로 반올림된다 | Style·Layout 모두 typed `LengthPx(0.0)` / `Fixed(0.0)` equality를 사용한다. | 통과 |
| 10 | nonzero/intrinsic/calculated minimum이 legacy 예외로 분류된다 | nonzero, intrinsic 및 calculated 값은 typed exact equality 대상이 아니다. 기존 unsupported-minimum 회귀도 실행했다. | 통과 |
| 11 | control lookup 누락이 빈 전체 검사로 통과한다 | control 조회는 `is_some_and`로 닫고, Layout은 모든 item node를 `Option<Vec<_>>`로 수집한다. 누락-node unit test가 통과했다. | 통과 |
| 12 | Style projection만 수정해 direct `LayoutInput` 우회가 남는다 | Projection과 Layout admission 두 경계를 모두 수정했고 각 경계의 positive/negative 근거가 있다. | 통과 |
| 13 | admission은 제한되지만 frame normalization 경로는 더 넓다 | normalization 전에 같은 row/position/minimum profile helper를 다시 통과한다. 전체 1,920 frame/order/placement 행렬이 통과했다. | 통과 |
| 14 | legacy endpoint를 automatic-minimum candidate로 오인한다 | legacy predicate는 candidate 합집합에 들어가지 않고 control-zero 조건의 기존 후보만 유지한다. | 통과 |
| 15 | item lookup 중간 실패가 auto-minimum eligibility를 바꾼다 | legacy 검사는 control 다음 모든 semantic item에 대한 exact zero를 확인하며 기존 ownership/topology 검사가 유지된다. | 통과 |
| 16 | hidden item 처리로 topology 수가 달라진다 | 새 helper는 child 목록을 재구성하지 않고 기존 visible-child 목록과 span topology 판단을 사용한다. | 통과 |
| 17 | 잘못된 revision이 partial layout을 게시한다 | control-auto mixed 및 six-row 거부 테스트가 실패 상태, 예상 오류 property와 `completed=None`을 검사한다. | 통과 |
| 18 | 실패 후 같은 session을 재사용할 수 없다 | legacy rejection 후 valid revision recovery와 mixed-minimum rejection/recovery를 각각 실행했다. | 통과 |
| 19 | 기존 1,920 legacy matrix에서 대표 scene만 샘플링한다 | 고정 Chrome 157 관측 전체 scene의 frame/order/placement assertion을 실행하고 원본 log를 보존했다. | 통과 |
| 20 | adjacent automatic-minimum 경로가 회귀한다 | 2,880 paired scene 전체를 실행하고 one-fit mixed positive·rejection·recovery도 별도 확인했다. | 통과 |
| 21 | adjacent positions 4–6 path가 회귀한다 | six-row position 4–6 4,320 Chrome scene 전체를 실행했다. | 통과 |
| 22 | 새 fixture가 제품 runtime에 기본 포함된다 | 새 coverage는 기존 RuntimeSession test module에 있고 fixture-test feature 조합에서도 target compile을 확인했다. 공개 FFI·runtime adapter는 추가하지 않았다. | 통과 |
| 23 | crate/모듈 경계가 Rust 컨벤션을 벗어난다 | 새 `span/minimums.rs`는 one-fit minimum predicate 책임만 가진다. 이름·visibility·`foo.rs` 모듈 구조를 확인했다. | 통과 |
| 24 | 새 단위 테스트 fixture가 잘못된 반례를 만든다 | six-row fixture는 span item zero와 control auto를 각각 source transform하고 RuntimeSession에서 grid-auto-rows 거부를 확인한다. | 통과 |
| 25 | plan 승인 대상과 구현 계획이 다르다 | pass03 계획 review가 three-row/position 2·3 경계를 다루고 복구 계획 hash를 고정한다. | 통과 |
| 26 | 계획 검토표를 구현 검토표로 재사용한다 | 실행 근거의 구현/runtime 20관점 검토는 별도 파일이며 실제 코드·실행 행렬을 대조한다. | 통과 |
| 27 | 완료 수나 contract version이 범위보다 올라간다 | `STATUS`는 C11.4/C11 미완료, `78/214`, `0.1.0`을 유지하고 이 항목을 bounded regression repair로 기록한다. | 통과 |
| 28 | roadmap이 다른 기능이나 완료 상태를 설명한다 | 현재 칸반은 PR #1407 review 중으로 한정하고 동일한 three-row/positions 2·3 endpoint 및 잔여 범위를 적는다. | 통과 |
| 29 | Clippy baseline 실패를 수정 코드 성공으로 숨긴다 | default/fixture Clippy 로그는 분리했다. 수정 파일 밖 기존 `unneeded_wildcard_pattern` 및 fixture helper `too_many_arguments` 예외를 README에 명시했다. | 통과 |
| 30 | 플랫폼·WPT·전체 CSS 검증을 과장한다 | Android/iOS Rust target compile만 수행했다. exact app fixture route, simulator runtime, 120,960 mixed matrix, 전체 WPT, 실기기·GPU 표면 parity는 미실행으로 문서화했다. | 통과 |

**결론:** 구현 범위와 근거 자료 사이에서 새 지원 입력 누수는 확인하지 못했다. 이 PR은 기존 endpoint의 regression repair이며 C11.4 전체 또는 WPT 완료를 선언하지 않는다.
