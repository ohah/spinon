# C11.4 one-fit mixed fallback 지연 계산

## 범위

one-fit mixed-minimum 경로에서 phase replay가 target total과 final Taffy track에 맞는지 확인하기 전에 generic residual fallback을 계산하던 호출 순서를 조정했다. replay가 맞고 fixture trace capture가 꺼져 있으면 fallback 계산을 건너뛴다. replay가 맞지 않거나 fixture trace capture가 켜져 있으면 기존 fallback 계산을 수행한다.

반올림 산술, `Nearest` 허용치, fallback 채택 조건, fail-closed 동작, 공개 API 및 CSS 지원 계약은 바꾸지 않았다. 이 최적화는 C11.4/C11 완료 판정이 아니며 공식 구현 상태 `78/214`와 내부 계약 `0.1.0`을 유지한다.

## 기준 근거

[PR #1410 이후 현재 소스 재검증](../c11-4-one-fit-mixed-post-pr1410-current-source-runtime-2026-12-09/README.md)의 one-fit mixed matrix는 120,960/120,960 scene을 통과했지만 fixture 전용 residual-allocation 진단 192건을 남겼다. 진단은 모두 `Nearest`, `leftover=1`, 빈 후보, 같은 raw row vector였다. 기존 per-row 증가량은 `0.0104167px` 또는 `0.0104179px`여서 `0.01px` 허용치를 넘었다. 이 산술만으로 실제 선택 결과를 추론하지 않고, 구현의 replay 선택 조건과 호출 경계를 확인했다.

## 변경

- `one_fit_mixed_minimum`에서 replay와 최종 trace 일치 여부를 먼저 판정한다.
- replay가 맞고 fixture capture가 비활성인 경우 `FnOnce` fallback closure를 실행하지 않는다.
- replay가 맞지 않으면 fallback을 한 번 시도하고 기존 검증·선택 순서를 유지한다.
- fixture capture가 켜지면 replay 성공 여부와 관계없이 trace용 계산을 유지한다.
- 호출 횟수 테스트는 성공 replay, replay 불일치, capture 활성, fallback `None`의 경계를 확인한다.

## 실행 명령

```sh
CARGO_TARGET_DIR=/tmp/spinon-c114-pr1410-main-target-2026-12-09 \
  mise exec -- cargo test --locked -p spinon-runtime --lib \
    --features c11-4-grid-track-sizing-fixture-test \
    parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes \
    -- --nocapture --test-threads=1
```

도구 체인은 저장소의 `mise` 설정과 Cargo lockfile을 사용했다. 기본 test profile은 unoptimized+debuginfo이며, 기존 고정 fixture와 동일한 Chrome 157 observation을 사용했다.

## 검증 결과

| 검증 | 결과 |
|---|---|
| 선택 helper 기본 cfg 단위 테스트 | 4/4 통과 |
| 선택 helper fixture feature 단위 테스트 | 4/4 통과 |
| 기존 one-fit RuntimeSession 대표 장면 | 5/5 통과 |
| `cargo check --locked -p spinon-layout -p spinon-runtime` | 통과 |
| `cargo fmt --all -- --check` | 통과 |
| 변경 crate 기본·fixture scoped Clippy (`--no-deps --all-targets -D warnings`) | 통과 |
| 전체 dependency 포함 layout Clippy | 변경 밖 `spinon-text-layout/src/normalize.rs:285`의 `clippy::needless_bool` 경고로 실패. 해당 파일의 `origin/main` blob은 후보와 동일함 |
| one-fit mixed 120,960-scene RuntimeSession matrix | 120,960/120,960 scenes, 900/900 track lists, eligible automatic-minimum item 169,344건 · 1 passed, 0 failed, 755 filtered · 12,143.21초 |
| matrix fixture residual-allocation 진단 | 0건 (기준 matrix 192건) |
| Android/iOS 앱, GPU pixel readback, WPT, 실기기 및 전체 CSS Grid | 이 작업에서 실행하지 않음 |

전체 test stdout은 `spec/internal/evidence/c11-4-one-fit-mixed-fallback-lazy-runtime-2026-12-09/one-fit-mixed-matrix-candidate.log`에 보존했다.

계획·구현과 별도로 수행한 PR 변경분 검토: [`pr-diff-review-30.md`](pr-diff-review-30.md)

## 문서 미리보기 동기화

선택한 원본 manifest로 만든 RSPress 미리보기를 기존 Tailnet 서버에 반영했다. 대상 경로는 작업 관련 문서와 증거로 제한했다. 동기화 결과는 변경 37개, 동일 52개, 기존 파일 백업 9개이며, localhost와 Tailnet에서 각각 89개 경로의 HTTP 200 응답과 SHA-256 일치를 확인했다. 미리보기 서버는 재시작하지 않았고 GitHub Pages 배포도 실행하지 않았다.

Tailnet 문서 화면은 Agent Browser에서 확인했다. 데스크톱 및 390px 모바일 화면에서 로드맵 문서가 가로로 넘치지 않았고, 이 증거 페이지와 계획 페이지도 제목·본문·검토 문서 링크가 열리는 것을 확인했다. 화면 캡처는 같은 evidence 디렉터리의 `tailnet-roadmap-agent-browser-desktop.png` 및 `tailnet-roadmap-agent-browser-mobile.png`다.

저장소 전체 기본 RSPress 빌드는 이 작업 밖의 기존 dead link 때문에 실패한다. 이 작업의 새 경로는 선택 문서 빌드와 Tailnet 응답 확인을 통과했으며, 기존 전체 dead link를 이 변경의 통과로 간주하지 않는다.

## 판정 한계

이 변경으로 확인한 직접 효과는 replay가 유효한 경우 대체 fallback 계산과 fixture residual 진단을 생략하는 것이다. 독립 성능 benchmark를 수행하지 않았으므로 test elapsed time을 성능 비교로 해석하거나 시간·메모리 개선 수치로 일반화하지 않는다. 전체 CSS Grid·브라우저 적합성·모바일 GPU의 화면 결과는 확인하지 않았다.
