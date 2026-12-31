# 서명된 후보와 앱 진입점을 대조한 시점

2027-01-01 · D02·D04 · `0.1.0-draft` · [비교 기준](../../../../plan/d04-release-entry.md) · [로더](../../0103-local-graph.md) · [전송 순서](../../0118-ota-stream.md)

## 입력과 결과

macOS 26.5.1 arm64, Rust 1.100.0, Node 24.20.0, Homebrew Clang 23.1.8에서 실행했다. 기준 소스는 `d6fabdbe82211daf6b00e4d701de7e01fea26e56`이다. [Rust 고정 입력](../../../../crates/spinon-ota/tests/recovery/stream/entry.rs)은 A에서 B로 가는 전송에서 그래프의 스냅샷 ID 또는 기능 ID 한 곳만 바꾼다. 매니페스트의 새 지문을 담은 릴리스에 시험 키로 서명하고 원래 객체를 붙인다.

[변경 전](before.txt)에는 설치와 추출 모두 완전한 입력에서 헤더 뒤로 24바이트를 읽었다. 스냅샷 불일치에서는 961바이트까지 읽으면 판정할 수 있었지만 985바이트를 읽었다. 기능 누락에서는 각각 964바이트와 988바이트였다. 객체 직전에서 끊으면 끝을 한 차례 더 확인하고 `UnexpectedEof`가 나왔다. 첫 객체 방식이 255이면 `InvalidData`로 끝났다. 디렉터리에서 객체 폴더를 치운 경우에는 `Io(NotFound)`가 먼저 나왔다.

[변경 후](after.txt)에는 두 불일치와 설치·추출, 완전한 입력·한 바이트씩 읽기·헤더에서 끊기·방식 오류를 조합한 16건 모두 헤더 뒤의 읽기 요청이 0회였고 결과가 `Incompatible`이었다. 두 파일은 단일 스레드로 실행한 검사 행을 뽑았다. 헤더 길이는 표식 4바이트, 길이 두 개 8바이트, 서명 64바이트와 두 JSON 원문의 합이다.

- 헤더가 전송 한도와 같은 입력도 같은 오류를 반환했다. 저장소의 그래프와 객체, 순번과 보고서를 확인한 뒤 다시 열어 같은 순번으로 정상 후보를 설치하고 시험 실행 단계까지 확인했다.
- 로컬 설치·발행·크기 계산·묶음 생성에서 후보 객체가 없어도 불일치를 먼저 반환했다. 두 기능을 제공하는 기준과 한 기능만 있는 후보를 발행하고, 누락된 기능을 선택해 수신·정리에서 거부를 확인했다. 내장 디렉터리와 메모리 입력도 검사했다.
- [그래프 검사](../../../../crates/spinon-graph/tests/local.rs)에서 준비를 중단하거나 객체 검증에 실패하면 ID를 다시 쓸 수 있었다. 성공한 ID에 원문이 달라지면 거부했다. 서명·본문 지문·호스트·참조 오류는 원래 분류를 유지했다.

## 앱이 쓰는 콜백

[발행 시험](../../../../packages/cli/test/publisher.test.mjs)으로 Vite와 Rspack에서 Android·iOS 대상 그래프를 만들었다. [C 호스트](../../../../packages/cli/test/ota-wire-limit.c)가 새로 서명한 두 입력을 실제 정적 라이브러리로 전달했다. [호스트 출력](host.txt)은 각 시험의 번들러와 대상, `hostCheck` 값이다. `wire`는 정상 묶음의 총 바이트 수이고 `id`와 `feature`는 거부한 두 입력에서 각각 확인한 파일 위치다. 묶음마다 난수 ID와 시험용 키를 다시 만든다.

두 오류 모두 반환값은 −1이었다. 반환값이 같은 다른 실패와 구분하려고 콜백이 남은 헤더 길이를 넘는 용량을 요청하면 즉시 실패하게 했다. 네 조합에서 계산한 헤더 길이와 파일 위치가 모두 일치했다. 같은 핸들에 전송량 상한을 1, 7, 정상 파일 크기보다 1 작은 값으로 설정해 세 번 거부한 뒤 파일 크기와 같게 설정해 설치했다.

## 재현

저장소에 고정한 의존성을 준비하고 쓰기 가능한 빈 임시 경로에 `CARGO_TARGET_DIR`을 지정한다. 호스트 빌드는 macOS에서 수행한다.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --locked --offline -j 3 -p spinon-ota --features local-publisher --test recovery stream::entry:: -- --test-threads=1 --nocapture
cargo test --offline --locked -j 3 -p spinon-ota -p spinon-graph --features spinon-ota/local-publisher
cargo test --offline --locked -j 3 -p spinon-ota -p spinon-graph
cargo build --offline --locked -j 3 -p spinon-ffi
/opt/homebrew/opt/llvm/bin/clang -isysroot "$(xcrun --sdk macosx --show-sdk-path)" -mmacosx-version-min=26.2 \
  -Inative/v8/include -std=c17 -Wall -Wextra -Werror -Wl,-dead_strip -Icrates/spinon-ffi/include \
  packages/cli/test/ota-wire-limit.c "$CARGO_TARGET_DIR/debug/libspinon_ffi.a" \
  -framework CoreFoundation -framework Security -framework SystemConfiguration -o "$CARGO_TARGET_DIR/entry-test"
SPINON_OTA_WIRE_TEST_BINARY="$CARGO_TARGET_DIR/entry-test" node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
node --test --test-reporter=spec --test-concurrency=1 packages/cli/test/ota-*.test.mjs
```

기본 구성 48건, 로컬 발행 구성 78건, C 호스트를 연결한 발행 검사 10건과 OTA 명령 검사 124건이 통과했다. 두 Rust 구성은 공통 시험을 포함한다. 전체 Rust 서식과 작업공간의 모든 대상, 로컬 발행 기능을 켠 두 패키지의 Clippy 검사를 통과했다.

이 결과는 로컬 메모리·파일과 macOS 콜백 경계에 한정한다. 기기의 HTTP 스택이 미리 받은 바이트, 기기별 메모리 사용량, 운영 서버의 배포 승인이나 키 교체는 검증하지 않았다.
