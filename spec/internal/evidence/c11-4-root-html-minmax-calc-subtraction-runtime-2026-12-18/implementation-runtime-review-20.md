# C11.4 `minmax(calc())` 뺄셈 구현·runtime 적대 검토

**검토 대상:** [구현 원본 manifest](./implementation-source-manifest.json) · source tree SHA-256 `64a1c9aaccd9838cb988500a3e2729fabca19cd75d8b2b10434911db89484938` · 계획 SHA-256 `370f39e4bc33221327cee284773c106eb6877d925a5e99e66e80945044e5411c`

**검토 범위:** 고정 Root HTML `minmax(calc(), max-content)` 뺄셈 AST의 cascade → projection → layout → Taffy 계산, 기본 `RuntimeSession`, Android/iOS opt-in fixture route와 기본 산출물 경계.

## 검토 결과

19개 관점은 제한된 기능 계약과 고정 fixture를 확인했다. 1개 관점은 전체 feature suite와 strict Clippy가 아직 green이 아니어서 부분 판정이다. 현재 후보의 `spinon-style` feature suite는 317개 통과·3개 실패이며, 기준 `HEAD`에 같은 테스트 전용 fixture helper만 적용한 독립 실행도 313개 통과·3개 실패로 동일한 세 테스트가 실패했다. 따라서 이 세 건은 subtraction 변경에서 새로 생긴 회귀가 아니다. 기준 `HEAD`의 fixture helper 누락은 이 후보에서 테스트 helper만 복구해 비교했다. 기준 Clippy도 별도 `spinon-text-layout::normalize`의 `needless_bool` lint에서 실패한다. 현재 workspace/scoped Clippy의 다른 lint 실패도 별도로 남아 있으며, 전체 green으로 보지 않는다. 이 기록은 C11.4 구현 전체 완료나 병합 승인이 아니다.

