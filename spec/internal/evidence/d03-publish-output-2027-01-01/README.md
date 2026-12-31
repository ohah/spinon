# 저장 공간 부족과 먼저 만들어진 출력 경로

2027-01-01 · D03 · `0.1.0-draft` · [비교 기준](../../../../plan/d03-publish-output.md) · [출력 시점](../../0110-local-publisher.md#출력-경로에-결과를-놓는-시점) · [전송량과 저장 공간](../../../api/cli.md#ota-변경-파일-전송)

macOS 26.5.1 arm64, Rust 1.100.0, Node 24.20.0에서 확인했다. 기준 커밋은 `2454934bfc1612fdd2119849da989b2ab9fae766`이다. 디스크를 채우지 않고 각 단계에 오류를 주입했다. 실제 디스크의 남은 크기나 파일 시스템의 할당량을 측정한 검사가 아니다.

## 묶음 파일과 그래프 폴더

[기존 작성 순서 모형](model.txt)은 기준 소스의 출력 이름에 직접 쓰는 단계와 파일만 실패 시 지우는 처리를 재현한 기록이다. 쓰기 함수에서 일부 바이트를 저장한 뒤 StorageFull과 QuotaExceeded를 반환했다. 두 경우 모두 파일과 폴더가 완성 전에 보였다. 폴더는 남아 같은 이름으로 다시 쓰면 AlreadyExists가 나왔다.

[변경한 출력 함수](../../../../crates/spinon-ota/src/publisher/output.rs)에 [동일한 오류를 넣은 검사](../../../../crates/spinon-ota/src/publisher/output/tests.rs)에서는 네 경우 모두 작성 중 출력이 보이지 않았다. [실행 기록](after.txt)에서 임시 자료가 남지 않았고 같은 이름으로 저장한 전체 바이트가 일치했다. 파일·폴더 각각을 쓰는 도중 다른 작업이 파일, 빈 폴더, 파일이 있는 폴더, 끊어진 링크를 먼저 만들게 해 여덟 경우 모두 기존 항목의 파일 번호와 내용을 확인했다. 임시 폴더 자체를 다른 폴더로 바꾼 경우 새 폴더의 자료를 지우거나 공개하지 않았다.

[서명한 묶음 검사](../../../../crates/spinon-ota/tests/recovery/stream.rs)에서는 전송량 한도가 한 바이트 작으면 Size를 반환하고 결과를 남기지 않았다. 정상 길이로 재시도하면 스트림 출력과 정확히 일치했다. 이미 저장된 묶음은 다음 호출에서 변경되지 않았다.

## 개발 CLI

[변경 전](cli-before.txt)과 [변경 후](cli-after.txt)는 아래 두 검사의 진단 행에서 단계와 오류, 호출 수와 결과를 추렸다. `done`은 시험 검증기의 본문 확인, `fail`은 지정한 파일 작업에서 오류를 반환한 시점이다.

- [수신 저장](../../../../packages/cli/test/ota-download-space.test.mjs)에서는 실제 CLI와 루프백 서버, 시험 검증기를 썼다. 임시 폴더 생성 실패는 HTTP 요청 0회, 출력 폴더 확보와 이동 실패는 각 1회였다. 저장 공간 부족과 할당량 초과는 InsufficientSpace로 안내했다. 이동 권한 오류는 TransportOrStorage를 유지했다. 모든 경우에 수신용 임시 폴더와 실행 도구 복사본이 사라졌고 같은 경로로 정상 응답을 다시 받았다.
- [도구 복사](../../../../packages/cli/test/ota-publisher-copy.test.mjs)의 `bdc`는 빌드, 임시 폴더 생성, 복사를 뜻한다. 임시 공간이 부족하면 복사를 반복하거나 검증기를 실행하지 않고 TOOLCHAIN(4)의 Prepare를 유지하며 임시 공간을 확인하도록 안내했다.
- 두 검사의 신규 조건을 넣은 뒤 수정 전에는 9건 통과, 6건 실패였다. 수정 후에는 15건 모두 통과했다. 명령 결과에 로컬 경로와 요청 주소를 싣지 않는 조건도 확인했다.

## 재현

```sh
cargo test --locked --offline -j 3 -p spinon-ota --features local-publisher --lib publisher::output::tests -- --nocapture --test-threads=1
cargo test --offline --locked -j 3 -p spinon-ota -p spinon-graph --features spinon-ota/local-publisher
cargo test --locked --offline -j 3 -p spinon-ota -p spinon-graph
node --test --test-reporter=spec --test-concurrency=1 packages/cli/test/ota-download-space.test.mjs packages/cli/test/ota-publisher-copy.test.mjs
node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
node --test --test-reporter=spec --test-concurrency=1 packages/cli/test/ota-*.test.mjs
```

두 Rust 패키지는 기본 구성 48건과 개발 발행 구성 82건을 통과했다. 두 구성에는 공통 시험이 있다. 전체 서식과 작업공간 Clippy, 개발 발행 기능을 켠 두 패키지의 모든 대상 Clippy도 통과했다. 발행 시험 10건은 [기존 C 호스트](../d04-release-entry-2027-01-01/README.md#재현)를 지정해 실행했다. OTA 명령 시험 131건에 위 15건이 포함된다. 모바일 실기기, 강제 종료 뒤의 정리, 전원 손실, 다른 파일 시스템의 동작은 이 검사로 판정하지 않는다.
