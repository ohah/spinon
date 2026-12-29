# D08 모바일 Rust 의존성 대조

2026-12-29 · [계획과 범위](../../../../plan/d08-rust-inventory.md) · [패키지 표](../../0160-mobile-rust.md) · [설정별 요약값](packages.json)

macOS ARM64의 Rust 1.100.0, Node 24.20.0에서 저장소의 Cargo.lock으로 확인했다. spinon-ffi의 일반 의존성 중 프로시저 매크로를 빼고 대상별로 비교했다. 한 패키지가 여러 경로에 있어도 한 번만 센다.

| 빌드 대상 | c04-runtime-gpu | c04-runtime-gpu,ota-preview |
| --- | --- | --- |
| aarch64-linux-android | 190 | 191 |
| aarch64-apple-ios-sim | 182 | 183 |

직접 만든 비교 자료는 각 대상과 기능 설정으로 다음 명령을 실행한 결과에서 얻었다. format 문자열의 구분자는 탭이다.

```sh
cargo tree --offline --locked -p spinon-ffi --target "$target" --features "$features" \
    --edges normal,no-proc-macro --format "$(printf '{p}\t{l}\t.')" --prefix none
```

1. 마지막 탭 뒤의 마침표와 중복 표시를 지우고, 이름과 버전 뒤에 Cargo가 붙이는 로컬 경로를 뺀다. 자체 패키지의 빈 license는 탭 뒤의 빈 문자열로 둔다.
2. 같은 행은 하나만 남기고 바이트 순서대로 정렬한다. 행마다 LF를 붙인 UTF-8 전체의 SHA-256과 행 수를 보관했다. 생성한 표에서 같은 방식으로 읽은 네 목록과 각각 일치했다.
3. `node packages/docs/rust-inventory.mjs --check`로 Cargo 트리와 metadata에서 표를 다시 만들어 비교한다. `node --test packages/docs/rust-inventory.test.mjs`는 Cargo 없이 표의 각 열과 저장한 요약값을 비교하며, 경로와 선언 불일치, 모호한 출처와 중복 버전도 확인한다. 별도 임시 복사본에서 base64 행을 제거하거나 그 버전을 바꾸자 두 명령 모두 종료값 1로 감지했다. 복원 뒤에는 원본과 같은 표를 다시 얻었다.

합집합은 자체 13개, 외부 189개다. Android의 jni-sys 0.3.1과 0.4.1은 별개다. 두 대상 모두 서명용 조합에서만 base64 0.22.1이 추가됐다. 저장소 전체를 기준으로 선택한 기능과 차이가 있어 metadata는 출처와 선언 대조에만 사용했다.

이 표로 실행 파일에 남은 코드, 실기기용 iOS 빌드, V8, JS, 글꼴과 앱 자산의 고지를 판단할 수 없다. 자체 배포 라이선스와 버전별 공개도 남아 있다.
