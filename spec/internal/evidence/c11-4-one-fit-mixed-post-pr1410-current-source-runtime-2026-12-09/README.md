# C11.4 one-fit mixed minimum 현재 소스 재검증 · 2026-12-09

## 판정

PR #1410이 병합된 현재 `main`에서 기존 one-fit mixed-minimum RuntimeSession 전체 행렬과 계획된 회귀·거부·복구 선택자를 다시 실행했다. 전체 행렬은 120,960/120,960 scene, 900/900 track-list batch, eligible automatic-minimum item occurrence 169,344건으로 통과했다. 별도 선택자 9개도 각기 단일 test 사전 선택 확인 후 통과했다.

이 작업에서는 제품 코드를 변경하지 않았다. 결과는 기본 Root HTML RuntimeSession 경로의 Rust fixture 검증이다. C11.4/C11 완료, 모바일 앱 실행, GPU surface pixel, WPT 적합성 또는 전체 CSS Grid 지원을 뜻하지 않는다.

## 고정한 소스와 입력

- `HEAD`와 `origin/main`: `b2315773b5bf8ecd288fda0ec48a740c76ebc64a` (PR #1410 병합 commit).
- 소스 tree: `fe7ba7859936b5df2ba289cf51f256a4978f840b`. index도 HEAD tree와 같았다. 사용자 변경이 있는 working tree에서 추적된 index 파일만 `/tmp/spinon-c114-pr1410-main-source-2026-12-09`로 분리했고, 작업 중인 파일과 untracked fixture를 snapshot에 복사하지 않았다.
- fixture snapshot에서 확인한 SHA-256:
  - one-fit mixed Chrome 157 observation: `1f2d46320fea6c530261f6ee041988cd9d567d87437c0a40040447f2f5c5abc7`
  - two-fit overflow correction JSON: `05e72867fbf3846990a7a94e9f3ab49fcd2430a2d6de06e61e70fa712ee54f8a`
  - two-fit corrected screenshot: `8c76678875da46ddebc72ffeeb4aa3e12039a98a32921febfacd63f8e2bcd5c8`
- 실행 호스트는 macOS 26.5.1, arm64다. Rust `1.100.0 (0ef1bc386 2026-11-09)`, Cargo `1.100.0 (3acc79c0c 2026-11-05)`를 사용했다.
- Cargo는 기본 `test` 프로필(`unoptimized + debuginfo`)이었다. `CARGO_TARGET_DIR=/tmp/spinon-c114-pr1410-main-target-2026-12-09`로 소스 snapshot 밖의 별도 build cache를 사용했다.

## 전체 mixed matrix

`preflight-list.log`에서 정확히 한 test가 선택됨을 확인한 다음 아래 필터를 실행했다.

```sh
cargo test --locked -p spinon-runtime --lib \
  --features c11-4-grid-track-sizing-fixture-test \
  parsed_root_html_one_fit_row_span_itemwise_mixed_minimum_matches_all_120960_chrome_scenes \
  -- --nocapture --test-threads=1
```

결과는 `matrix-120960.log`에 있다. 로그의 최종 요약은 120,960 RuntimeSession scene, 900 track list, eligible automatic-minimum item occurrence 169,344, `1 passed`, 실행 12,170.32초다.

## 별도 회귀·거부·복구

각 필터는 별도의 `preflight-<selector>.log`에서 정확히 `1 test, 0 benchmarks`인지 확인한 뒤 같은 selector를 별도의 `run-<selector>.log`로 실행했다. 각 run은 `1 passed; 0 failed`다.

| 확인 항목 | 결과 | 시간 |
| --- | ---: | ---: |
| 기존 one-fit legacy 1,920 scene | 통과 | 96.22초 |
| one-fit automatic-minimum 2,880 baseline/candidate 쌍 (5,760 scene) | 통과 | 292.57초 |
| six-row position 4–6, 4,320 scene | 통과 | 260.61초 |
| control-auto와 mixed span minimum 거부 | 통과 | 0.32초 |
| six-row all-zero/control-auto 거부 유지 | 통과 | 0.65초 |
| legacy same-session recovery | 통과 | 0.21초 |
| mixed atomic rejection 후 same-session recovery | 통과 | 0.42초 |
| unsupported minimum 및 position 4 거부 | 통과 | 0.45초 |
| item별 mixed-minimum positive control | 통과 | 0.07초 |

각 사전 선택 결과와 실행 전문은 이 디렉터리에 보존했다. `SHA256SUMS.txt`는 로그의 무결성 확인용이다.

## 반복 관측된 진단

전체 matrix 로그에서 `C11.4 residual allocation unavailable` 진단이 192회 나왔다. 192줄의 내용은 모두 동일하다: `mode=Nearest`, `leftover=1`, `candidates=[]`, `raw_rows=[10.0, 3.3333333, 33.333332, 3.3333333]`. fixture 전용 진단 분기에서 row-level residual allocation이 `None`을 반환하는 경우에 출력된다. 이 실행의 test assertion은 통과했지만, 반복 진단의 발생 경로와 최종 fallback 영향은 이 재검증으로 판정하지 않았다. 이를 숨기거나 정상화된 것으로 간주하지 않고 후속 분석 대상으로 남긴다.

## 검증 범위

- 검증한 것: 고정 Chrome 157 observation에 대한 기본 Rust RuntimeSession full matrix, 지정된 legacy/adjacent/rejection/recovery 회귀.
- 검증하지 않은 것: Android/iOS app route, GPU surface 또는 drawable pixel readback, 실기기, hardware GPU, WPT pass 판정, CSS Grid 전체 적합성, 전체 workspace lint/test.
- C11.4/C11은 미완료다. 공식 완료 수 `78/214`와 internal contract `0.1.0`은 바꾸지 않는다.
