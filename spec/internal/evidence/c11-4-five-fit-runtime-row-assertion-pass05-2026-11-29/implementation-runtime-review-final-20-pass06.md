# C11.4 five-fit implementation/runtime review — 20 perspectives

Reviewed code commit: 534d4f0a7ef4e7ca4c352a8997e1deb77addcdeb
Candidate source tree: /private/tmp/spinon-c11-4-exact-candidate-pass05

Two reviewers completed ten distinct implementation/runtime failure perspectives each. Static review did not run tests or builds. Final runtime evidence comes from the separately recorded pass06 matrix and focused rejection/recovery test.

## Perspectives 01–10

1. PASS — Runtime environment and layout revision are checked before consuming completed snapshots.
2. PASS — RuntimeSession computed grid-auto-rows, alignment, and each item's min-height are compared with the fixed oracle scene.
3. PASS — Final row normalization units are compared with Chrome's quantized row values. The complete 414,720-scene pass06 matrix ran on this code commit.
4. PASS — Item and payload frames, text line count and geometry, and span row totals are checked per scene; all matrix chunks pass.
5. PASS — Automatic-minimum eligibility follows each item's mask and payload content floor; aggregate floor shortfall is asserted to be zero for the eligible cohort.
6. PASS — Start/stretch pairs require non-auto tracks to remain unchanged and the auto tail to satisfy the bounded grid-height total.
7. PASS — The focused pass06 rejection/recovery test confirmed atomic failure with no completed snapshot and same-session recovery to Ready with a completed snapshot.
8. PASS — The saved 10.0001–10.015px RuntimeSession cap sweep is 8/8 Ready; rejected min-height and non-default line-height probes did not enter the supported projection.
9. PASS — Actual payload overflow is compared with the Chrome oracle, including aggregate grid-end overflow.
10. PASS — The fixed Chrome 157 oracle, fixture hash, metadata, and exact final code commit are connected to the 12/12, 414,720-scene pass06 result.

## Perspectives 11–20

11. PASS — Admission limits item count, explicit-row control, placement, and supported fit-content positions; unsupported profiles fail closed.
12. PASS — Span distribution uses checked half-open row ranges and rejects negative, overflowing, out-of-bounds, or inconsistent spans.
13. PASS — Track trace validation constrains source order and the intrinsic sizing, maximize, flex expansion, and stretch phase order.
14. PASS — RuntimeSession forward/reverse DOM order comparisons passed in the final matrix; track contributions are accumulated before phase application rather than updated per item.
15. PARTIAL — The last-row tie selector is deterministic and its focused test passed, but the code does not claim all Blink GridSet tie orders are observed or proven equal.
16. PASS — Fractional LayoutUnit totals and residual candidates use checked arithmetic and deterministic candidate ordering.
17. PASS — Negative, non-finite, out-of-range, and overflowing values are rejected by bounded numeric conversions and saved remediation tests.
18. PASS — Layout frame changes are accumulated and validated before update; the focused rejection test confirms no partial snapshot is published on failure.
19. PASS — Alignment and auto-tail stretch behavior is validated only for the admitted bounded profiles, with Taffy final tracks checked against normalized output.
20. PARTIAL — The fixture feature is opt-in and compilation paths are bounded in source, but this review did not compare default and fixture build artifacts for symbol/data separation.

## Consolidated result

18 PASS, 2 PARTIAL, 0 BLOCKER. No supported-input counterexample was reproduced. The partials are limited to unproven general Blink tie-order equivalence and the absence of a compiled default-versus-fixture artifact comparison.

Evidence:

- [full matrix log](full-matrix-pass06.log)
- [full matrix result](matrix-result-pass06.json)
- [same-session rejection/recovery log](rejection-recovery-pass06.log)
- [same-session rejection/recovery result](rejection-recovery-result-pass06.json)
- [candidate tree validation](candidate-source-tree-validation-pass06.json)
