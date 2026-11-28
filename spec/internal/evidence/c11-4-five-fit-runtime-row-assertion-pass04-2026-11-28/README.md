# C11.4 five-fit current-source remediation pass04

## Full matrix on the shared-checkout source snapshot

- RuntimeSession full matrix: 12/12 chunks passed, 414,720 Chrome 157 scenes, 0 failures, 4,310.22 seconds, on shared-checkout HEAD `a4207f9ecac9010a86030fc7e4cd0188aef8153a`. See `full-matrix-current-row-units-pass01.log`, exit code 0, and `matrix-result-pass01.json`.
- The pre-run and final post-run closures match that execution's HEAD and 68 source/build inputs; they do not validate PR candidate HEAD `08b6873cea4c8ca99fb08d06cb9af08aa69f69c9`. See `current-source-manifest-pass04.json`, `source-hash-closure-prerun-pass01.json`, and `source-hash-closure-postrun-final-pass01.json`.

## Current-source focused results

- Layout fixture-focused tests: 80 passed, 0 failed (`layout-focused-pass02.log`, exit code 0).
- RuntimeSession last-row selector: 1 passed, 0 failed (`runtime-last-row-selector-pass02.log`, exit code 0).
- Adjacent RuntimeSession profiles: 6 passed, 0 failed, covering one-, three-, four-, five-, and six-fit row-span traces (`runtime-adjacent-profiles-row-span-trace-pass01.log`, exit code 0).
- Default `spinon-layout` package suite: 569 passed, 1 failed. The only failure is the unchanged C15 `host_document_collects_direct_text_and_inherited_spans_in_source_order` test (`layout-package-test-pass02.log`, exit code 101).
- Feature-scoped no-deps Clippy passed for `spinon-layout` and `spinon-runtime` (`layout-feature-clippy-pass01.log`, `runtime-feature-clippy-pass01.log`).
- `cargo fmt --all -- --check` and `git diff --check` passed (`format-check-pass02.log`, `diff-check-pass02.log`).
- The default/fixture artifact boundary passed; the default artifact has no fixture-only markers and the opt-in artifact has both expected markers (`artifact-boundary-verification.json`).
- Android API 37 ARM64 AVD and iPhone 17 Pro/iOS 26.2 Simulator passed an opt-in adjacent C11.4 `fit-content-spanning-wpt` scene smoke. It records layout-ready, expected frames, strict environment, and presentation-identity matches. The app harness does not expose this follow-up's five-fit mixed profile; these screenshots are not full-matrix or pixel-readback evidence. See [simulator evidence](simulator-smoke-pass01.md).
- 최종 구현 적대 검토는 **20 PASS / 0 PARTIAL / 0 BLOCKER**다. 행렬과 adjacent-profile 결과가 나오기 전의 중간 18 PASS/2 PARTIAL 판정은 [최종 재검토](implementation-review-final-20-pass04.md)로 닫았다. 이 20관점 구현 검토는 PR diff 필수 30관점 검토를 대신하지 않는다.

C11.4/C11 remain incomplete and the official count remains `78/214`.
