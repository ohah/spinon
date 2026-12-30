# D04 · D06 설치 파일을 동기화한 뒤의 만료와 재시작

2026-12-30 · 0.1.0-draft · [구현 전 기준](../../../../plan/d04-install-commit.md) · [설치기](../../../../crates/spinon-ota/src/install.rs) · [저장소](../../../../crates/spinon-ota/src/storage.rs)

## 파일 교체 전 판정

macOS 26.5.1 ARM64에서 Rust 1.100.0과 잠긴 의존성으로 확인했다. [시계 시험](../../../../crates/spinon-ota/tests/recovery/stream/commit.rs)은 새 임시 파일이 생기기 전에는 499를, 내용이 기록된 뒤에는 만료 시각인 500을 반환한다. 호출 횟수에 기대지 않는다. 9c139db2f에 이 시험의 스트림 경로를 먼저 적용했다. [수정 전 실패](before.log)에서는 상태 파일을 기록한 뒤 시계를 조회하지 않아 985바이트의 B 설치를 허용했다.

[수정 후 결과](matrix.log)에서 폴더와 스트림 각각 다음 세 위치를 확인했다. 세 경우 모두 내장 A의 상태 파일이 바이트 단위로 같고 최고 순번은 0이며 보고가 없었다. 임시 파일은 사라졌다. 표의 수는 삭제 없이 정리 대상을 조회한 값이다.

| 만료를 확인한 파일 | 남은 그래프 | 남은 객체 | 499로 고정한 대조 실행 |
| --- | ---: | ---: | --- |
| 객체 | 0 | 0 | B 시험 후 정상, 순번 1 |
| 그래프 | 0 | 1 | B 시험 후 정상, 순번 1 |
| 상태 | 1 | 1 | B 시험 후 정상, 순번 1 |

같은 서명으로 유효한 시각을 다시 주입한 이유는 실패한 설치가 순번을 소비했는지 확인하기 위해서다. 운영 기기의 시각은 바꾸지 않는다. 폴더의 시각 조회 오류와 스트림의 단조 기한 초과도 확인했다. 후자는 상태 임시 파일을 관찰한 시계 함수가 2초를 기다리고 유효한 Unix 초를 반환한다. 두 경우 모두 같은 핸들에서 다시 설치했다. 마지막 시각 조회 중에 잠금, 기존 상태, 임시 파일을 각각 바꾸자 외부 파일을 덮어쓰지 않고 State 오류를 반환했다.

## 프로세스 종료

[재시작 시험](../../../../crates/spinon-ota/tests/recovery/stream/restart.rs)은 확정한 B 위에 C를 설치한다. 각 위치에서 별도 프로세스를 SIGKILL로 종료하고 종료 신호가 9인지 확인했다. 세 위치의 임시 파일에서 C의 코드, 매니페스트 원문 또는 순번 3의 시험 레코드를 확인했다. 원본 폴더와 전송 파일을 지운 뒤 저장소만으로 다시 열었다. 모두 B의 코드, 순번 1, 빈 보고를 유지했다. 부모가 따로 보관한 같은 C 묶음을 다시 넣고 시험을 확정하자 다음 시작에서도 C와 순번 3을 확인했다. [상태 교체 이후의 9가지 경우](../d06-ota-process-2026-12-30/README.md)도 다시 검사했다.

[호스트 결과](host.log)는 아래 앞 다섯 Cargo 명령의 빌드 및 검사 요약이다. 마지막 명령에서 관찰 행과 검사 수를 따로 보관했다. 저장소 회귀 명령도 local-publisher 시험을 실행한다.

```sh
cargo test --locked -p spinon-ota
cargo test --locked -p spinon-ota --features local-publisher
cargo test --locked -p spinon-ffi --features ota-preview --lib
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p spinon-ota --features local-publisher --all-targets -- -D warnings
cargo test --locked -p spinon-ota --features local-publisher --test recovery stream:: -- --nocapture --test-threads=1
```

## 모바일 회귀

Node 24.20.0과 고정한 V8로 [이전 실행 절차](../d04-state-commit-2026-12-30/README.md)를 따랐다. [이번 실행 파일 지문](binaries.sha256), [폴더](folder.log)와 [스트림](stream.log)에서 Vite·Rspack 각각 iOS 26.2 ARM64 Simulator와 Android 17 ARM64 AVD로 설치부터 보고 재전송까지 실행했다. [기록 대조](replay.log)에서 각 조합의 실행 번호, 보고 보존, 정상 확정과 손상 후 내장 시작을 확인했다. 기존 검사기의 수정 전 비교 자료는 이전 상태 충돌 시험의 로그다. 이 폴더의 before.log는 만료 시험용이다.

```sh
out=$(mktemp -d)
cp spec/internal/evidence/d04-state-commit-2026-12-30/before.log "$out/"
cp spec/internal/evidence/d04-install-commit-2026-12-30/folder.log "$out/"
cp spec/internal/evidence/d04-install-commit-2026-12-30/stream.log "$out/"
node spikes/js-compat/check-ota-commit.mjs "$out"
```

시각을 주입한 위치와 SIGKILL 경계는 호스트에서 확인했다. 모바일에서는 정상 시계와 시험 호스트를 사용했다. 동기 호출 자체의 취소, 마지막 검사부터 파일 교체 사이의 시간, 전원 차단, 실기기와 운영 배포는 검증 범위 밖이다.
