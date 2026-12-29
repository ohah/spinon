# D04 · 앱 설치 핸들의 전송량 제한

2026-12-29 · 0.1.0-draft · [비교 계획](../../../../plan/d04-wire-limit.md) · [전송 계약](../../0118-ota-stream.md)

## 관찰값

- [Rust 검사](rust.txt)에서 서명한 그래프에 재사용 객체와 gzip 객체를 함께 넣었다. 11개 경계에서 읽기 단위를 1바이트와 최대 8,192바이트로 바꿔 22번 거부했다. 한도를 넘은 첫 바이트에서 중단했다. state.json, 승인 순번과 저장한 객체 및 그래프 목록은 그대로였다. 끝에 두 바이트를 더 붙인 검사는 한 바이트가 남았다. 정확한 길이로 설치하면 B를 시작했다. 확인 전 종료하고 다시 열면 A로 복구됐고 순번 1은 유지됐다. 새 핸들의 초기화와 폴더 설치도 확인했다.
- [C 콜백](../../../../packages/cli/test/ota-wire-limit.c)은 호출할 때마다 전달받은 버퍼가 한도까지 남은 바이트 수에 1을 더한 값보다 크면 실패한다. 기존 BufReader가 본문 검사 앞에서 먼저 요청해 [앱 네 개 모두 실패](before.txt)했다. 외부 버퍼를 제거하고 압축 객체용 내부 버퍼는 유지했다.
- [수정 뒤 결과](after.txt)에서 Vite Android와 iOS는 99,285·99,277바이트, Rspack은 2,448·2,440바이트였다. 네 경우 모두 한도 1, 7, 실제 길이보다 1 작은 값에서 -10을 받았다. 잘못된 설정은 -1을 반환하고 기존 값을 유지했다. 같은 핸들에 정확한 길이를 지정하면 종료 확인 한 번 뒤 설치됐다.
- macOS ARM64, Node 24.20.0, Rust 1.100.0과 Homebrew Clang 23.1.8을 사용했다. 첫 빌드는 V8 종료 심볼 누락으로 연결하지 못했다. 설치만 하는 C 시험에 종료 경로 진입 시 즉시 실패하는 함수를 넣었다. Apple Clang에서 주소 검사기 초기화가 끝나지 않아 30초 대기 제한에 걸린 실행은 판정에서 제외했다. Homebrew LLVM의 주소·정의되지 않은 동작 검사기를 C 시험에 적용해 위 변경 전후를 대조했다. Rust 라이브러리는 일반 디버그 빌드다. 모바일용 그래프를 macOS 호스트에서 설치했으며 V8 실행이나 실기기 전송은 포함하지 않는다.

## 재현

저장소 루트에서 잠금 파일대로 의존성을 설치한 뒤 실행한다. [발행 시험](../../../../packages/cli/test/publisher.test.mjs)은 환경 변수에 지정한 C 시험 프로그램에만 임시 공개 키와 테스트 파일을 전달한다.

```sh
cargo test --locked -p spinon-ota
cargo test --locked -p spinon-ota --features local-publisher
cargo test --locked --release -p spinon-ota --features local-publisher
cargo test --locked -p spinon-ffi
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked -p spinon-ffi -p spinon-ota --features spinon-ota/local-publisher --all-targets -- -D warnings
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --locked -p spinon-ffi
tmp=$(mktemp -d)
/opt/homebrew/opt/llvm/bin/clang -isysroot "$(xcrun --sdk macosx --show-sdk-path)" -mmacosx-version-min=26.2 -Inative/v8/include -std=c17 -Wall -Wextra -Werror -Wl,-dead_strip -fsanitize=address,undefined -fno-sanitize-recover=all \
  -Icrates/spinon-ffi/include packages/cli/test/ota-wire-limit.c "$CARGO_TARGET_DIR/debug/libspinon_ffi.a" \
  -framework CoreFoundation -framework Security -framework SystemConfiguration -o "$tmp/wire-test"
SPINON_OTA_WIRE_TEST_BINARY="$tmp/wire-test" node --test --test-reporter=spec packages/cli/test/publisher.test.mjs
```
