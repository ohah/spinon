# one-fit row-span control-auto 회귀 수정 · 구현/runtime 실패 관점 검토

**검토 대상:** Style projection의 legacy admission, Layout direct admission·frame normalization, 추가 RuntimeSession 거부 회귀, 기존 one-fit 및 인접 minimum 행렬.

**기준:** `origin/main`의 `c6f8ce06a47bf2c0ac345ad884f3019300af2a30`와 고정 Chrome 157 fixture. 이 검토는 계획 문서의 사전 20관점 검토와 별도이며, PR 변경분 검토와도 별도다.

**검토 source 고정:** [source revision manifest](./source-revision.json), tracked source diff SHA-256 `dcf5f1eee39681d167e43913af9e086584e1e0fde4ad167a64b10aad2308475e`.

| # | 공격 관점 | 코드·실행 대조 | 판정 |
|---:|---|---|---|
| 1 | 새 예외가 신규 mixed-minimum 경로까지 바꾼다 | Legacy 판별은 별도 admission predicate다. 기존 candidate/profile 합집합에는 넣지 않았고, control `0`의 mixed-mask 계산은 그대로 둔다. | 통과 |
| 2 | authored fit 위치에서 0/1-based 오프바이원이 난다 | CSS 목록 인덱스를 `enumerate() + 1`로 만들고, 예외는 정확히 `[2]` 또는 `[3]`만 받는다. 1은 단위 테스트로 거부했다. | 통과 |
| 3 | 예외가 six-row topology에도 열린다 | Layout helper가 `positive_implicit_rows == 3`을 함께 요구한다. six-row position 4–6의 all-zero/control-auto RuntimeSession 반례가 거부됐다. | 통과 |
| 4 | 다른 fit 개수에서 one-fit 예외가 열린다 | 두 경계의 기존 one-fit track-list 검사와 Style의 `one_fit_row_track_list`가 유지된다. Fit 위치 slice가 길이 1인 경우만 legacy predicate로 전달된다. | 통과 |
| 5 | 빈 control이 아닌 첫 항목을 예외로 오인한다 | 기존 span topology가 첫 visible child의 빈 payload와 row/column 1–2 placement를 확인한다. 예외는 그 통과 뒤에만 평가된다. | 통과 |
| 6 | control의 `auto`가 아니라 유사한 길이 값이 통과한다 | Style은 computed `Auto`, Layout은 `LayoutDimension::Auto`와 정확히 비교한다. 임의 수치·계산값은 동등 취급하지 않는다. | 통과 |
| 7 | span item 하나라도 `auto`이면 legacy endpoint가 잘못 열린다 | Legacy predicate는 첫 control을 제외한 모든 item의 computed minimum이 정확히 `0px`인지 검사한다. control-auto + mixed/auto RuntimeSession 회귀가 거부됐다. | 통과 |
| 8 | 0이 아닌 최소값이 0으로 반올림된다 | 비교는 typed `LengthPx(0.0)` / `Fixed(0.0)` equality다. 1px, intrinsic, 계산식 값을 0으로 변환하지 않는다. | 통과 |
| 9 | Style map에서 node를 찾지 못하면 `all()`의 빈 성공으로 통과한다 | control 조회와 모든 span item 조회에 `is_some_and`를 사용해 누락을 거부한다. 기존 projection validation도 실패 폐쇄를 유지한다. | 통과 |
| 10 | Layout node 목록에서 일부 span node가 빠져도 통과한다 | 노드 수집이 `collect::<Option<Vec<_>>>()`로 각 ID를 확인한다. 누락 control/span 단위 대조가 거부됐다. | 통과 |
| 11 | Style과 Layout 경계가 서로 다른 입력을 받는다 | 각 경계에서 동일한 세 조건(3 implicit rows, fit position 2/3, control auto + 모든 span zero)을 독립 확인한다. 기존 1,920 전체 RuntimeSession 행렬이 연결 경계를 통과했다. | 통과 |
| 12 | Layout 직접 입력이 projection을 우회한다 | `validate_root_html_fit_content_auto_rows_contract`가 공통 helper에 topology와 fit 위치를 전달한다. direct Layout 단위 테스트가 4–6 및 position 1 누수를 막는다. | 통과 |
| 13 | frame normalization에서 더 넓은 입력을 별도로 허용한다 | normalization 진입 전 동일 helper를 다시 통과시킨다. row trace 및 expected row count 검사도 유지한다. 기존 1,920 장면의 frame/order assertion이 모두 통과했다. | 통과 |
| 14 | legacy 입력이 automatic-minimum candidate로 분류된다 | auto-minimum 후보는 기존 auto span 또는 control-zero mixed-mask predicate만 사용한다. control-auto all-zero는 어느 후보에도 합쳐지지 않는다. | 통과 |
| 15 | visible/hidden child 차이가 topology를 바꾼다 | 기존 `visible_children` 기반 topology와 node ownership 검사가 유지된다. 새 helper가 hidden node 집합이나 child 목록을 재구성하지 않는다. | 통과 |
| 16 | 거부 중 partial snapshot이 게시된다 | mixed/control-auto negative는 `completed.is_none()`과 `grid-auto-rows` 거부를 확인한다. invalid revision 이후 같은 session 복구 테스트도 통과했다. | 통과 |
| 17 | six-row position 4만 막고 5·6은 놓친다 | 범위 단위 테스트가 fit position 4, 5, 6을 각각 검사하고, 4,320 장면 전체 position 4–6 회귀도 통과했다. | 통과 |
| 18 | 기존 one-fit positions 2·3 matrix의 일부만 실행된다 | 고정 Chrome 157의 1,920개 scene 전체 geometry/order/placement 대조를 실행했다. 일부 장면을 전체 분모로 대체하지 않았다. | 통과 |
| 19 | 인접 auto/mixed minimum 기능이 회귀한다 | 2,880 automatic-minimum 장면, mixed positive·unsupported/atomic rejection·same-session recovery와 control-auto mixed negative를 별도로 실행했다. | 통과 |
| 20 | 결과를 일반 CSS/WPT/플랫폼 지원으로 과장한다 | 120,960 mixed matrix와 WPT runner는 이번에 실행하지 않았다. 이 수정은 bounded RuntimeSession 회귀이며 C11.4/C11·공개 CSS 완료 판정은 유지하지 않는다. | 통과 |

**결론:** 발견된 예외 확장 위험은 three-row/position 2–3로 제한했고, Style projection·Layout admission 양쪽을 같은 경계로 고정했다. 확인하지 않은 120,960 mixed matrix, 전체 WPT, 실기기 및 GPU 표면 동등성은 완료 근거에 포함하지 않는다.
