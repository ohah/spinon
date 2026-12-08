# C11.4 two-fit overflow 보정 fixture 복구

## 발견

main commit `48e0c2830ad97a17568d13107ef017d1a6f5dfcb`의 two-fit mixed test source가 다음 파일을 `include_str!` 및 `include_bytes!`로 포함한다.

- `spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/overflow-screenshot-correction.json`
- `spec/internal/evidence/c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/chrome157-two-fit-mixed-overflow-scene-86112.png`

두 파일은 현재 workspace에는 있지만 `origin/main`의 Git tree에 없었다. 따라서 fixture feature를 활성화한 `spinon-runtime --lib` test target은 선택한 test와 관계없이 Rust compile 단계에서 중단된다. 원본 오류는 [compiler log](../c11-4-one-fit-mixed-post-pr1407-current-source-runtime-2026-12-08/feature-gated-target-compile-missing-inputs.log)에 보존했다. 파일을 임시 snapshot에 복사하거나 placeholder로 대체하지 않았다.

## 복구 입력 검증

- correction metadata SHA-256: `05e72867fbf3846990a7a94e9f3ab49fcd2430a2d6de06e61e70fa712ee54f8a`
- corrected screenshot SHA-256: `8c76678875da46ddebc72ffeeb4aa3e12039a98a32921febfacd63f8f2bcd5c8`
- 화면 크기: `1280 × 900`; correction JSON의 선언 및 Rust test constant와 실제 PNG hash가 일치한다.
- 화면이 지정하는 입력은 scene `86112`, fit positions `[5,6]`, cap pair `["0px","0%"]`, minimum mask `0`, Grid frame `[0,0,40,220]`, payload overflow `30 CSS px`다.
- 원래 scene 73824 캡처는 삭제하거나 덮어쓰지 않는다. [사전 비교 README](../c11-4-root-html-repeated-text-row-span-two-fit-mixed-auto-minimum-precomparison-2026-11-14/README.md)에서 이전 캡처와 교정 캡처를 구분한다.

이 변경은 빠진 test input 두 개와 그 교정 근거의 문서 연결을 복구한다. 제품 Rust 구현은 변경하지 않는다. PR 병합 전에는 main-source RuntimeSession matrix가 통과했다고 주장하지 않는다.

## Candidate fixture 확인

`git checkout-index`로 main HEAD의 추적 파일만 만든 임시 snapshot에 제안된 JSON·PNG 두 파일만 추가했다. 별도 target directory에서 `cargo test --locked -p spinon-runtime --lib --features c11-4-grid-track-sizing-fixture-test parsed_root_html_two_fit_mixed_minimum_oracle_metadata_covers_all_92160_scenes -- --nocapture --test-threads=1`를 실행했다. selector 목록에서 정확히 1개 test가 확인됐고, candidate snapshot에서 `1 passed` (8.40초)였다. 이 test는 two-fit Chrome oracle의 92,160 scene 및 480 batch metadata와 correction JSON·PNG hash를 검증했다. **RuntimeSession layout matrix는 실행하지 않았다.** 원본 목록과 실행 출력은 각각 [selector 목록](./selector-list-candidate.log), [candidate test log](./candidate-metadata-fixture-test.log)에 있다.

## 검토 자료

- [fixture 입력 실패 관점 검토 20개](./fixture-input-review-20.md)
- [기준 source revision](./source-revision.json)
