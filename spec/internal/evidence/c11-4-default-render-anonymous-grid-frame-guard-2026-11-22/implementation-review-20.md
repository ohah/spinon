# C11.4 익명 Grid text frame fallback 구현/runtime 적대 검토 20관점

범위는 C11.4 fixture feature가 기본 Root HTML text attach의 owner frame을 제거하던 결함과 수정 diff다. 각 관점은 서로 다른 lookup, feature, ownership, error, rendering 또는 검증 경계를 확인했다.

| # | 적대 관점 | 판정 | 확인 |
|---:|---|---|---|
| 1 | feature off에서 새 입력 이름이 미정의가 되거나 fixture 의존성이 새지 않는가 | PASS | feature off 빌드·회귀 test 1/1 |
| 2 | feature on만 켜면 기존 재현이 실제로 발생하는가 | PASS | 수정 전 동일 test에서 Node 17 missing-owner 실패 로그 |
| 3 | 직접 `text_layouts` owner가 main frame map에서 사라진 뒤에도 복구되는가 | PASS | attach의 첫 lookup 실패 후 detached map fallback, feature-on regression 1/1 |
| 4 | `text_flow_layouts` owner lookup도 동일하게 보호되는가 | PASS | 두 번째 owner lookup에 같은 fallback 추가, strict Clippy compile |
| 5 | detached map에 값이 있더라도 main `LayoutOutput.frames` 값이 우선되는가 | PASS | `.or_else` fallback 순서 source 확인 |
| 6 | 일반 render builder가 이전에 보던 detached frame을 다시 받게 되는가 | PASS | detach 및 builder 호출 순서를 변경하지 않음 |
| 7 | runtime 완료 snapshot의 frame collection 의미가 바뀌는가 | PASS | `runtime_frames`는 detach 전 산출, 코드 순서 유지 |
| 8 | C11.4 grid diagnostics item frame이 fallback 때문에 유실되는가 | PASS | 기존 detached map을 diagnostic 구성에 계속 사용 |
| 9 | 유효성 검사되지 않은 frame이 attach로 들어올 수 있는가 | PASS | map 생성 중 `valid_frame` 검사 유지 |
| 10 | map에 frame이 없을 때 오류가 조용히 숨겨지는가 | PASS | 동일 `root_html_default_render_owner_frame_missing` 오류 유지 |
| 11 | stale revision이 frame lookup fallback으로 통과하는가 | PASS | revision 검증이 lookup보다 먼저 수행됨 |
| 12 | duplicate text owner가 덮어써지는가 | PASS | 기존 duplicate-owner guard 유지 |
| 13 | owner frame을 detached map으로 복구할 때 NodeId 소유자 혼동이 있는가 | PASS | lookup key는 원래 paragraph owner/flow owner 사용 |
| 14 | C11.3.3+ C11.4 조합 호출부가 새 인자 없이 깨지는가 | PASS | 양 feature 동시 활성 회귀 test 1/1 및 compile |
| 15 | C11.4 fit-content calc 전용 attach 호출부가 누락됐는가 | PASS | 새 fallback 전달을 확인하고 feature-on strict Clippy에서 compile |
| 16 | C11.4 frame detach가 없을 때 fallback이 기본 동작을 바꾸는가 | PASS | feature off는 `None`, main frame lookup은 그대로 우선 |
| 17 | cyclic fit-content calc 전용 장면에서 실제 attach 결과까지 검증됐는가 | PARTIAL | scene-specific test 미실행; 호출부 compile만 확인 |
| 18 | 주변 anonymous Grid text rejection/geometry 검사가 깨지는가 | PASS | feature-on `anonymous_grid` 29/29 통과 |
| 19 | two-fit mixed-minimum runtime 대표 geometry/diagnostics가 유지되는가 | PASS | 대표 RuntimeSession test 1/1 통과 |
| 20 | 서식·lint·변경 공백이 누락됐는가 | PASS | all-targets strict Clippy, rustfmt, `git diff --check` 모두 종료 코드 0 |

## 판정 요약

`19 PASS / 1 PARTIAL / 0 BLOCKER`. 결함의 feature-off/on 차이를 실행해 재현했고, 동일 scene과 주변 anonymous-grid regression에서 수정 경로를 확인했다. Partial은 호출 입력이 다른 C11.4 cyclic fit-content calc scene의 실행 확인에 한정된다. full matrix, simulator, PR diff review/merge는 이 20관점에 포함하지 않았다.
