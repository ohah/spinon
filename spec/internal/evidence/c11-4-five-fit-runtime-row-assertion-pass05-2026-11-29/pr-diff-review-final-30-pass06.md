# PR #1391 adversarial diff review — final code candidate

Reviewed commit: 534d4f0a7ef4e7ca4c352a8997e1deb77addcdeb
Base commit: 31f30bbf63ab6852e4a368519a822e66a137ae69
Candidate source tree: /private/tmp/spinon-c11-4-exact-candidate-pass05

Three reviewers completed ten distinct read-only perspectives each. They did not run code tests or builds or make source/PR edits. One reviewer used Agent Browser to load the two existing screenshot links; this checked image loading only, not product geometry. At review time the latest full matrix was pass05 on 3f231; subsequent pass06 evidence and documentation sync are tracked below.

## Perspectives 01–10

1. PASS — LayoutUnit boundary and adjacent f32 rounding. The recorded remediation tests cover the 32768px boundary and adjacent representable values; focused LayoutUnit tests were 4/4.
2. PASS — Sum preservation and conversion overflow. The 2^56px plus 1/64px case preserves the residual unit; out-of-range conversion, i64 sum, and prefix overflow are rejected.
3. PASS — Residual distribution capacity. Residual units beyond eligible candidates fail closed and per-row increments use checked arithmetic.
4. PASS — Tie-mode last-row selector. Product selection uses a half-open row range. The test predicate start + span > final row index is equivalent for positive spans to the previous inclusive-end expression.
5. PASS — Fit-content cap ordering and tested fractional boundary. The bounded profile enforces supported row count and ascending cap position; the saved RuntimeSession sweep reports 8/8 Ready.
6. PASS — Span replay and residual restoration. Checked span totals and fallback restoration reject inconsistent lengths, sums, and unfulfilled residuals.
7. PASS — Invalid profile and placement rejection. Unsupported calc cap and out-of-range span placement do not enter the supported normalization result.
8. PASS — Frame update atomicity. Adjustments are validated before frames are updated; an error returns without publishing a partial LayoutOutput.
9. PARTIAL — Fixture diagnostics compile boundary. Test-only and fixture-only cfg gates are present, but this review did not compare default and fixture build artifacts.
10. PARTIAL at review time; RESOLVED by pass06 — The 414,720-scene matrix had previously run on 3f231 rather than the final code commit. The exact 534d4f0 candidate subsequently passed all 12 chunks; see matrix-result-pass06.json.

## Perspectives 11–20

11. PASS — The line_names test initializers use struct update syntax; the saved feature test log records 3/3.
12. PARTIAL — All-target Clippy still exits 101 on two unchanged UA test too_many_arguments findings. The PR body records this result and does not claim an all-target Clippy pass.
13. PARTIAL — The single C15 host_document ordering test fails on the candidate and on the isolated exact origin/main baseline. The baseline is a single-test comparison, not a claim that the full main suite passes.
14. PARTIAL at review time; RESOLVED by pass06 — The full matrix was not yet run on final code during review. Pass06 records 12/12 chunks and zero failures on 534d4f0.
15. PARTIAL at review time; RESOLVED by pass06 — The historical manifest covered the 3f231 matrix tree. A complete tracked-file comparison now checks the candidate against 534d4f0: 50,244 entries, zero missing, with only the unrelated Android gradlew.bat line-ending mismatch.
16. PARTIAL — Chrome fixture HTML and RuntimeSession-generated HTML are not byte-identical. The compared computed track list, alignment, minimum styles, item payload geometry, frames, and text line observations are bounded to those fields.
17. PASS — LayoutUnit conversion rejects non-finite and out-of-range values and uses checked floor and sum operations.
18. PASS — Residual allocation rejects insufficient candidates and inconsistent fallback totals; the documented fallback order is not presented as an observed Blink rule.
19. PASS — Profile admission is bounded and fail-closed for unsupported track lists, placements, and styles.
20. PASS — sha2 is a dev dependency and fixture capture APIs are behind the opt-in test feature; no public product diagnostic API was added.

## Perspectives 21–30

21. PARTIAL at review time; RESOLVED by pass06 — The earlier 12/12 matrix was from 3f231. Pass06 reran the complete matrix on 534d4f0.
22. PARTIAL at review time; RESOLVED by pass06 — The historical snapshot manifest was for 3f231. The pass06 tracked-file validation uses the exact 534d4f0 commit and tree.
23. PASS — Test registration, Chrome oracle identity, scene count, and Rust/Cargo toolchain are explicit. The test is a focused RuntimeSession matrix, not the entire runtime suite, live Chrome, or GitHub CI.
24. PASS — NaN, infinity, negative values, non-representable dimensions, and accumulation overflow are rejected by bounded numeric tests.
25. PASS — Inconsistent residual restoration and impossible auto-row stretch states return failure rather than a partial result.
26. PARTIAL — Calc fit-content remains unsupported on this bounded path and was not exercised as a RuntimeSession input. General CSS admission is outside this PR.
27. PARTIAL — All-target Clippy exits 101 only on the two unchanged UA test findings; this command is not reported as passing.
28. PASS — The C15 baseline fixes exact origin/main SHA 31f30bbf and reproduces the same UnsupportedTextParagraph assertion in one isolated test.
29. PASS — Agent Browser loaded both PR simulator images. Their source evidence is adjacent scene smoke, not the five-fit matrix or pixel parity; the raw links depend on the branch remaining available.
30. PARTIAL at review time; RESOLVED by documentation sync — STATUS and public roadmap were still at pass04. Pass06 evidence and the 78/214 incomplete status are now recorded in both documents.

## Agent Browser screenshot check and session cleanup

The reviewer loaded the Android and iOS simulator screenshots with Agent Browser; the images were 1080×2400 and 1206×2622. This confirms that the links loaded, not five-fit behavior or pixel parity. Afterward, the reviewer intended to close its isolated session but invoked the broad `close --all` command, unintentionally closing four pre-existing local Agent Browser sessions. This was an operational review error unrelated to the product check. The parent made no further browser session or process changes.

## Consolidated result and limits

The 30 perspectives found no blocker and no newly reproduced supported-input counterexample. At initial review, classifications were 18 PASS, 12 PARTIAL, 0 BLOCKER. Pass06 evidence and the status/roadmap sync resolve the three final-matrix, two snapshot-provenance, and one documentation-sync partials. Updated classification: 24 PASS, 6 PARTIAL, 0 BLOCKER.

Remaining limits are the unchanged UA Clippy findings, the single C15 failure reproduced on main, the bounded Chrome/RuntimeSession input difference, the intentionally unsupported calc profile, and the absence of a default-versus-fixture artifact comparison.
Pass06 matrix: 12/12 chunks, 414,720 scenes, 0 failures, 0 ignored, 3962.81 seconds on exact code commit 534d4f0. A separate failure-atomicity and same-session recovery test passed 1/1. GitHub reports no checks for this PR.
