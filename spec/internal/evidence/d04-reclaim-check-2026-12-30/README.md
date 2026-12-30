# D02 · D04 미참조 파일을 정리할 때 바뀐 경로와 남은 파일

2026-12-30 · 0.1.0-draft · [구현 전 기준](../../../../plan/d04-reclaim-check.md) · [기기 보존 규칙](../../0119-ota-storage.md) · [발행 보존 규칙](../../0110-local-publisher.md#미참조-파일-정리)

## 기기와 발행기가 공유하는 경로

macOS 26.5.1 ARM64, Rust 1.100.0에서 [정리 함수](../../../../crates/spinon-ota/src/storage/maintenance/reclaim.rs)의 상태 확인 위치를 이용했다. [교체 시험](../../../../crates/spinon-ota/src/storage/tests/reclaim.rs)은 임시 저장소에 실제 파일을 만든다. a175e90b9에 먼저 두 시험을 적용했다. [변경 전](before.log)에는 길이가 같은 다른 내용으로 덮어쓴 그래프까지 삭제했다. 조회할 때는 확인 함수가 거절해야 하는 상황에서도 0바이트 객체 한 개를 반환했다.

[변경 후](matrix.log)에는 그래프와 객체 각각에서 길이 유지·축소·증가, 같은 내용의 새 파일, 파일 링크, 파일 이동, 디렉터리 대체, 상위 디렉터리 링크와 교체를 검사했다. 18가지 모두 State로 중단하고 바뀐 파일과 이동한 원본을 남겼다. 첫 검사 시각과 길이를 유지하고 32,769번째 바이트만 변경한 두 경우에도 삭제하지 않았다.

그래프 삭제 뒤 초기화 표시가 달라지자 객체 하나를 남기고 중단했다. 표시를 복원한 뒤 조회와 적용에서 그 객체만 확인했다. 확인 직후 잠금이 바뀌어도 삭제하지 않았다. 파일 디스크립터 한도 48에서 객체 128개를 정리한 결과는 조회와 적용 모두 115,658바이트였다. 같은 폴더를 다시 조회한 결과는 0건이다.

[호스트 검사](host.log)는 기본과 local-publisher 구성을 따로 확인했다. 아래 마지막 시험은 첫 명령의 실행 파일을 사용해 같은 이름의 시험만 한 스레드로 실행한다.

```sh
cargo test --locked -p spinon-ota
cargo test --locked -p spinon-ota --features local-publisher
cargo clippy --locked -p spinon-ota --features local-publisher --all-targets -- -D warnings
(ulimit -n 48 && "$TEST_BINARY" storage::tests::reclaim --test-threads=1 --nocapture)
```

## 모바일 파일 대조

Node 24.20.0, Bun 1.4.2와 [고정한 V8 실행 절차](../d04-state-commit-2026-12-30/README.md)를 사용했다. [실행 파일 지문](binaries.sha256)을 기록했다. [시험 호스트](../../../../spikes/js-compat/ota-checks.inc)가 조회·적용 결과 일치와 두 번째 조회가 비었는지 검사했다. [독립 비교](../../../../spikes/js-compat/ota-store.mjs)는 입력 원본에서 중복을 제거한 뒤 참조 관계로 삭제량을 계산했다. 앱 프로세스가 종료된 뒤 Android에서는 adb pull로 복사하고 iOS에서는 시뮬레이터의 해당 폴더를 읽었다. 보존한 그래프와 객체는 파일 이름 전체와 각 바이트를 원본에 대조했다.

[폴더 설치](folder.log)와 [스트림 설치](stream.log) 각각 준비·재시작·보고 중 충돌·전송 완료의 네 지점에서 확인했다. 표는 정리 직후 남은 그래프와 객체의 파일 수 및 원문 길이 합이다. B와 E는 이후 내장 A로 돌아간 시점에 모두 정리됐다. F를 설치한 뒤 두 번의 보고 처리에서도 F의 파일은 그대로였다.

| 빌드 | 가상 기기 | 준비 후 B와 E | 재시작 후 F |
| --- | --- | ---: | ---: |
| Vite | iOS 26.2 Simulator | 5개 · 367,017바이트 | 7개 · 4,142바이트 |
| Vite | Android 17 AVD | 5개 · 367,033바이트 | 7개 · 4,150바이트 |
| Rspack | iOS 26.2 Simulator | 6개 · 447,753바이트 | 7개 · 4,142바이트 |
| Rspack | Android 17 AVD | 6개 · 447,769바이트 | 7개 · 4,150바이트 |

[기록 재검사](replay.log)는 [기존 보고 검사](../d04-install-commit-2026-12-30/README.md#모바일-회귀)에 이 폴더의 folder.log와 stream.log를 넣어 실행했다. 보고 검사에 필요한 before.log는 기존 상태 충돌 시험에서 가져온다. 아래 [저장소 회귀 시험](../../../../packages/cli/test/ota-store.test.mjs)은 보존량과 다음 삭제량, 두 설치 방식의 결과를 대조하고 공유 객체의 누락, 남은 파일, 같은 길이의 내용 손상과 잘못된 집계를 거부한다.

```sh
node --test packages/cli/test/ota-store.test.mjs
```

파일을 바꾸는 시험은 호스트에서 실행했다. 실제 모바일 경로에서는 가상 기기와 시험용 앱을 사용했다. 저장소 밖의 공간 변화, 실기기 전원 차단, 잠금을 무시하는 외부 프로세스의 지속적인 변경과 운영 서버 정책은 확인 범위 밖이다.
