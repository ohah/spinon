# Stylo 0.22.0 로컬 수정

MPL-2.0으로 배포된 [Stylo](https://github.com/servo/stylo)의 crates.io 소스다. 원본은 커밋 `34d25f741765a0bdb894f8271852e633299352d8`의 style이며 등록 패키지 SHA-256은 `7a255e46af2478628c48daab3774090caabd7812b1dd3ca98801c2b9c53491ed`다. 패키지 메타데이터 .cargo_vcs_info.json, Cargo.toml.orig와 개별 Cargo.lock은 복사하지 않았다. 루트 Cargo.lock 및 Cargo.toml의 patch로 버전을 고정한다. 기존 파일의 저작권과 [Mozilla Public License 2.0](https://mozilla.org/MPL/2.0/) 고지를 유지한다.

## 2027-01-02

[기본 HTML의 전환](../../plan/c24-1-root-html-transitions.md)에서 Servo용 전환 구현을 사용하며 Chrome 159와 다른 부분을 고쳤다. Gecko의 기존 동작은 유지한다.

- servo/animation.rs에서 지연 중인 전환은 계단 함수에 시작 전 단계임을 알린다. `steps(4, start)`가 지연이 끝나기 전에 첫 단을 오르지 않는다. 키프레임 애니메이션의 단계는 기존과 같다.
- servo/animation.rs의 베지어 곡선 오차를 지속 시간에 반비례한 값에서 1e-7로 바꿨다. 0.4초짜리 전환에서 오차가 0.0125까지 허용됐다.
- servo/animation.rs에서 선언하지 않은 등록 사용자 지정 속성은 `@property`의 초기값에서 시작하거나 그 값으로 끝난다. 기존에는 보간할 수 없는 값으로 처리했다. 등록한 속성의 전환 여부도 이산 속성으로 묶지 않고 두 값을 보간할 수 있는지로 정한다.
- values/animated/color.rs에서 `rgb()` 계열이 아닌 색이 있으면 Oklab에서 섞는다. 기존에는 모든 색을 sRGB에서 섞었다.
- values/animated/grid.rs에서 시간 함수가 0과 1을 벗어나도 트랙의 길이와 `fr`이 음수가 되지 않게 한다.

## 2027-01-01

[숫자 입력의 범위 비교](../../plan/c20-number-validity.md)에서 Servo의 기존 InRange 상태에 대응하는 in-range 파서 항목을 servo/selector_parser.rs에 연결했다. out-of-range 파서는 이미 있다. 실제 상태 판정은 Spinon의 폼 컨트롤에 둔다.

## 2026-12-29

[기준 상자](../../plan/c21-container-size.md)를 제공하는 HTML 문서에서만 기존 `layout.container-queries.enabled` 설정을 켠다. Gecko의 기존 동작은 유지한다.

- properties/shorthands.toml, properties/shorthands.rs에서 Servo도 이 설정에 따라 기존 container 축약형을 파싱할 수 있게 했다.
- stylesheets/rule_parser.rs의 container 규칙과 values/specified/length.rs의 cqw, cqh, cqi, cqb, cqmin, cqmax 단위를 같은 설정에서 열었다. 페이지 규칙 제한은 유지했다.

나머지 파일은 등록 패키지의 바이트를 그대로 보관한다. 조건 평가, 이름과 축 탐색, 작은 뷰포트 대체 동작은 원래 엔진을 사용한다. 후속 버전의 Servo가 위 경로를 제공하면 네 곳을 대조하고 일반 문서와 제한 모드의 회귀 검사를 실행한 뒤 로컬 수정을 제거한다.
