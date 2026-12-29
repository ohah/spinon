# D03 · 중복된 채널 이름을 읽는 명령

2026-12-30 KST · 0.1.0-draft · [사전 기준](../../../../plan/d03-channel-names.md) · [CLI](../../../api/cli.md#로컬-ota-발행과-수신) · [내부 동작](../../0110-local-publisher.md#채널-이름이-중복된-이력)

## 확인한 차이

[변경 전 발췌](before.log)는 9077d0c50에 새 입력만 추가한 결과다. [Rust 시험](../../../../crates/spinon-ota/tests/recovery/publisher.rs)에서 같은 이름과 값이 두 번 있는 파일로 A에서 B를 수신하고 B 다음 C를 발행할 수 있었다. 이 발행으로 이력이 교체돼 같은 후보의 전송량 제한 발행은 Stale이었다. [CLI 시험](../../../../packages/cli/test/publisher.test.mjs)의 Vite Android 대상에서는 이름의 첫 글자만 이스케이프한 별도 항목을 추가했다. 이미 발행한 B를 다시 발행하자 종료값 8로 기준 충돌을 보고했다. 이력 이상을 먼저 식별하지 못했다.

[수정한 판독기](../../../../crates/spinon-ota/src/publisher.rs)는 맵에 값을 넣기 전에 중복을 확인한다. [Rust 결과 발췌](after.log)에서 두 입력 모두 수신, 일반 발행, 전송량 제한 발행, 정리 조회와 적용이 State였다. 이력 원문과 저장된 그래프·객체 내용 및 이름이 같았고 수신 경로가 생기지 않았다. 공백만 덧붙인 정상본은 수신에 성공했다. 정리 적용은 작성기와 원문이 달라 거부했다. 원본을 복원하고 순번 3을 다시 발행해 C를 수신했다. 로컬 발행기 설정으로 단위 5건과 통합 45건이 통과했다.

[명령 검사 결과](commands.log)는 Vite와 Rspack 각각 Android와 iOS 대상에 대해 다섯 명령씩 검사한 기록이다. 각 조합에서 종료값 3, PROJECT, State가 일치하고 이력과 미참조 객체가 보존됐다. 정상 이력으로 복원한 뒤 기존의 정리, 수신과 서명 파일 비교도 통과했다. 네 조합 모두 개발 호스트에서 빌드한 그래프와 실제 Rust 발행기를 사용했다. 모바일 기기 실행과 운영 서버는 판정하지 않는다.

## 다시 실행

macOS 26.5.1 ARM64, Rust 1.100.0, Node 24.20.0, Bun 1.4.2로 실행했다. 로그는 테스트 이름과 결과 및 명령별 진단을 발췌했다.

```sh
bun install --frozen-lockfile --ignore-scripts
cargo test --locked -p spinon-ota --features local-publisher
node --test --test-reporter=spec --test-name-pattern='그래프의 발행' packages/cli/test/publisher.test.mjs
```
