# D03·D04 · 실제 OTA 묶음 크기와 전송량 상한

2026-12-29 · 0.1.0-draft · [계획](../../../../plan/d03-wire-budget.md) · [계약](../../0118-ota-stream.md) · [명령](../../../api/cli.md#ota-변경-파일-전송)

## 서명한 그래프 쌍과 실제 크기

macOS ARM64, Node 24.20.0, Rust 1.100.0, Vite 8.3.1과 Rspack 2.2.7에서 [개발용 발행 시험](../../../../packages/cli/test/publisher.test.mjs)의 그래프 네 쌍을 새로 빌드했다. 매번 새 키와 식별자를 사용한다. [CLI 실행 기록](cli.txt)의 수치는 이 시험 입력에서만 유효하다.

| 번들러와 대상 | 전송 객체 | 재사용 | gzip | 전송 객체의 원본 바이트 합 | 본문 바이트 |
|---|---:|---:|---:|---:|---:|
| Vite Android | 2 | 1 | 1 | 364864 | 99285 |
| Vite iOS | 2 | 1 | 1 | 364864 | 99277 |
| Rspack Android | 1 | 3 | 0 | 34 | 2448 |
| Rspack iOS | 1 | 3 | 0 | 34 | 2440 |

1. 수정 전 유효한 상한을 지정한 pack-local은 옵션 자체를 인식하지 못해 USAGE로 종료했다. 수정 뒤 기존 명령으로 생성한 파일의 크기를 실제로 읽어 wireBytes와 대조했다. 같은 바이트 수를 허용한 출력은 기존 묶음과 모든 바이트가 일치했다. 상한이 1이거나 파일보다 1바이트 작으면 Size로 거부하고 새 파일을 남기지 않았다. 이미 있는 출력은 유지했다.
2. 로컬 HTTP에서 Content-Length를 지정한 응답과 길이를 알리지 않은 분할 응답을 각각 전송했다. 같은 크기에서는 성공하고 매니페스트, 서명 본문, 서명 파일, 모든 객체가 후보 원본과 같았다. 1바이트 작으면 종료 코드 3과 Size를 반환하고 출력과 임시 수신 폴더가 남지 않았다. 0을 지정하면 서버에 요청이 도달하지 않았다.
3. [Rust 검사](rust.txt)에서 헤더를 쓰기 전과 마지막 객체를 쓰기 전의 실패를 재현했다. 임의의 쓰기 대상에 남은 부분이 기존 묶음의 접두부이며 상한을 넘지 않았음을 확인했다. 원래 길이, 1바이트 큰 상한과 형식의 최대치에서는 결과가 모두 같았다. 기본 설정 15개, 발행 기능을 켠 디버그와 릴리스 설정은 각각 29개가 통과했다.

```sh
cargo test --locked -p spinon-ota
cargo test --locked -p spinon-ota --features local-publisher
cargo test --release --locked -p spinon-ota --features local-publisher
cargo clippy --locked -p spinon-ota --all-targets --features local-publisher -- -D warnings
node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
```

운영 인증과 배포 승인, 실제 네트워크 요금, 실기기 설치·활성화와 모바일 전송 설정은 이 검사에서 다루지 않는다.