| # | 실패 관점 | 확인 결과 |
|---:|---|---|
| 1 | 지원 범위가 전체 Grid나 일반 CSS로 잘못 넓어지는가 | **통과.** Cascade·projection·layout admission 모두 단일 track·단일 축·고정 Root HTML profile을 다시 검사한다. 전체 C11.4/C11 완료로 표시하지 않는다. |
| 2 | 비교 oracle과 실행 입력이 서로 다른가 | **통과.** Chrome 비교 입력과 runtime fixture가 같은 2,831 bytes이며 SHA-256은 `bad5be07dd3764acdfb2c926308032cdf3aab82d10aeada4657752a58fbb6adf`다. |
| 3 | `% - px`가 덧셈으로 오인되거나 부호가 사라지는가 | **통과.** `Percentage(2.0)` + `Negate(LengthPx(..))` typed AST를 cascade부터 layout math까지 보존한다. |
| 4 | `px - %`가 앞의 식과 동일 AST라고 잘못 가정되는가 | **통과.** `calc(20px - 20%)`는 `Percentage(-0.2)` + `LengthPx(20)`로 별도 검사하며 열·행 각 definite/cyclic scene을 둔다. |
| 5 | 열과 행의 고정 상수가 뒤바뀌어도 허용되는가 | **통과.** 열은 `200% - 4px`, 행은 `200% - 2px`만 허용하고 반대 축 상수 negative control이 있다. |
| 6 | 식 항 순서·계수·단위·항 개수가 바뀐 값까지 허용되는가 | **통과.** 세 exact canonical AST 외에는 거부하며 5px·2px 오입력, 21%, 다른 축 상수를 검사한다. |
| 7 | calc ID가 다른 노드나 Grid property에 재사용되는가 | **통과.** projection과 layout validator가 `LayoutCalcId`, owner node, 열/행 property를 함께 결합한다. |
| 8 | 여러 track, repeat, template area, named line이 우연히 통과하는가 | **통과.** candidate와 layout shape validator가 각각 한 축의 단일 `minmax(calc(), max-content)` 및 반대 축 10px track만 받는다. |
| 9 | 여러 item, 중첩 Grid, text/image 기여가 단순 fixture geometry를 바꾸는가 | **통과.** Root 한 개의 직접 item 한 개와 고정 10×10 payload 한 개만 허용하며 text·중첩 layout을 거부한다. |
| 10 | 비유한 값·잘못된 치수·unsupported axis가 layout에 들어가는가 | **통과.** 유한 계수·정확한 상수와 axis-specific shape를 검사한다. 경계 단위 테스트와 cascade 거부 검사가 있다. |
| 11 | Taffy 변경이 다른 앱/컨테이너에도 기본 적용되는가 | **통과.** 새 `GridContainerStyle` hook 기본값은 `false`; `CompactTaffyStyle`에서 검증된 Root HTML profile에만 켠다. |
| 12 | cyclic percentage 처리가 definite sizing에도 항상 auto로 적용되는가 | **통과.** Taffy는 hook이 켜져 있고 해당 axis 및 percentage basis가 모두 미정인 intrinsic phase에서만 minimum을 0으로 초기화한다. definite layout에는 기존 resolve 경로를 쓴다. |
| 13 | intrinsic phase에서 사용한 auto 성질 때문에 최종 floor가 사라지는가 | **통과.** final 8-scene RuntimeSession test가 resolved/used track, item frame과 overflow를 다시 확인한다. |
| 14 | root, item, payload geometry 또는 scene 순서가 틀려도 통과하는가 | **통과.** 8개 scene 각각의 root/item/payload frame, 16px·18px track, row offset, computed typed AST를 비교한다. |
| 15 | runtime 검증이 fixture 전용 fast path를 타거나 이전 snapshot을 재사용하는가 | **통과.** `RuntimeSession::new_runtime_gpu_with_root_html`의 기본 문서 경로를 사용하고, 실패 revision의 `completed` snapshot이 비어 있으며 복구 key가 새 revision임을 검사한다. |
| 16 | 플랫폼 route가 HTML fixture를 다른 파일로 읽거나 빠진 에셋을 성공 처리하는가 | **통과.** Android·iOS 실행 로그가 동일 SHA를 기록한다. iOS copy script는 opt-in 시 hash를 거부 기준으로 검사하고 옵션을 끄면 에셋을 제거한다. |
| 17 | 기본 Android artifact에 adapter나 fixture payload가 포함되는가 | **통과.** 기본 APK에는 fixture asset·adapter class·native fixture string이 없고 route 강제 실행은 `fixture-disabled`; opt-in APK에는 asset·class가 포함된다. |
| 18 | 기본 iOS artifact가 fixture를 싣거나 route를 몰래 실행하는가 | **통과.** 기본 Simulator app에는 HTML asset과 opt-in source marker가 없으며 route 강제 실행은 `fixture-disabled`; opt-in app은 같은 hash를 읽고 layout·draw를 기록한다. |
| 19 | 화면 캡처를 geometry oracle·hardware GPU·pixel parity로 과장하는가 | **통과.** Android는 ANGLE/Vulkan SwiftShader, iOS는 Simulator Metal renderer 제출만 기록한다. 정확한 scene geometry는 Chrome oracle/Rust test에서 판정하며 surface pixel readback은 주장하지 않는다. |
| 20 | feature-on 전체 회귀와 lint가 이 변경에서 깨지는가 | **부분.** `child`와 `fixture_with_child_style`이 없어 기준 `HEAD`의 feature-on 테스트가 실행 전에 컴파일되지 않는 상태를, 테스트 helper만 복구해 비교했다. 기준 `HEAD`는 313 pass·3 fail, 후보는 317 pass·3 fail이며 세 실패 이름이 완전히 같다. 따라서 이 세 실패는 후보에서 새로 생기지 않았지만 전체 suite는 여전히 non-green이다. 기준 strict workspace Clippy는 `spinon-text-layout::normalize`의 `needless_bool`에서 실패했다. 현재 workspace Clippy의 `spinon-image::decode` `chunks_exact_to_as_chunks` lint와 scoped runtime timing helper `dead_code`도 별도로 남아 있다. 제한 subtraction focused tests는 통과했으며 전체 suite·Clippy를 green으로 표현하지 않는다. |

## 실행 근거

- [Chrome 기준·허용 오차·계획](../../../../../plan/c11-4-root-html-minmax-calc-subtraction-runtime.md) · [계획 검토 20관점](../../../../../plan/c11-4-root-html-minmax-calc-subtraction-plan-review-20.md)
- [플랫폼·artifact·한계 요약](./README.md) · [집중 Rust 테스트와 formatter](./rust-focused-tests.log) · [feature-on `spinon-style` 전체 테스트](./spinon-style-feature-suite.log)
- [전체 Clippy 결과](./clippy-workspace-fixture.log) · [scoped Clippy 결과](./clippy-scoped-libraries-with-known-baseline-allow.log)

이번 검토에서 새로 발견한 보조 fixture 빌드 문제는 `runtime_grid_tests.rs`에서 child handle과 child-style builder를 복원해 수정했다. 기준 비교는 tracked `HEAD` `280bd97c02c4b06ec24d175bc5fe9dc84fb55a84`의 격리 아카이브와 독립 Cargo target에서 했다. 동일 helper만 임시 기준 복사본에 적용한 후 세 실패가 양쪽에 같음을 확인했다. 전체 suite와 Clippy가 non-green인 이유는 이 feature 외 기준 상태도 포함하므로 해결 완료로 간주하지 않는다. 이 제한 slice는 candidate 상태로 유지한다. [기준 비교 receipt](./clean-main-baseline-comparison.json).
