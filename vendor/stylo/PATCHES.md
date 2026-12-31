# Stylo 0.22.0 로컬 수정

MPL-2.0으로 배포된 [Stylo](https://github.com/servo/stylo)의 crates.io 소스다. 원본은 커밋 `34d25f741765a0bdb894f8271852e633299352d8`의 style이며 등록 패키지 SHA-256은 `7a255e46af2478628c48daab3774090caabd7812b1dd3ca98801c2b9c53491ed`다. 패키지 메타데이터 .cargo_vcs_info.json, Cargo.toml.orig와 개별 Cargo.lock은 복사하지 않았다. 루트 Cargo.lock 및 Cargo.toml의 patch로 버전을 고정한다. 기존 파일의 저작권과 [Mozilla Public License 2.0](https://mozilla.org/MPL/2.0/) 고지를 유지한다.

## 2027-01-01

[숫자 입력의 범위 비교](../../plan/c20-number-validity.md)에서 Servo의 기존 InRange 상태에 대응하는 in-range 파서 항목을 servo/selector_parser.rs에 연결했다. out-of-range 파서는 이미 있다. 실제 상태 판정은 Spinon의 폼 컨트롤에 둔다.

## 2026-12-29

[기준 상자](../../plan/c21-container-size.md)를 제공하는 HTML 문서에서만 기존 `layout.container-queries.enabled` 설정을 켠다. Gecko의 기존 동작은 유지한다.

- properties/shorthands.toml, properties/shorthands.rs에서 Servo도 이 설정에 따라 기존 container 축약형을 파싱할 수 있게 했다.
- stylesheets/rule_parser.rs의 container 규칙과 values/specified/length.rs의 cqw, cqh, cqi, cqb, cqmin, cqmax 단위를 같은 설정에서 열었다. 페이지 규칙 제한은 유지했다.

나머지 파일은 등록 패키지의 바이트를 그대로 보관한다. 조건 평가, 이름과 축 탐색, 작은 뷰포트 대체 동작은 원래 엔진을 사용한다. 후속 버전의 Servo가 위 경로를 제공하면 네 곳을 대조하고 일반 문서와 제한 모드의 회귀 검사를 실행한 뒤 로컬 수정을 제거한다.
