# C15 text-order failure baseline — pass05

- 기준 소스: `origin/main` commit `31f30bbf63ab6852e4a368519a822e66a137ae69`.
- 실행은 격리된 소스 복사본에서 했다. `spinon-core`, `spinon-layout`, `spinon-text-layout`, `vendor/taffy`와 해당 단위 테스트의 compile-time fixture만 exact commit에서 추출했다. Cargo workspace manifest는 이 세 package만 member로 남겨 축소했고, `--offline` 실행이 복사본의 lockfile을 이 축소된 workspace에 맞게 재작성했다. production source와 테스트 코드는 수정하지 않았다.
- 명령: `mise exec -- cargo test --offline -p spinon-layout --lib host_document_collects_direct_text_and_inherited_spans_in_source_order`
- 결과: exit 101, test 0/1 통과. 후보에서 실패한 동일 C15 테스트가 main snapshot에서도 `crates/spinon-layout/src/c15_text_layout_tests/host_document.rs:305`의 `UnsupportedTextParagraph` assertion에서 같은 방식으로 실패했다.
- 원본 출력: [main-c15-baseline-pass01.log](main-c15-baseline-pass01.log) · 종료 코드: [main-c15-baseline-exit-code.txt](main-c15-baseline-exit-code.txt).

이는 해당 단일 실패가 PR #1391의 회귀가 아니라 origin/main에서도 재현되는 baseline임을 입증한다. 전체 `spinon-layout` suite가 main에서 모두 통과한다고 주장하지는 않는다.
