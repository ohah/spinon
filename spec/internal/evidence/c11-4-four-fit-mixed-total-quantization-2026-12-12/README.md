# C11.4 four-fit mixed-minimum 잔여 행 양자화 pass05

## 범위

Chrome for Testing 157.0.8103.79 고정 scene 36929에서 보인 1 LayoutUnit 차이를 Spinon의 현재 Rust `RuntimeSession` 경로에서 좁혀 수정했다. 대상은 7개 implicit row 안에 fit-content track 네 개, spanning item, mixed minimum, fractional auto row가 있는 제한 profile뿐이다. 이전 `UpLaterTrack` 동률 규칙은 같은 growth potential의 row 4·5·6 중 row 6을 선택했다. 이 profile에서는 fractional auto row 5를 동률에서 우선하도록 residual tie-break를 제한 적용한다. total target nearest 양자화와 일반 `UpLaterTrack` 순서는 유지한다.

이로써 **Spinon의 해당 재현 경로**에서 원인을 특정하고 고쳤다. Chromium/Blink 내부 실행 순서가 같은 원인이라는 뜻은 아니다. Blink instrumented Content Shell의 저장 공간 관문은 여전히 no-go이며 Chromium 수정·빌드, WPT, 모바일 앱, GPU surface pixel readback은 이번 검증에서 실행하지 않았다.

## 고정 비교와 결과

- CFT candidate/control 40 scene, phase 120개, row 비교 280개를 독립 verifier로 확인했다. candidate 20/20과 control 20/20이 허용 오차 `0.01 CSS px` 안에 들었고 최대 row 오차는 `0.00025 CSS px`였다.
- item 및 payload frame 좌표 1,440개의 최대 절대 오차는 `0 CSS px`였다. control은 기존 Rust row vector를 20/20 유지했다.
- scene 36929 RuntimeSession assertion은 target `9600 LayoutUnit`과 residual 수신 row `[5]`를 확인한다.
- pass05 검증 행렬은 10개 명령 모두 종료 코드 0, 실패 0, 선행 실패로 인한 생략 0이다.

| 검증 | 결과 |
|---|---:|
| 고정 CFT candidate/control | 40 scene 통과 |
| 균형 four-fit sample | 3,840 scene 통과 |
| 고정 scene 36929 및 거부 후 같은 session 복구 | 통과 |
| full Chrome chunk 01·04 | 각 11,520 scene 통과 (12개 chunk 중 2개) |
| 인접 one-fit·three-fit profile | 2,880 pair 및 6,912 scene 통과 |
| five-fit residual 보호 회귀 | 통과 |

추가로 test inventory의 811개 항목, 필수 test 7개, 12개 full-oracle chunk test 이름의 유일성을 확인했다. feature-on·feature-off `cargo test --no-run`, LayoutUnit rounding policy 단위 테스트 3개, `cargo fmt --all -- --check`, 변경 crate의 scoped Clippy가 통과했다. 코드·명세·로드맵의 tracked diff에서 `git diff --check`가 통과했다. 원본 stdout/stderr 로그는 실행 hash를 보존하기 위해 바이트 그대로 포함했으며, Cargo test 이름의 끝 공백과 종료 빈 줄이 있어 전체 artifact 포함 diff에서는 로그 파일에 한해 `git diff --check` 경고가 발생한다. 일반 전체 Clippy는 변경하지 않은 `spinon-text-layout/src/normalize.rs:285`의 `clippy::needless_bool`에서 실패했다.

## 재현 자료

- 계획과 그 계획의 20관점 검토: `plan/c11-4-four-fit-auto-row-residual-tie-break.md`, `plan/c11-4-four-fit-auto-row-residual-tie-break-plan-review-20.md`
- 구현의 별도 20관점 검토: `implementation-review-pass05-20.md`
- pass05 명령·종료 상태·stdout/stderr hash: `validation-matrix-pass05.json` 및 대응 `*.execution.json`, `*.stdout.log`, `*.stderr.log`
- CFT 독립 검증: `independent-cft-total-quantization-pass05.json`
- test 목록 독립 확인: `feature-test-inventory-pass05.json`

## 해석 한계와 공식 상태

이번 실행은 full oracle 138,240 scene 가운데 full chunk 01·04의 23,040 scene과 별도 3,840 scene 표본 및 고정 candidate/control을 다뤘다. 138,240 전체, 나머지 10개 chunk, 전체 CSS Grid, Spinon WPT 적합성, Android/iOS 앱 화면·GPU 표면 일치는 검증하지 않았다. C11.4와 C11은 미완료이며 공식 완료 집계 `78/214`, 내부 계약 버전 `0.1.0`을 유지한다.
