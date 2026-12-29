# D04 · 다른 실행이 저장한 상태 보존

2026-12-30 KST · 0.1.0-draft · [사전 판정](../../../../plan/d04-state-commit.md) · [시작과 복구](../../0107-offline-recovery.md#저장-중-상태가-바뀌면) · [발행 이력](../../0110-local-publisher.md#발행-도중-이력이-달라질-때)

## 발견한 문제

b5b57b4bc에서 설치 상태를 바꾸기 직전에는 상태를 확인했지만 시작, 정상 확정, 복구와 보고 확인 때는 핸들의 사본을 그대로 저장했다. [Rust 재현 10건](rust-before.log)이 모두 실패했다. 별도로 준비한 유효한 D의 순번 9가 있어도 C의 핸들로 저장할 수 있었다. 정상 확정에 필요한 두 번째 신호를 기록할 때 쓰기가 실패한 뒤 단순 조회가 정상으로 확정되는 문제도 재현했다.

iOS 26.2 ARM64 Simulator의 Vite 폴더 설치에서는 정상 F를 두 번 실행해 실행 번호 10과 11의 상태를 만들었다. 두 상태의 설치 순번은 9이고 보고 4건은 같았다. 실행 10을 다시 연 핸들에서 보고를 보낸 순간 콜백이 11의 상태를 기록하고 수신 성공을 반환했다. [기존 구현](before.log)은 보고 1건의 확인을 저장하고 두 번째 콜백까지 호출했다. 저장 파일은 11의 기록과 달랐다. 이 입력은 외부 교체를 의도적으로 주입한 시험이다. 실제 발생 빈도는 측정하지 않았다.

## 수정 후

[저장 시험과 복구 시험 발췌](rust-after.log)에서 기본 기능에 로컬 발행기를 포함한 단위 5건과 통합 44건이 통과했다. 로컬 발행기를 제외한 별도 실행에서도 단위 4건과 통합 24건이 통과했다. 두 실행의 공통 검사를 합산하지 않는다.

- [복구 핸들](../../../../crates/spinon-ota/tests/recovery/commit.rs)은 변경된 상태에서 실행을 시작하거나 확정하지 못했다. 새 핸들은 D를 시험 실행했다. 실행 번호가 같아야 하는 보고 확인, 시작 중단, 정상 확정 실패 뒤 신호 재입력과 새 잠금 소유자를 따로 확인했다.
- [파일 교체](../../../../crates/spinon-ota/src/storage/tests.rs)는 임시 파일을 동기화한 뒤에 원래 상태가 바뀌면 교체를 중단했다. 같은 경로에 새로 생긴 임시 파일을 남겼다. [발행기](../../../../crates/spinon-ota/src/publisher/tests.rs)는 이력 원문이나 초기화 표시가 바뀌었을 때 기존 이력을 보존했다.
- [모바일 콜백](../../../../spikes/js-compat/ota-checks.inc)과 [프로세스가 종료된 뒤 상태 파일을 읽는 검사](../../../../spikes/js-compat/verify-ota.mjs)를 함께 실행했다. 충돌 때 콜백은 한 번, flush는 -5, 실행 11의 원문은 그대로였다. 다음 프로세스가 F를 다시 시작한 뒤 로컬 서버가 첫 전송을 거절하고 같은 보고를 다시 받았다. 네 건 모두 확인한 다음에만 대기열이 비었다.

| 설치 입력 | 기기와 번들러 | 설치 순번 | 실행 번호 | 대기 중인 보고 수 |
| --- | --- | --- | --- | --- |
| [폴더](folder.log) | iOS Simulator·Android AVD 각각 Vite와 Rspack | 9 | 10 → 11 → 12 | 4 → 4 → 0 |
| [SPU1 스트림](stream.log) | 같은 네 조합 | 9 | 10 → 11 → 12 | 4 → 4 → 0 |

대기 중이던 보고의 실행 번호는 JS 오류 3, 시간 초과 5, 시작 도중 종료 7, 복구 버전 실패 8이었다. 실제 V8 문서와 지연 모듈을 실행했다. 첫 화면 표시와 준비 신호는 시험 실행기가 호출한다. 운영 서버, OS 최종 화면 표시, 물리 기기, 전원 손실과 잠금에 참여하지 않는 쓰기를 모두 막는 보장은 범위 밖이다.

## 재검사

macOS 26.5.1 arm64, Rust 1.100.0, Node 24.20.0, Bun 1.4.2, 고정한 V8과 Android 17 ARM64 AVD를 사용했다. [기존 및 수정 후 실행 파일 지문](binaries.sha256)과 [보관본 재검사](replay.log)를 남겼다. 이전 실행은 수정 전 Rust와 새 콜백 입력으로 첫 iOS 실패에서 중단했다. 수정 후에는 두 모바일 대상의 같은 실행 파일로 두 설치 방식을 검사했다.

```sh
cargo test --locked -p spinon-ota
cargo test --locked -p spinon-ota --features local-publisher
node spikes/js-compat/check-ota-commit.mjs spec/internal/evidence/d04-state-commit-2026-12-30
```

[모바일 실행 환경](../d04-offline-recovery-2026-12-28/README.md)과 같은 전용 기기 및 빈 출력 경로를 사용한다. CARGO_TARGET_DIR와 SPINON_V8_DIR는 절대 경로다. 스트림 실행은 로컬 발행기를 빌드한다.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_PANIC=abort IPHONEOS_DEPLOYMENT_TARGET=18.0
cargo build --locked --release -p spinon-ffi --target aarch64-linux-android
cargo build --locked --release -p spinon-ffi --target aarch64-apple-ios-sim
bash spikes/js-compat/build-engine.sh "$OUT/bin" "$CARGO_TARGET_DIR"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL"
node spikes/js-compat/verify-ota.mjs "$OUT/bin" "$DEVICE_SET" "$IOS_UDID" "$ANDROID_SERIAL" --stream
```
